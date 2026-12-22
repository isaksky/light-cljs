//! WebAssembly compiler entry for light-cljs-scripter, a zero-build browser runner.
//!
//! Wraps an incremental [`DevSession`] over an in-memory source table and the
//! browser's own JavaScript engine ([`ScriptHost`] via `globalThis.lightCljsMacroHost`).
//! The page evaluates `runtime_js()` once on the main thread and runs each
//! compiled action against that shared runtime, while compilation and macro
//! expansion stay isolated in a Web Worker.
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;
use std::time::Duration;

use light_cljs::dependency_manifest::Candidate;
use light_cljs::dev_build::{dev_key, runtime_file};
use light_cljs::dev_session::{Action, DevSession, Unit};
use light_cljs::eval_session::{EvalDiagnostic, EvalOptions};
use light_cljs::host_evaluator::ScriptHost;
use light_cljs::runtime_key::RuntimeKey;
use light_cljs::source_provider::{
    LoadError, LoadRequest, MemorySourceProvider, SourceInput, SourceProvider,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Date)]
    fn now() -> f64;
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(message: &str);
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = lightCljsMacroHost, js_name = engine)]
    fn host_engine() -> Result<String, JsValue>;
    #[wasm_bindgen(catch, js_namespace = lightCljsMacroHost, js_name = open)]
    fn host_open(session: f64, services: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_namespace = lightCljsMacroHost, js_name = call)]
    fn host_call(session: f64, name: &str, arguments: &str) -> Result<String, JsValue>;
    #[wasm_bindgen(catch, js_namespace = lightCljsMacroHost, js_name = install)]
    fn host_install(session: f64, name: &str, index: u32, strings: bool) -> Result<(), JsValue>;
    #[wasm_bindgen(js_namespace = lightCljsMacroHost, js_name = close)]
    fn host_close(session: f64);
}

fn host_error(error: JsValue) -> String {
    error
        .as_string()
        .unwrap_or_else(|| "the macro host failed".to_owned())
}

/// Runs compiler macros in the JavaScript engine hosting this module, through
/// `globalThis.lightCljsMacroHost`.
struct BrowserHost;

impl ScriptHost for BrowserHost {
    fn engine(&self) -> String {
        host_engine().unwrap_or_else(host_error)
    }
    fn open(&self, session: u64, services: &str) -> Result<(), String> {
        host_open(session as f64, services).map_err(host_error)
    }
    fn call(&self, session: u64, name: &str, arguments: &str) -> Result<String, String> {
        host_call(session as f64, name, arguments).map_err(host_error)
    }
    fn install(&self, session: u64, name: &str, index: usize, strings: bool) -> Result<(), String> {
        host_install(session as f64, name, index as u32, strings).map_err(host_error)
    }
    fn close(&self, session: u64) {
        host_close(session as f64)
    }
}

/// Re-entry point for compiler services invoked from macro JavaScript.
#[wasm_bindgen]
pub fn serve_macro_host(
    session: f64,
    index: u32,
    strings: bool,
    request: &str,
) -> Result<String, String> {
    light_cljs::host_evaluator::serve(session as u64, index as usize, strings, request)
}

/// Host clock imported by `light_cljs::evaluator::Instant` on `wasm32-unknown-unknown`.
#[unsafe(no_mangle)]
pub extern "C" fn __light_cljs_host_now_us() -> f64 {
    now() * 1000.0
}

#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|info| console_error(&info.to_string())));
}

#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// Mutable in-memory source table that delegates namespace resolution to
/// [`MemorySourceProvider`] so `.lcljs`/`.cljs`/`.cljc` precedence and
/// two-file namespaces match the CLI and playground.
#[derive(Default)]
struct DynamicSourceProvider {
    files: RefCell<HashMap<String, String>>,
    cached: RefCell<Option<MemorySourceProvider>>,
}

impl DynamicSourceProvider {
    fn register(&self, path: String, source: String) -> Result<(), String> {
        let normalized = path
            .trim_start_matches("./")
            .trim_start_matches('/')
            .to_owned();
        if !(normalized.ends_with(".lcljs")
            || normalized.ends_with(".cljs")
            || normalized.ends_with(".cljc"))
        {
            return Err(format!(
                "unsupported virtual source path \"{path}\": expected .lcljs, .cljs, or .cljc"
            ));
        }
        self.files.borrow_mut().insert(normalized, source);
        *self.cached.borrow_mut() = None;
        Ok(())
    }

    fn with_provider<T>(&self, f: impl FnOnce(&MemorySourceProvider) -> T) -> T {
        let mut cached = self.cached.borrow_mut();
        let provider = cached.get_or_insert_with(|| {
            let files = self.files.borrow();
            MemorySourceProvider::new(files.iter().map(|(k, v)| (k.clone(), v.clone())))
        });
        f(provider)
    }
}

impl SourceProvider for DynamicSourceProvider {
    fn load(&self, request: &LoadRequest) -> Result<Option<SourceInput>, LoadError> {
        self.with_provider(|provider| provider.load(request))
    }

    fn load_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<Candidate>,
    ) -> Result<Option<SourceInput>, LoadError> {
        self.with_provider(|provider| provider.load_traced(request, tried))
    }

    fn locate_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<Candidate>,
    ) -> Result<Option<String>, LoadError> {
        self.with_provider(|provider| provider.locate_traced(request, tried))
    }
}

/// Incremental browser compilation session backed by [`DevSession`].
#[wasm_bindgen]
pub struct ScripterSession {
    session: DevSession,
    sources: Rc<DynamicSourceProvider>,
    key: RuntimeKey,
    unit_key: RuntimeKey,
}

#[wasm_bindgen]
impl ScripterSession {
    /// Create a fresh session with a runtime key derived from `identity`.
    #[wasm_bindgen(constructor)]
    pub fn new(identity: &str, warning_mode: Option<bool>) -> Result<ScripterSession, JsValue> {
        let sources = Rc::new(DynamicSourceProvider::default());
        let mut options = EvalOptions {
            source_provider: Some(sources.clone()),
            opaque_packages: true,
            ..EvalOptions::default()
        };
        options.engine.timeout = Duration::from_secs(30);
        if host_engine().is_ok() {
            options.script_host = Some(Rc::new(BrowserHost));
        }
        let session =
            DevSession::new(&options).map_err(|err| JsValue::from_str(&err.to_string()))?;
        if let Some(warning_mode) = warning_mode {
            session.set_warning_mode(warning_mode);
        }
        let key = dev_key(Some("scripter"), identity);
        let unit_key = key.units();
        session.set_page_key(key.clone());
        session.set_mark_ns_loaded(true);
        Ok(ScripterSession {
            session,
            sources,
            key,
            unit_key,
        })
    }

    /// The full dev runtime JS defining `globalThis.__lightRuntime$<key>`.
    pub fn runtime_js(&self) -> String {
        runtime_file(&self.key)
    }

    /// The global property name holding the shared runtime (`__lightRuntime$<key>`).
    pub fn runtime_global(&self) -> String {
        format!("__lightRuntime${}", self.key.key())
    }

    /// The global property name holding namespace roots (`__lightApplicationRoots$<key>`).
    pub fn roots_global(&self) -> String {
        format!("__lightApplicationRoots${}", self.key.key())
    }

    /// The session's current namespace.
    pub fn namespace(&self) -> String {
        self.session.namespace()
    }

    /// Switch the session's current namespace.
    pub fn set_namespace(&self, namespace: &str) {
        self.session.set_namespace(namespace);
    }

    /// Whether `namespace` is currently marked loaded in the session.
    pub fn loaded(&self, namespace: &str) -> bool {
        self.session.loaded(namespace)
    }

    /// Whether the session's compiler control has entered a terminal state
    /// (cancelled, expired, or invalidated after a fatal bridge/callback failure).
    pub fn is_terminal(&self) -> bool {
        self.session.control().poll().is_err()
    }

    /// Whether analysis runs in dev warning mode (`true`, the default) or strict mode (`false`).
    pub fn warning_mode(&self) -> bool {
        self.session.warning_mode()
    }

    /// Toggle dev warning mode (`true`) vs strict analysis (`false`).
    pub fn set_warning_mode(&self, on: bool) {
        self.session.set_warning_mode(on);
    }

    /// Register or replace a virtual source file (`.lcljs`, `.cljs`, or `.cljc`)
    /// so `(:require [...])` can load or `:reload` it on demand.
    pub fn register_file(&self, path: &str, source: &str) -> Result<(), JsValue> {
        self.sources
            .register(path.to_owned(), source.to_owned())
            .map_err(|err| JsValue::from_str(&err))
    }

    /// Compile `source` (named `file`) and return a JSON object describing the
    /// ordered actions for the page runtime:
    /// `{ ok, actions, error, namespace, terminal, millis }`.
    ///
    /// `mode` is `"load"` (for `<script>` tags, enabling file read-ahead) or
    /// `"eval"` (for `evalString`, emitting `invoke` actions for each top-level form).
    pub fn compile_source(&self, file: &str, source: &str, mode: &str) -> String {
        let started = now();
        let input = SourceInput::new(file, source);
        let actions = match mode {
            "load" => self.session.load_file(&input),
            _ => self.session.source(&input),
        };
        let elapsed = now() - started;
        encode_compile_result(
            &actions,
            &self.unit_key,
            &self.session.namespace(),
            self.is_terminal(),
            elapsed,
        )
    }
}

fn push_json_str(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_diagnostic(out: &mut String, diag: &EvalDiagnostic) {
    out.push_str("{\"message\":");
    push_json_str(out, &diag.to_string());
    if let Some(span) = &diag.location {
        let (line, column) = span
            .source()
            .line_column(span.bytes().start)
            .unwrap_or((1, 1));
        out.push_str(",\"file\":");
        push_json_str(out, span.source().name());
        let _ = write!(out, ",\"line\":{line},\"column\":{column}");
    } else {
        out.push_str(",\"file\":null,\"line\":0,\"column\":0");
    }
    out.push('}');
}

fn push_unit(out: &mut String, unit: &Unit, unit_key: &RuntimeKey) {
    let (js, source_map) = unit.apply_key_with_source_map(unit_key);
    let (line, column) = unit
        .location
        .source()
        .line_column(unit.location.bytes().start)
        .unwrap_or((1, 1));
    out.push_str("{\"namespace\":");
    push_json_str(out, &unit.namespace);
    out.push_str(",\"js\":");
    push_json_str(out, &js);
    out.push_str(",\"file\":");
    push_json_str(out, unit.location.source().name());
    let _ = write!(out, ",\"line\":{line},\"column\":{column}");
    out.push_str(",\"sourceMap\":");
    match &source_map {
        Some(map) => push_json_str(out, map),
        None => out.push_str("null"),
    }
    out.push('}');
}

fn encode_compile_result(
    actions: &[Action],
    unit_key: &RuntimeKey,
    namespace: &str,
    terminal: bool,
    millis: f64,
) -> String {
    let mut error: Option<&EvalDiagnostic> = None;
    let mut out = String::with_capacity(512);
    out.push_str("{\"actions\":[");
    let mut first_action = true;
    for action in actions {
        match action {
            Action::Namespace(name) => {
                if !first_action {
                    out.push(',');
                }
                first_action = false;
                out.push_str("{\"kind\":\"namespace\",\"name\":");
                push_json_str(&mut out, name);
                out.push('}');
            }
            Action::Load(units) => {
                if !first_action {
                    out.push(',');
                }
                first_action = false;
                out.push_str("{\"kind\":\"load\",\"units\":[");
                for (i, unit) in units.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    push_unit(&mut out, unit, unit_key);
                }
                out.push_str("]}");
            }
            Action::Invoke(unit) => {
                if !first_action {
                    out.push(',');
                }
                first_action = false;
                out.push_str("{\"kind\":\"invoke\",\"unit\":");
                push_unit(&mut out, unit, unit_key);
                out.push('}');
            }
            Action::Warnings(list) => {
                if !first_action {
                    out.push(',');
                }
                first_action = false;
                out.push_str("{\"kind\":\"warnings\",\"warnings\":[");
                for (i, w) in list.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    push_diagnostic(&mut out, w);
                }
                out.push_str("]}");
            }
            Action::Error(err) => {
                error = Some(err);
            }
        }
    }
    out.push_str("],\"error\":");
    match error {
        Some(err) => push_diagnostic(&mut out, err),
        None => out.push_str("null"),
    }
    out.push_str(",\"ok\":");
    out.push_str(if error.is_none() { "true" } else { "false" });
    out.push_str(",\"terminal\":");
    out.push_str(if terminal { "true" } else { "false" });
    out.push_str(",\"namespace\":");
    push_json_str(&mut out, namespace);
    let millis = if millis.is_finite() { millis } else { 0.0 };
    let _ = write!(out, ",\"millis\":{millis:.3}}}");
    out
}
