//! Compiler macro sessions in a JavaScript engine that the embedder supplies
//! (light-cljs-307, a prototype). The browser playground uses it to run
//! macros in the browser's own engine. [`MacroHost::set_script_host`]
//! selects it for clean
//! compilations, and docs/browser-macros.md records what it preserves, what
//! it gives up and what it measured.
//!
//! The session loads the same services as the V8 evaluator
//! (`src/v8_services.js` over the canonical runtime) into the host engine
//! and drives them through [`ScriptHost`] calls whose arguments and answers
//! are JSON texts holding the bridge's ABI 5 descriptors. A provenance is a
//! positive integer naming the session's borrowed compiler data, so a value
//! a macro returns unchanged is the compiler's original form again. Compiler
//! services the runtime calls (`__lightCompileUnit`, `__lightBuildService`)
//! come back synchronously through [`serve`].
//!
//! [`MacroHost::set_script_host`]: crate::macro_host::MacroHost::set_script_host
use crate::{
    CollectionKind as C,
    compiler_data::{
        BridgeOccurrence, CompilerLiteralKind as L, Datum, DatumKind as D, ExpansionOrigin, Form,
        FormView, ProvenanceIdentityHasher,
    },
    compiler_evaluator::{CompilerEvaluator, StringService, UnitService},
    environment_cache::{ChildImport, EnvironmentCache},
    evaluator::{
        EvalError, EvaluatorOptions, ExecutionControl, MacroEvaluator, NEXT_SESSION, ValueId,
    },
    form_bridge::ConversionLimits,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    fmt::Write as _,
    rc::{Rc, Weak},
    sync::atomic::Ordering,
};

/// A JavaScript engine outside this crate that runs compiler macro sessions.
/// Every call is synchronous; the engine may call [`serve`] while a call is
/// running, and that call may call back into the engine again.
pub trait ScriptHost {
    /// The engine's name and version, which keys cached compiler artifacts.
    fn engine(&self) -> String;
    /// Open `session`: run `services` as a classic script and keep its
    /// completion value, the session's service object.
    fn open(&self, session: u64, services: &str) -> Result<(), String>;
    /// Call the session's service `name` with the elements of the JSON array
    /// `arguments`; answer the result as JSON. Numbers JSON cannot spell
    /// cross both ways as `{"$n": "NaN"}` (also `Infinity`, `-Infinity`
    /// and `-0`). An exception answers its `String` value as the error.
    fn call(&self, session: u64, name: &str, arguments: &str) -> Result<String, String>;
    /// Define the global function `name`, which calls
    /// [`serve`]`(session, index, strings, request)` and returns its answer.
    /// With `strings` its one argument must be a string (a TypeError
    /// otherwise); without, a nonnegative safe integer Number, passed as
    /// decimal text.
    fn install(&self, session: u64, name: &str, index: usize, strings: bool) -> Result<(), String>;
    /// Forget the session's service object.
    fn close(&self, session: u64);
}

thread_local! {
    static SESSIONS: RefCell<HashMap<u64, Weak<State>>> = RefCell::new(HashMap::new());
}
const SERVICES: &str = include_str!(concat!(env!("OUT_DIR"), "/compiler_services.js"));

/// Answer a compiler service the host's session called: the unit or string
/// service `index` that the session installed with
/// [`ScriptHost::install`]. A failure is terminal for the session: the
/// engine throws it, and the outer operation reports it even when
/// JavaScript catches it.
pub fn serve(session: u64, index: usize, strings: bool, request: &str) -> Result<String, String> {
    let state = SESSIONS
        .with(|sessions| sessions.borrow().get(&session).and_then(Weak::upgrade))
        .ok_or("compiler session expired")?;
    let output = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        state.control.poll().map_err(|e| e.0)?;
        let answer = if strings {
            let callback = state.strings.borrow().get(index).cloned();
            callback.ok_or("unknown compiler string service")?(request)
        } else {
            let id = request
                .parse::<u64>()
                .map_err(|_| "invalid compiler unit service ID")?;
            let callback = state.callbacks.borrow().get(index).cloned();
            let callback = callback.ok_or("unknown compiler unit service")?;
            callback(&HostEvaluator(state.clone()), id)?
        };
        state.control.poll().map_err(|e| e.0)?;
        Ok::<_, String>(answer)
    }));
    let failure = match output {
        Ok(Ok(answer)) => return Ok(answer),
        Ok(Err(error)) => EvalError(error),
        Err(_) => EvalError("compiler service panicked".into()),
    };
    state.remember_error(&failure);
    state.control.invalidate();
    Err(failure.0)
}

struct State {
    #[cfg(light_bbp)]
    _live: crate::compile_stats::Live,
    #[cfg(light_bbp)]
    handles: RefCell<HashMap<u64, crate::compile_stats::Live>>,
    host: Rc<dyn ScriptHost>,
    #[cfg(light_bbp)]
    application: application::Bindings,
    control: ExecutionControl,
    generation: u64,
    interactive: bool,
    bridge: RefCell<Bridge>,
    callbacks: RefCell<Vec<UnitService>>,
    strings: RefCell<Vec<StringService>>,
    pending_error: RefCell<Option<EvalError>>,
    /// What the session has registered of the compilation's namespaces
    /// ([`crate::reader_registration`]).
    reader_namespaces: Rc<RefCell<crate::reader_registration::ReaderNamespaces>>,
    /// [`crate::evaluator::EnvironmentExtensions`] of the session.
    environment_extensions: crate::evaluator::EnvironmentTracking,
}
impl State {
    fn remember_error(&self, error: &EvalError) {
        let mut pending = self.pending_error.borrow_mut();
        if pending.is_none()
            || !error
                .0
                .contains("invalidated after engine or callback failure")
        {
            *pending = Some(error.clone());
        }
    }
}
impl Drop for State {
    fn drop(&mut self) {
        let _ = SESSIONS.try_with(|sessions| sessions.borrow_mut().remove(&self.generation));
        self.host.close(self.generation);
    }
}

/// A compiler macro session in a [`ScriptHost`].
pub struct HostEvaluator(Rc<State>);

#[cfg(light_bbp)]
#[path = "goose/application.rs"]
mod application;
#[cfg(light_bbp)]
#[path = "goose/bbw1.rs"]
mod bbw1;
#[cfg(light_bbp)]
#[path = "goose/direct_bridge.rs"]
mod direct_bridge;
#[cfg(light_bbp)]
pub(crate) use application::ProjectImage;

impl HostEvaluator {
    pub(crate) fn with_host(
        host: Rc<dyn ScriptHost>,
        options: &EvaluatorOptions,
    ) -> Result<Self, EvalError> {
        let control = ExecutionControl::new(options)?;
        Self::open(host, control, false)
    }
    pub(crate) fn interactive_with_host(
        host: Rc<dyn ScriptHost>,
        control: ExecutionControl,
    ) -> Result<Self, EvalError> {
        Self::open(host, control, true)
    }
    fn open(
        host: Rc<dyn ScriptHost>,
        control: ExecutionControl,
        interactive: bool,
    ) -> Result<Self, EvalError> {
        control.poll()?;
        let generation = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
        let state = Rc::new(State {
            #[cfg(light_bbp)]
            _live: crate::compile_stats::Live::new(&crate::compile_stats::LIVE_ENGINES),
            #[cfg(light_bbp)]
            handles: RefCell::default(),
            host,
            #[cfg(light_bbp)]
            application: application::Bindings::default(),
            control,
            generation,
            interactive,
            bridge: RefCell::new(Bridge::default()),
            callbacks: RefCell::new(Vec::new()),
            strings: RefCell::new(Vec::new()),
            pending_error: RefCell::new(None),
            reader_namespaces: Rc::default(),
            environment_extensions: Rc::default(),
        });
        SESSIONS.with(|sessions| {
            sessions
                .borrow_mut()
                .insert(generation, Rc::downgrade(&state))
        });
        let evaluator = Self(state);
        evaluator.enter(|| {
            evaluator
                .0
                .host
                .open(generation, SERVICES)
                .map_err(EvalError)
        })?;
        // In a scope of generated names, `gensym` numbers from the
        // compiler's count of the scope (light-cljs-432).
        CompilerEvaluator::install_string_service(
            &evaluator,
            "__lightGensym",
            Rc::new(crate::generated_names::serve_gensym),
        )?;
        Ok(evaluator)
    }
    fn enter<T>(&self, f: impl FnOnce() -> Result<T, EvalError>) -> Result<T, EvalError> {
        self.enter_outcome(|| f().map_err(HostFailure::Fatal))
    }
    fn enter_recoverable<T>(
        &self,
        f: impl FnOnce() -> Result<T, HostFailure>,
    ) -> Result<T, EvalError> {
        self.enter_outcome(f)
    }
    fn enter_outcome<T>(&self, f: impl FnOnce() -> Result<T, HostFailure>) -> Result<T, EvalError> {
        let state = &self.0;
        state.control.poll()?;
        let result = f();
        if let Err(error) = state.control.poll() {
            // A failed compiler service invalidated the session, possibly
            // under a JavaScript catch: report its own diagnostic.
            let pending = state.pending_error.borrow().clone();
            if error.0.contains("invalidated") {
                if let Some(pending) = pending {
                    return Err(pending);
                }
                if let Err(HostFailure::Recoverable(err) | HostFailure::Fatal(err)) = &result {
                    state.remember_error(err);
                    return Err(err.clone());
                }
            }
            return Err(error);
        }
        match result {
            Ok(value) => Ok(value),
            Err(HostFailure::Recoverable(error)) if state.interactive => Err(error),
            Err(HostFailure::Recoverable(error) | HostFailure::Fatal(error)) => {
                state.remember_error(&error);
                state.control.invalidate();
                Err(error)
            }
        }
    }
    fn parse_reply(&self, name: &str, text: &str) -> Result<Json, EvalError> {
        if matches!(
            name,
            "importSnapshot" | "importEnvironment" | "macroArguments" | "exportForm"
        ) && self.0.bridge.borrow().managed_tokens
        {
            return match name {
                "exportForm" => Json::parse_reply(text, true),
                "importSnapshot" => Json::parse_wire(text, true, WireSlot::SingleReply),
                _ => Json::parse_wire(text, true, WireSlot::MultiReply),
            };
        }
        Json::parse(text)
    }
    #[cfg(light_bbp)]
    fn parse_reply_bin(&self, name: &str, raw: &[u8]) -> Result<Json, EvalError> {
        if matches!(
            name,
            "importSnapshot" | "importEnvironment" | "macroArguments" | "exportForm"
        ) && self.0.bridge.borrow().managed_tokens
        {
            return match name {
                "exportForm" => bbw1::parse_wire(raw, true, WireSlot::Ordinary),
                "importSnapshot" => bbw1::parse_wire(raw, true, WireSlot::SingleReply),
                _ => bbw1::parse_wire(raw, true, WireSlot::MultiReply),
            };
        }
        bbw1::parse(raw)
    }
    #[cfg(light_bbp)]
    fn invoke_bin(&self, name: &str, arguments: &[u8]) -> Result<Json, EvalError> {
        let state = &self.0;
        let bbp = state
            .application
            .bin_host()
            .expect("invoke_bin called without binary BBP transport");
        let answer = bbp
            .call_bin(state.generation, name, arguments)
            .map_err(EvalError)?;
        self.parse_reply_bin(name, &answer)
    }
    #[cfg(light_bbp)]
    fn invoke_bin_recoverable(&self, name: &str, arguments: &[u8]) -> Result<Json, HostFailure> {
        let state = &self.0;
        let bbp = state
            .application
            .bin_host()
            .expect("invoke_bin_recoverable called without binary BBP transport");
        let answer = bbp
            .call_bin(state.generation, name, arguments)
            .map_err(|message| {
                if is_terminal_bridge_error(&message) {
                    HostFailure::Fatal(EvalError(message))
                } else {
                    HostFailure::Recoverable(EvalError(message))
                }
            })?;
        self.parse_reply_bin(name, &answer)
            .map_err(HostFailure::Fatal)
    }
    fn invoke(&self, name: &str, arguments: &str) -> Result<Json, EvalError> {
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let bin = bbw1::json_str_to_bin(arguments)?;
            return self.invoke_bin(name, &bin);
        }
        let state = &self.0;
        let answer = state
            .host
            .call(state.generation, name, arguments)
            .map_err(EvalError)?;
        self.parse_reply(name, &answer)
    }
    fn invoke_recoverable(&self, name: &str, arguments: &str) -> Result<Json, HostFailure> {
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let bin = bbw1::json_str_to_bin(arguments).map_err(HostFailure::Fatal)?;
            return self.invoke_bin_recoverable(name, &bin);
        }
        let state = &self.0;
        let answer = state
            .host
            .call(state.generation, name, arguments)
            .map_err(|message| {
                if is_terminal_bridge_error(&message) {
                    HostFailure::Fatal(EvalError(message))
                } else {
                    HostFailure::Recoverable(EvalError(message))
                }
            })?;
        self.parse_reply(name, &answer).map_err(HostFailure::Fatal)
    }
    fn invoke_id(&self, name: &str, arguments: &str) -> Result<u64, EvalError> {
        self.invoke(name, arguments)?.id()
    }
    fn invoke_id_recoverable(&self, name: &str, arguments: &str) -> Result<u64, HostFailure> {
        self.invoke_recoverable(name, arguments)?
            .id()
            .map_err(HostFailure::Fatal)
    }
    fn check(&self, id: ValueId) -> Result<u64, EvalError> {
        if id.session == self.0.generation {
            Ok(id.index)
        } else {
            Err(error("Value ID belongs to another JavaScript session"))
        }
    }
    fn value(&self, index: u64) -> ValueId {
        #[cfg(light_bbp)]
        self.0.handles.borrow_mut().entry(index).or_insert_with(|| {
            crate::compile_stats::Live::new(&crate::compile_stats::LIVE_ENGINE_HANDLES)
        });
        self.value_id(index)
    }
    fn value_id(&self, index: u64) -> ValueId {
        ValueId {
            session: self.0.generation,
            index,
        }
    }
    fn call_value(
        &self,
        function: ValueId,
        arguments: &[ValueId],
        _export: Option<ConversionLimits>,
    ) -> Result<ValueId, EvalError> {
        let fn_id = self.check(function)?;
        #[cfg(light_bbp)]
        if let Some(bbp) = self.0.application.direct_host() {
            let mut arg_ids = Vec::with_capacity(arguments.len());
            for argument in arguments {
                arg_ids.push(self.check(*argument)?);
            }
            let probe_index = {
                let probe = self.0.application.namespace_probe.borrow();
                if let Some((index, empty)) = probe.as_ref()
                    && empty()
                {
                    Some(*index as i64)
                } else if _export.is_some() {
                    Some(-1i64)
                } else {
                    None
                }
            };
            let index = self.enter_recoverable(|| {
                bbp.call_direct(
                    self.0.generation,
                    "call",
                    |heap| {
                        use bbp_host::bbp_vm::value;
                        let args_val = if arg_ids.len() <= 16 {
                            let mut buf = [value::js_undefined(); 16];
                            for (dst, &id) in buf.iter_mut().zip(arg_ids.iter()) {
                                *dst = value::number(id as f64);
                            }
                            direct_bridge::make_array(heap, &buf[..arg_ids.len()])
                        } else {
                            let mut vals = bbp_host::bbp_rt::ArenaVec::new();
                            for &id in &arg_ids {
                                vals.push(value::number(id as f64));
                            }
                            direct_bridge::make_array(heap, &vals[..])
                        };
                        let mut fields = [value::js_undefined(); 5];
                        fields[0] = value::number(fn_id as f64);
                        fields[1] = args_val;
                        let mut count = 2usize;
                        if let Some(p) = probe_index {
                            fields[count] = value::number(p as f64);
                            count += 1;
                        }
                        if let Some(limits) = _export {
                            fields[count] = value::number(limits.nodes as f64);
                            fields[count + 1] = value::number(limits.depth as f64);
                            count += 2;
                        }
                        Ok(direct_bridge::make_array(heap, &fields[..count]))
                    },
                    |_heap, val| direct_bridge::read_id(val),
                )
                .map_err(|message| {
                    if is_terminal_bridge_error(&message) {
                        HostFailure::Fatal(EvalError(message))
                    } else {
                        HostFailure::Recoverable(EvalError(message))
                    }
                })
            })?;
            return Ok(self.value(index));
        }
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let mut bin = Vec::with_capacity(32 + arguments.len() * 5);
            let pos = bbw1::begin_array(&mut bin);
            bbw1::write_u64(&mut bin, fn_id);
            bbw1::write_array_head(&mut bin, arguments.len());
            for argument in arguments {
                bbw1::write_u64(&mut bin, self.check(*argument)?);
            }
            let mut count = 2u32;
            let probe = self.0.application.namespace_probe.borrow();
            if let Some((index, empty)) = probe.as_ref()
                && empty()
            {
                bbw1::write_usize(&mut bin, *index);
                count += 1;
            } else if _export.is_some() {
                bbw1::write_i32(&mut bin, -1);
                count += 1;
            }
            drop(probe);
            if let Some(limits) = _export {
                bbw1::write_usize(&mut bin, limits.nodes);
                bbw1::write_usize(&mut bin, limits.depth);
                count += 2;
            }
            bbw1::finish_array(&mut bin, pos, count);
            let index = self.enter_recoverable(|| {
                self.invoke_bin_recoverable("call", &bin)?
                    .id()
                    .map_err(HostFailure::Fatal)
            })?;
            return Ok(self.value(index));
        }
        let mut text = format!("[{fn_id},[");
        for (i, argument) in arguments.iter().enumerate() {
            if i > 0 {
                text.push(',');
            }
            let _ = write!(text, "{}", self.check(*argument)?);
        }
        text.push(']');
        #[cfg(light_bbp)]
        {
            let probe = self.0.application.namespace_probe.borrow();
            if let Some((index, empty)) = probe.as_ref()
                && empty()
            {
                write!(text, ",{index}").unwrap();
            } else if _export.is_some() {
                text.push_str(",-1");
            }
            if let Some(limits) = _export {
                write!(text, ",{},{}", limits.nodes, limits.depth).unwrap();
            }
        }
        text.push(']');
        let index = self.enter_recoverable(|| self.invoke_id_recoverable("call", &text))?;
        Ok(self.value(index))
    }
    fn release_index(&self, index: u64) {
        #[cfg(light_bbp)]
        if let Some(bbp) = self.0.application.direct_host()
            && !bbp.is_setup_stage()
        {
            let _ = bbp.call_direct(
                self.0.generation,
                "release",
                |heap| {
                    let v = bbp_host::bbp_vm::value::number(index as f64);
                    Ok(direct_bridge::make_array(heap, &[v]))
                },
                |_heap, _val| Ok(()),
            );
            return;
        }
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let mut bin = Vec::with_capacity(10);
            bbw1::write_array_head(&mut bin, 1);
            bbw1::write_u64(&mut bin, index);
            let _ = self.invoke_bin("release", &bin);
            return;
        }
        let _ = self.invoke("release", &format!("[{index}]"));
    }
    fn import(
        &self,
        data: &Datum,
        limits: ConversionLimits,
        service: &str,
    ) -> Result<ValueId, EvalError> {
        #[cfg(light_bbp)]
        if let Some(bbp) = self.0.application.direct_host()
            && self.0.application.builtin_registry.get()
        {
            let is_macro = service == "importMacroForm";
            let index = self.enter(|| {
                let (index, snapshot_res) = bbp
                    .call_direct(
                        self.0.generation,
                        "importSnapshot",
                        |heap| {
                            use bbp_host::bbp_vm::value;
                            let desc = self.0.bridge.borrow_mut().encode_direct(
                                heap,
                                data,
                                &self.0.control,
                                limits,
                            )?;
                            let fields = [
                                desc,
                                value::boolean(is_macro),
                                value::number(limits.nodes as f64),
                                value::number(limits.depth as f64),
                            ];
                            Ok(direct_bridge::make_array(heap, &fields))
                        },
                        |heap, val| {
                            let id_val = Bridge::decode_bbp_array_elem(heap, val, 0)?;
                            let id = direct_bridge::read_id(id_val)?;
                            let snap_val = Bridge::decode_bbp_array_elem(heap, val, 1)?;
                            let res = self.0.bridge.borrow_mut().decode_bbp(
                                heap,
                                snap_val,
                                &self.0.control,
                                limits,
                                true,
                            );
                            Ok((id, res))
                        },
                    )
                    .map_err(EvalError)?;
                if let Err(error) = snapshot_res {
                    self.release_index(index);
                    return Err(error);
                }
                Ok(index)
            })?;
            return Ok(self.value(index));
        }
        let index = self.enter(|| {
            // Only the embedded BBP service supports the combined request.
            // Other script hosts keep the two calls from the public ABI.
            #[cfg(light_bbp)]
            let bundled = self.0.application.builtin_registry.get();
            #[cfg(not(light_bbp))]
            let bundled = false;
            #[cfg(light_bbp)]
            let reply = if self.0.application.bin_host().is_some() {
                let mut bin = Vec::with_capacity(64);
                if bundled {
                    bbw1::write_array_head(&mut bin, 4);
                    self.0.bridge.borrow_mut().encode_bin(
                        &mut bin,
                        data,
                        &self.0.control,
                        limits,
                    )?;
                    bbw1::write_bool(&mut bin, service == "importMacroForm");
                    bbw1::write_usize(&mut bin, limits.nodes);
                    bbw1::write_usize(&mut bin, limits.depth);
                    self.invoke_bin("importSnapshot", &bin)?
                } else {
                    bbw1::write_array_head(&mut bin, 1);
                    self.0.bridge.borrow_mut().encode_bin(
                        &mut bin,
                        data,
                        &self.0.control,
                        limits,
                    )?;
                    self.invoke_bin(service, &bin)?
                }
            } else {
                let mut arguments = String::from("[");
                self.0
                    .bridge
                    .borrow_mut()
                    .encode(&mut arguments, data, &self.0.control, limits)?;
                if bundled {
                    write!(
                        arguments,
                        ",{},{},{}]",
                        service == "importMacroForm",
                        limits.nodes,
                        limits.depth
                    )
                    .unwrap();
                    self.invoke("importSnapshot", &arguments)?
                } else {
                    arguments.push(']');
                    self.invoke(service, &arguments)?
                }
            };
            #[cfg(not(light_bbp))]
            let reply = {
                let mut arguments = String::from("[");
                self.0
                    .bridge
                    .borrow_mut()
                    .encode(&mut arguments, data, &self.0.control, limits)?;
                arguments.push(']');
                self.invoke(service, &arguments)?
            };
            let index = if bundled { reply.at(0) } else { &reply }.id()?;
            let snapshot = (|| {
                let exported;
                let descriptor = if bundled {
                    reply.at(1)
                } else {
                    #[cfg(light_bbp)]
                    if self.0.application.bin_host().is_some() {
                        let mut bin = Vec::with_capacity(20);
                        bbw1::write_array_head(&mut bin, 3);
                        bbw1::write_u64(&mut bin, index);
                        bbw1::write_usize(&mut bin, limits.nodes);
                        bbw1::write_usize(&mut bin, limits.depth);
                        exported = self.invoke_bin("exportForm", &bin)?;
                    } else {
                        exported = self.invoke(
                            "exportForm",
                            &format!("[{index},{},{}]", limits.nodes, limits.depth),
                        )?;
                    }
                    #[cfg(not(light_bbp))]
                    {
                        exported = self.invoke(
                            "exportForm",
                            &format!("[{index},{},{}]", limits.nodes, limits.depth),
                        )?;
                    }
                    &exported
                };
                self.0
                    .bridge
                    .borrow_mut()
                    .decode(descriptor, &self.0.control, limits, true)?;
                Ok(())
            })();
            if let Err(error) = snapshot {
                self.release_index(index);
                return Err(error);
            }
            Ok(index)
        })?;
        Ok(self.value(index))
    }
}

impl MacroEvaluator for HostEvaluator {
    fn heap(&self) -> usize {
        self.0.generation.try_into().unwrap_or_default()
    }
    #[cfg(light_bbp)]
    fn register_readers(
        &self,
        registration: crate::reader_registration::Registration<'_>,
    ) -> Result<(), EvalError> {
        // External hosts receive the same JavaScript units as V8.
        if !self.0.application.builtin_registry.get() {
            return registration.evaluate(self);
        }
        let result = self.enter_recoverable(|| {
            if self.0.application.bin_host().is_some() {
                let args = self
                    .0
                    .application
                    .reader_arguments_bin(&registration, self.0.interactive);
                return self.invoke_bin_recoverable("registerReaderRows", &args);
            }
            let args = self
                .0
                .application
                .reader_arguments(&registration, self.0.interactive);
            self.invoke_recoverable("registerReaderRows", &args)
        })?;
        match result {
            Json::Boolean(true) => Ok(()),
            // Evaluating the original unit is observable if a macro replaced eval.
            Json::Boolean(false) => registration.evaluate(self),
            _ => Err(EvalError("Invalid reader registration reply".into())),
        }
    }
    fn sync_catalog(
        &self,
        cursor: usize,
        bundles: usize,
        new_protocols: &[String],
    ) -> Result<(), EvalError> {
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let mut bin = Vec::with_capacity(32 + new_protocols.len() * 16);
            bbw1::write_array_head(&mut bin, 3);
            bbw1::write_usize(&mut bin, cursor);
            bbw1::write_usize(&mut bin, bundles);
            bbw1::write_array_head(&mut bin, new_protocols.len());
            for name in new_protocols {
                bbw1::write_str(&mut bin, name);
            }
            return self
                .enter_recoverable(|| self.invoke_bin_recoverable("syncCatalog", &bin).map(drop));
        }
        let mut args = format!("[{cursor},{bundles},[");
        for (index, name) in new_protocols.iter().enumerate() {
            if index > 0 {
                args.push(',');
            }
            crate::source_map::json_string(&mut args, name);
        }
        args.push_str("]]");
        self.enter_recoverable(|| self.invoke_recoverable("syncCatalog", &args).map(drop))
    }
    fn gensym_scope(
        &self,
        serial: u64,
        prefix: &str,
        retired: &str,
        native: bool,
    ) -> Result<(), EvalError> {
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let mut bin = Vec::with_capacity(32 + prefix.len() + retired.len());
            bbw1::write_array_head(&mut bin, 4);
            bbw1::write_u64(&mut bin, serial);
            bbw1::write_str(&mut bin, prefix);
            bbw1::write_str(&mut bin, retired);
            bbw1::write_bool(&mut bin, native);
            return self
                .enter_recoverable(|| self.invoke_bin_recoverable("gensymScope", &bin).map(drop));
        }
        let mut args = format!("[{serial},");
        crate::source_map::json_string(&mut args, prefix);
        args.push(',');
        crate::source_map::json_string(&mut args, retired);
        write!(args, ",{native}]").unwrap();
        self.enter_recoverable(|| self.invoke_recoverable("gensymScope", &args).map(drop))
    }
    fn control(&self) -> ExecutionControl {
        self.0.control.clone()
    }
    fn reader_namespaces(
        &self,
    ) -> Option<Rc<RefCell<crate::reader_registration::ReaderNamespaces>>> {
        Some(self.0.reader_namespaces.clone())
    }
    fn environment_extensions(&self) -> Option<crate::evaluator::EnvironmentTracking> {
        Some(self.0.environment_extensions.clone())
    }
    fn evaluate_unit(&self, source: &str) -> Result<ValueId, EvalError> {
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let mut bin = Vec::with_capacity(16 + source.len());
            bbw1::write_array_head(&mut bin, 1);
            bbw1::write_str(&mut bin, source);
            let index = self.enter_recoverable(|| {
                self.invoke_bin_recoverable("evaluate", &bin)?
                    .id()
                    .map_err(HostFailure::Fatal)
            })?;
            return Ok(self.value(index));
        }
        let mut arguments = String::from("[");
        write_text(&mut arguments, source.encode_utf16());
        arguments.push(']');
        let index =
            self.enter_recoverable(|| self.invoke_id_recoverable("evaluate", &arguments))?;
        Ok(self.value(index))
    }
    #[cfg(light_bbp)]
    fn source_macro_function(&self, identity: usize, source: &str) -> Result<ValueId, EvalError> {
        self.evaluate_project_macro(identity, source)
    }
    fn compiler_frontier(&self, next: Option<usize>) -> Result<(), EvalError> {
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let mut bin = Vec::with_capacity(16);
            bbw1::write_array_head(&mut bin, 1);
            match next {
                Some(next) => bbw1::write_usize(&mut bin, next),
                None => bbw1::write_null(&mut bin),
            }
            return self.enter_recoverable(|| {
                self.invoke_bin_recoverable("compilerFrontier", &bin)
                    .map(drop)
            });
        }
        // Even an empty analysis can call user hooks on entry and exit.
        // Keep both calls synchronous, with private storage on reentry.
        let mut buf = [0; usize::MAX.ilog10() as usize + 3];
        let arguments = match next {
            Some(next) => {
                std::str::from_utf8(frame_bytes(&mut buf, format_args!("[{next}]"))).unwrap()
            }
            None => "[null]",
        };
        self.enter_recoverable(|| {
            self.invoke_recoverable("compilerFrontier", arguments)
                .map(drop)
        })
    }
    fn call(&self, function: ValueId, arguments: &[ValueId]) -> Result<ValueId, EvalError> {
        self.call_value(function, arguments, None)
    }
    #[cfg(light_bbp)]
    fn invoke_macro(
        &self,
        function: ValueId,
        args: &[ValueId],
        call: &Form,
        origin: ExpansionOrigin,
        limits: ConversionLimits,
    ) -> Result<Form, EvalError> {
        let queue = self.0.application.builtin_registry.get() && !self.0.interactive;
        let value = self.call_value(function, args, queue.then_some(limits));
        crate::evaluator::export_macro_result(self, value, args, call, origin, limits)
    }
    fn import_form(&self, form: &Form, limits: ConversionLimits) -> Result<ValueId, EvalError> {
        self.0.bridge.borrow_mut().retain(form.view());
        self.import(form.view().data(), limits, "importForm")
    }
    fn import_macro_form(
        &self,
        form: &Form,
        limits: ConversionLimits,
    ) -> Result<ValueId, EvalError> {
        self.0.bridge.borrow_mut().retain(form.view());
        self.import(form.view().data(), limits, "importMacroForm")
    }
    fn import_environment(
        &self,
        data: &Datum,
        limits: ConversionLimits,
    ) -> Result<ValueId, EvalError> {
        let D::Collection {
            kind: C::Map,
            children,
        } = data.kind()
        else {
            return self.import_data(data, limits);
        };
        if data.metadata().is_some() || self.0.bridge.borrow().importing_environment {
            return self.import_data(data, limits);
        }
        self.0.bridge.borrow_mut().importing_environment = true;
        #[cfg(light_bbp)]
        if let Some(bbp) = self.0.application.direct_host() {
            let result = self.enter_recoverable(|| {
                let (id, snapshots) = bbp
                    .call_direct(
                        self.0.generation,
                        "importEnvironment",
                        |heap| {
                            use bbp_host::bbp_vm::value;
                            let env_val = self.0.bridge.borrow_mut().encode_environment_direct(
                                heap,
                                children,
                                &self.0.control,
                                limits,
                            )?;
                            let fields = [
                                env_val,
                                value::number(limits.nodes as f64),
                                value::number(limits.depth as f64),
                            ];
                            Ok(direct_bridge::make_array(heap, &fields))
                        },
                        |heap, val| {
                            use bbp_host::bbp_vm::value;
                            let id_val = Bridge::decode_bbp_array_elem(heap, val, 0)?;
                            let id = direct_bridge::read_id(id_val)?;
                            let snaps_val = Bridge::decode_bbp_array_elem(heap, val, 1)?;
                            let reuse_val = Bridge::decode_bbp_array_elem(heap, val, 2)?;
                            let reuse = value::is_bool(reuse_val) && value::flag(reuse_val);
                            let res: Result<(), EvalError> = (|| {
                                let n = Bridge::decode_bbp_array_len(heap, snaps_val)?;
                                let mut bridge = self.0.bridge.borrow_mut();
                                for i in 0..n {
                                    let snap = Bridge::decode_bbp_array_elem(heap, snaps_val, i)?;
                                    bridge.decode_bbp(heap, snap, &self.0.control, limits, true)?;
                                }
                                if !reuse {
                                    bridge.environments.clear_children();
                                }
                                Ok(())
                            })();
                            Ok((id, res))
                        },
                    )
                    .map_err(|message| {
                        let error = EvalError(message);
                        if is_terminal_bridge_error(&error.0) {
                            HostFailure::Fatal(error)
                        } else {
                            HostFailure::Recoverable(error)
                        }
                    })?;
                if let Err(e) = snapshots {
                    self.release_index(id);
                    return Err(if is_terminal_bridge_error(&e.0) {
                        HostFailure::Fatal(e)
                    } else {
                        HostFailure::Recoverable(e)
                    });
                }
                Ok(self.value(id))
            });
            let mut bridge = self.0.bridge.borrow_mut();
            bridge.importing_environment = false;
            if result.is_err() {
                bridge.environments = Default::default();
            }
            return result;
        }
        let result = self.enter_recoverable(|| {
            let map_err = |e: EvalError| {
                if is_terminal_bridge_error(&e.0) {
                    HostFailure::Fatal(e)
                } else {
                    HostFailure::Recoverable(e)
                }
            };
            #[cfg(light_bbp)]
            let result = if self.0.application.bin_host().is_some() {
                let mut bin = Vec::with_capacity(64);
                bbw1::write_array_head(&mut bin, 3);
                self.0
                    .bridge
                    .borrow_mut()
                    .encode_environment_bin(&mut bin, children, &self.0.control, limits)
                    .map_err(map_err)?;
                bbw1::write_usize(&mut bin, limits.nodes);
                bbw1::write_usize(&mut bin, limits.depth);
                self.invoke_bin("importEnvironment", &bin).map_err(map_err)?
            } else {
                let mut args = String::from("[");
                self.0
                    .bridge
                    .borrow_mut()
                    .encode_environment(&mut args, children, &self.0.control, limits)
                    .map_err(map_err)?;
                write!(args, ",{},{}]", limits.nodes, limits.depth).unwrap();
                self.invoke("importEnvironment", &args).map_err(map_err)?
            };
            #[cfg(not(light_bbp))]
            let result = {
                let mut args = String::from("[");
                self.0
                    .bridge
                    .borrow_mut()
                    .encode_environment(&mut args, children, &self.0.control, limits)
                    .map_err(map_err)?;
                write!(args, ",{},{}]", limits.nodes, limits.depth).unwrap();
                self.invoke("importEnvironment", &args).map_err(map_err)?
            };
            let id = result.at(0).id().map_err(map_err)?;
            let snapshots = (|| {
                let mut bridge = self.0.bridge.borrow_mut();
                for snapshot in result.at(1).items()? {
                    bridge.decode(snapshot, &self.0.control, limits, true)?;
                }
                if !matches!(result.at(2), Json::Boolean(true)) {
                    bridge.environments.clear_children();
                }
                Ok(())
            })();
            if let Err(e) = snapshots {
                self.release_index(id);
                return Err(map_err(e));
            }
            Ok(self.value(id))
        });
        let mut bridge = self.0.bridge.borrow_mut();
        bridge.importing_environment = false;
        if result.is_err() {
            bridge.environments = Default::default();
        }
        result
    }
    fn macro_arguments(
        &self,
        form: ValueId,
        _: &Form,
        limits: ConversionLimits,
    ) -> Result<Vec<ValueId>, EvalError> {
        let form = self.check(form)?;
        #[cfg(light_bbp)]
        if let Some(bbp) = self.0.application.direct_host() {
            let indices = self.enter(|| {
                let (ids, snapshots) = bbp
                    .call_direct(
                        self.0.generation,
                        "macroArguments",
                        |heap| {
                            use bbp_host::bbp_vm::value;
                            let fields = [
                                value::number(form as f64),
                                value::number(limits.nodes as f64),
                                value::number(limits.depth as f64),
                            ];
                            Ok(direct_bridge::make_array(heap, &fields))
                        },
                        |heap, val| {
                            let ids_val = Bridge::decode_bbp_array_elem(heap, val, 0)?;
                            let id_len = Bridge::decode_bbp_array_len(heap, ids_val)?;
                            let mut ids = Vec::with_capacity(id_len as usize);
                            for i in 0..id_len {
                                let item = Bridge::decode_bbp_array_elem(heap, ids_val, i)?;
                                ids.push(direct_bridge::read_id(item)?);
                            }
                            let snaps_val = Bridge::decode_bbp_array_elem(heap, val, 1)?;
                            let snap_res: Result<(), EvalError> = (|| {
                                let sn = Bridge::decode_bbp_array_len(heap, snaps_val)?;
                                let mut bridge = self.0.bridge.borrow_mut();
                                for i in 0..sn {
                                    let snap = Bridge::decode_bbp_array_elem(heap, snaps_val, i)?;
                                    bridge.decode_bbp(heap, snap, &self.0.control, limits, true)?;
                                }
                                Ok(())
                            })();
                            Ok((ids, snap_res))
                        },
                    )
                    .map_err(EvalError)?;
                if let Err(error) = snapshots {
                    for id in ids {
                        self.release_index(id);
                    }
                    return Err(error);
                }
                Ok(ids)
            })?;
            return Ok(indices.into_iter().map(|id| self.value(id)).collect());
        }
        let indices = self.enter(|| {
            #[cfg(light_bbp)]
            let result = if self.0.application.bin_host().is_some() {
                let mut bin = Vec::with_capacity(24);
                bbw1::write_array_head(&mut bin, 3);
                bbw1::write_u64(&mut bin, form);
                bbw1::write_usize(&mut bin, limits.nodes);
                bbw1::write_usize(&mut bin, limits.depth);
                self.invoke_bin("macroArguments", &bin)?
            } else {
                self.invoke(
                    "macroArguments",
                    &format!("[{form},{},{}]", limits.nodes, limits.depth),
                )?
            };
            #[cfg(not(light_bbp))]
            let result = self.invoke(
                "macroArguments",
                &format!("[{form},{},{}]", limits.nodes, limits.depth),
            )?;
            let ids = result
                .at(0)
                .items()?
                .iter()
                .map(Json::id)
                .collect::<Result<Vec<_>, _>>()?;
            let snapshots = (|| {
                for snapshot in result.at(1).items()? {
                    self.0
                        .bridge
                        .borrow_mut()
                        .decode(snapshot, &self.0.control, limits, true)?;
                }
                Ok(())
            })();
            if let Err(error) = snapshots {
                for id in ids {
                    self.release_index(id);
                }
                return Err(error);
            }
            Ok(ids)
        })?;
        Ok(indices.into_iter().map(|id| self.value(id)).collect())
    }
    fn import_data(&self, data: &Datum, limits: ConversionLimits) -> Result<ValueId, EvalError> {
        self.import(data, limits, "importForm")
    }
    fn export_form(
        &self,
        id: ValueId,
        call: &Form,
        origin: ExpansionOrigin,
        limits: ConversionLimits,
    ) -> Result<Form, EvalError> {
        let id = self.check(id)?;
        #[cfg(light_bbp)]
        if let Some(bbp) = self.0.application.direct_host() {
            let data = self.enter(|| {
                bbp.call_direct(
                    self.0.generation,
                    "exportForm",
                    |heap| {
                        use bbp_host::bbp_vm::value;
                        let fields = [
                            value::number(id as f64),
                            value::number(limits.nodes as f64),
                            value::number(limits.depth as f64),
                        ];
                        Ok(direct_bridge::make_array(heap, &fields))
                    },
                    |heap, val| {
                        self.0.bridge.borrow_mut().decode_bbp(
                            heap,
                            val,
                            &self.0.control,
                            limits,
                            false,
                        )
                    },
                )
                .map_err(EvalError)
            })?;
            return Ok(Form::from_bridge_expansion(
                data,
                call,
                origin,
                &self.0.bridge.borrow().forms,
            ));
        }
        let data = self.enter(|| {
            #[cfg(light_bbp)]
            let descriptor = if self.0.application.bin_host().is_some() {
                let mut bin = Vec::with_capacity(24);
                bbw1::write_array_head(&mut bin, 3);
                bbw1::write_u64(&mut bin, id);
                bbw1::write_usize(&mut bin, limits.nodes);
                bbw1::write_usize(&mut bin, limits.depth);
                self.invoke_bin("exportForm", &bin)?
            } else {
                self.invoke(
                    "exportForm",
                    &format!("[{id},{},{}]", limits.nodes, limits.depth),
                )?
            };
            #[cfg(not(light_bbp))]
            let descriptor = self.invoke(
                "exportForm",
                &format!("[{id},{},{}]", limits.nodes, limits.depth),
            )?;
            self.0
                .bridge
                .borrow_mut()
                .decode(&descriptor, &self.0.control, limits, false)
        })?;
        Ok(Form::from_bridge_expansion(
            data,
            call,
            origin,
            &self.0.bridge.borrow().forms,
        ))
    }
    #[cfg(light_bbp)]
    fn release_expansion(&self, result: Option<ValueId>, arguments: &[ValueId]) {
        let ids = result.into_iter().chain(arguments.iter().copied());
        if !self.0.application.builtin_registry.get()
            || ids.clone().any(|id| self.check(id).is_err())
        {
            for id in ids {
                let _ = self.release(id);
            }
            return;
        }
        if result.is_none() && arguments.is_empty() {
            return;
        }
        let _ = self.enter(|| {
            #[cfg(light_bbp)]
            if let Some(bbp) = self.0.application.direct_host() {
                bbp.call_direct(
                    self.0.generation,
                    "releaseExpansion",
                    |heap| {
                        use bbp_host::bbp_vm::value;
                        let count = usize::from(result.is_some()) + arguments.len();
                        if count <= 16 {
                            let mut buf = [value::js_undefined(); 16];
                            for (dst, id) in buf.iter_mut().zip(ids.clone()) {
                                *dst = value::number(id.index as f64);
                            }
                            Ok(direct_bridge::make_array(heap, &buf[..count]))
                        } else {
                            let mut vals = bbp_host::bbp_rt::ArenaVec::new();
                            for id in ids.clone() {
                                vals.push(value::number(id.index as f64));
                            }
                            Ok(direct_bridge::make_array(heap, &vals[..]))
                        }
                    },
                    |_heap, _val| Ok(()),
                )
                .map_err(EvalError)?;
                let mut handles = self.0.handles.borrow_mut();
                for id in ids {
                    handles.remove(&id.index);
                }
                return Ok(());
            }
            if self.0.application.bin_host().is_some() {
                let count = usize::from(result.is_some()) + arguments.len();
                let mut bin = Vec::with_capacity(8 + count * 5);
                bbw1::write_array_head(&mut bin, count);
                for id in ids.clone() {
                    bbw1::write_u64(&mut bin, id.index);
                }
                self.invoke_bin("releaseExpansion", &bin)?;
            } else {
                let mut text = String::from("[");
                for (i, id) in ids.clone().enumerate() {
                    if i > 0 {
                        text.push(',');
                    }
                    write!(text, "{}", id.index).unwrap();
                }
                text.push(']');
                self.invoke("releaseExpansion", &text)?;
            }
            let mut handles = self.0.handles.borrow_mut();
            for id in ids {
                handles.remove(&id.index);
            }
            Ok(())
        });
    }
    fn release(&self, id: ValueId) -> Result<(), EvalError> {
        let id = self.check(id)?;
        #[cfg(light_bbp)]
        if let Some(bbp) = self.0.application.direct_host()
            && !bbp.is_setup_stage()
        {
            self.enter(|| {
                bbp.call_direct(
                    self.0.generation,
                    "release",
                    |heap| {
                        let v = bbp_host::bbp_vm::value::number(id as f64);
                        Ok(direct_bridge::make_array(heap, &[v]))
                    },
                    |_heap, _val| Ok(()),
                )
                .map_err(EvalError)
            })?;
            self.0.handles.borrow_mut().remove(&id);
            return Ok(());
        }
        #[cfg(light_bbp)]
        if self.0.application.bin_host().is_some() {
            let mut bin = Vec::with_capacity(12);
            bbw1::write_array_head(&mut bin, 1);
            bbw1::write_u64(&mut bin, id);
            self.enter(|| self.invoke_bin("release", &bin).map(drop))?;
            self.0.handles.borrow_mut().remove(&id);
            return Ok(());
        }
        self.enter(|| self.invoke("release", &format!("[{id}]")).map(drop))?;
        #[cfg(light_bbp)]
        self.0.handles.borrow_mut().remove(&id);
        Ok(())
    }
}

impl CompilerEvaluator for HostEvaluator {
    #[cfg(light_bbp)]
    fn project_prepared(&self) -> bool {
        self.0.application.prepared();
        self.clean_project_boundary()
    }
    #[cfg(light_bbp)]
    fn project_macro_boundary(&self) -> bool {
        self.clean_macro_boundary()
    }
    #[cfg(light_bbp)]
    fn project_usage(
        &self,
        keys: &[usize],
        hits: std::sync::Arc<crate::compiler_evaluator::ProjectHits>,
    ) {
        self.0.application.set_project_usage(keys, hits);
    }
    #[cfg(light_bbp)]
    fn project_ready(&self) -> Result<(), EvalError> {
        self.finish_project_setup()
    }
    #[cfg(light_bbp)]
    fn capture_project(
        &self,
        max_bytes: usize,
    ) -> Result<Option<std::sync::Arc<ProjectImage>>, EvalError> {
        self.capture_image(max_bytes)
    }
    #[cfg(light_bbp)]
    fn restore_project(&self, image: &ProjectImage) -> Result<(), EvalError> {
        self.restore_image(image)
    }
    #[cfg(light_bbp)]
    fn headroom_held(&self) -> usize {
        self.0.application.headroom.get()
    }
    fn export_data(&self, id: ValueId, limits: ConversionLimits) -> Result<Datum, EvalError> {
        let id = self.check(id)?;
        #[cfg(light_bbp)]
        if let Some(bbp) = self.0.application.direct_host() {
            return self.enter_recoverable(|| {
                bbp.call_direct(
                    self.0.generation,
                    "exportForm",
                    |heap| {
                        use bbp_host::bbp_vm::value;
                        let fields = [
                            value::number(id as f64),
                            value::number(limits.nodes as f64),
                            value::number(limits.depth as f64),
                        ];
                        Ok(direct_bridge::make_array(heap, &fields))
                    },
                    |heap, val| {
                        self.0.bridge.borrow_mut().decode_bbp(
                            heap,
                            val,
                            &self.0.control,
                            limits,
                            false,
                        )
                    },
                )
                .map_err(|message| {
                    if is_terminal_bridge_error(&message) {
                        HostFailure::Fatal(EvalError(message))
                    } else {
                        HostFailure::Recoverable(EvalError(message))
                    }
                })
            });
        }
        #[cfg(light_bbp)]
        let descriptor = if self.0.application.bin_host().is_some() {
            let mut bin = Vec::with_capacity(24);
            bbw1::write_array_head(&mut bin, 3);
            bbw1::write_u64(&mut bin, id);
            bbw1::write_usize(&mut bin, limits.nodes);
            bbw1::write_usize(&mut bin, limits.depth);
            self.enter_recoverable(|| self.invoke_bin_recoverable("exportForm", &bin))?
        } else {
            self.enter_recoverable(|| {
                self.invoke_recoverable(
                    "exportForm",
                    &format!("[{id},{},{}]", limits.nodes, limits.depth),
                )
            })?
        };
        #[cfg(not(light_bbp))]
        let descriptor = self.enter_recoverable(|| {
            self.invoke_recoverable(
                "exportForm",
                &format!("[{id},{},{}]", limits.nodes, limits.depth),
            )
        })?;
        self.0
            .bridge
            .borrow_mut()
            .decode(&descriptor, &self.0.control, limits, false)
    }
    fn value_roots(&self) -> Result<usize, EvalError> {
        self.enter(|| self.invoke_id("valueCount", "[]").map(|v| v as usize))
    }
    fn evaluate_js(&self, expression: &str) -> Result<ValueId, EvalError> {
        self.evaluate_unit(&format!("(rt) => ({expression}\n)"))
    }
    #[cfg(light_bbp)]
    fn install_registry(&self) -> Result<(), EvalError> {
        if self.0.application.builtin_registry.get() {
            if self.0.application.bin_host().is_some() {
                let mut bin = Vec::with_capacity(5);
                bbw1::write_array_head(&mut bin, 0);
                return self.enter(|| self.invoke_bin("installRegistry", &bin).map(drop));
            }
            return self.enter(|| self.invoke("installRegistry", "[]").map(drop));
        }
        let value = self.evaluate_js(include_str!("compiler_roots.js"))?;
        self.release(value)
    }
    fn install_compiler_service(
        self: Rc<Self>,
        name: &str,
        callback: UnitService,
    ) -> Result<(), EvalError> {
        let index = self.0.callbacks.borrow().len();
        self.0.callbacks.borrow_mut().push(callback);
        let state = &self.0;
        self.enter(|| {
            (state.host)
                .install(state.generation, name, index, false)
                .map_err(EvalError)
        })
    }
    #[cfg(light_bbp)]
    fn install_root_service(
        &self,
        callback: StringService,
        empty: crate::compiler_evaluator::NamespaceProbe,
    ) -> Result<(), EvalError> {
        let index = self.0.strings.borrow().len();
        self.install_string_service("__lightRootService", callback)?;
        if self.0.application.builtin_registry.get() {
            self.0
                .application
                .namespace_probe
                .replace(Some((index, empty)));
        }
        Ok(())
    }

    fn install_string_service(&self, name: &str, callback: StringService) -> Result<(), EvalError> {
        let index = self.0.strings.borrow().len();
        self.0.strings.borrow_mut().push(callback);
        let state = &self.0;
        self.enter(|| {
            (state.host)
                .install(state.generation, name, index, true)
                .map_err(EvalError)
        })
    }
    #[cfg(all(test, light_native))]
    fn number(&self, id: ValueId) -> Result<f64, EvalError> {
        let id = self.check(id)?;
        self.enter(|| match self.invoke("number", &format!("[{id}]"))? {
            Json::Number(value) => Ok(value),
            _ => Err(error("Expected Number")),
        })
    }
}

enum HostFailure {
    Recoverable(EvalError),
    Fatal(EvalError),
}

fn is_terminal_bridge_error(message: &str) -> bool {
    message.contains("Unsupported macro result ") && message.contains("limit")
}

fn error(message: &str) -> EvalError {
    EvalError(message.into())
}

/// Borrowed compiler data behind one provenance number (the V8 bridge's
/// wrapped `Provenance`). A BBP session reports unreachable tokens after
/// collection. Browser hosts keep them through the end of the session.
struct Borrowed {
    #[cfg(light_bbp)]
    _live: crate::compile_stats::Live,
    original: Datum,
    canonical: Option<Datum>,
    form: BridgeOccurrence,
}

#[derive(Default)]
struct Bridge {
    importing_environment: bool,
    environments: EnvironmentCache,
    forms:
        HashMap<usize, BridgeOccurrence, std::hash::BuildHasherDefault<ProvenanceIdentityHasher>>,
    // IDs never repeat, even after the collector has retired an entry.
    managed_tokens: bool,
    next_token: u32,
    borrowed: HashMap<u32, Borrowed>,
}

impl Bridge {
    fn retain(&mut self, form: FormView<'_>) {
        BridgeOccurrence::retain(&mut self.forms, form);
    }
    fn encode(
        &mut self,
        out: &mut String,
        data: &Datum,
        control: &ExecutionControl,
        limits: ConversionLimits,
    ) -> Result<(), EvalError> {
        let result = self.encode_node(
            out,
            data,
            control,
            limits.depth,
            &mut limits.nodes.clone(),
            (true, false, None),
        );
        self.forms.clear();
        result
    }
    fn encode_environment(
        &mut self,
        out: &mut String,
        children: &[Datum],
        control: &ExecutionControl,
        limits: ConversionLimits,
    ) -> Result<(), EvalError> {
        control.poll()?;
        if limits.depth < 2 || limits.nodes == 0 {
            control.invalidate();
            return Err(error("compiler input conversion limit"));
        }
        let mut remaining = limits.nodes - 1;
        let mut sharing = ChildImport::new();
        out.push_str("[\"map\",null,null,[");
        for (i, data) in children.iter().enumerate() {
            if i != 0 {
                out.push(',');
            }
            let value = i % 2 == 1;
            if value
                && let Some(slot) =
                    self.environments
                        .root(data, &mut remaining, limits.depth - 1, control)?
            {
                write!(out, "[\"environment\",null,null,{slot}]").unwrap();
            } else {
                self.encode_node(
                    out,
                    data,
                    control,
                    limits.depth - 1,
                    &mut remaining,
                    (value, value, value.then_some(&mut sharing)),
                )?;
            }
        }
        out.push_str("],null,null,[");
        for (i, (data, ())) in sharing.added.into_iter().enumerate() {
            if i != 0 {
                out.push(',');
            }
            let slot = self.environments.insert_child(data);
            // Decode fills each pair with its descriptor by index. JSON
            // cannot carry the native bridge's second reference to it.
            write!(out, "[{slot},null]").unwrap();
        }
        out.push_str("]]");
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn encode_node(
        &mut self,
        out: &mut String,
        data: &Datum,
        control: &ExecutionControl,
        depth: usize,
        remaining: &mut usize,
        (provenance, root, mut sharing): (bool, bool, Option<&mut ChildImport<()>>),
    ) -> Result<(), EvalError> {
        control.poll()?;
        if depth == 0 || *remaining == 0 {
            control.invalidate();
            return Err(error("compiler input conversion limit"));
        }
        if sharing.is_some()
            && let Some(slot) = self.environments.child(data, remaining, depth, control)?
        {
            write!(out, "[\"environment\",null,null,{slot}").unwrap();
            if root && let Some(id) = self.environments.insert_root(data) {
                write!(out, ",null,{id}").unwrap();
            }
            out.push(']');
            return Ok(());
        }
        *remaining -= 1;
        let tag = match data.kind() {
            D::Nil => "nil",
            D::Boolean(_) => "bool",
            D::Integer(_) | D::Double(_) | D::Ratio { .. } => "number",
            D::CompilerLiteral {
                kind: L::BigInteger,
                ..
            } => "number",
            D::Character(_) => "character",
            D::String(_) => "string",
            D::Symbol(_) => "symbol",
            D::Keyword(_) => "keyword",
            D::Collection { kind, .. } => match kind {
                C::List | C::AnonymousFn => "list",
                C::Vector => "vector",
                C::Map => "map",
                C::Set => "set",
            },
            D::CompilerLiteral { kind, .. } => match kind {
                L::Regex => "regex",
                L::Instant => "instant",
                L::Uuid => "uuid",
                L::JsArray => "js-array",
                L::JsObject => "js-object",
                L::Queue => "queue",
                L::BigInteger => unreachable!(),
            },
        };
        let token = if provenance {
            self.next_token = self
                .next_token
                .checked_add(1)
                .ok_or_else(|| error("compiler provenance limit"))?;
            let id = self.next_token;
            self.borrowed.insert(
                id,
                Borrowed {
                    #[cfg(light_bbp)]
                    _live: crate::compile_stats::Live::new(
                        &crate::compile_stats::LIVE_BRIDGE_PAYLOADS,
                    ),
                    original: data.clone(),
                    canonical: None,
                    form: BridgeOccurrence::for_token(self.forms.get(&data.identity())),
                },
            );
            Some(id)
        } else {
            None
        };
        out.push_str("[\"");
        out.push_str(tag);
        match token {
            Some(id) if self.managed_tokens => write!(out, "\",{{\"$p\":{id}}},").unwrap(),
            Some(id) => write!(out, "\",{id},").unwrap(),
            None => out.push_str("\",null,"),
        }
        match data.metadata() {
            Some(meta) => self.encode_node(
                out,
                &meta,
                control,
                depth - 1,
                remaining,
                (provenance, false, sharing.as_deref_mut()),
            )?,
            None => out.push_str("null"),
        }
        match data.kind() {
            D::Nil => {}
            D::Boolean(value) => {
                let _ = write!(out, ",{value}");
            }
            D::Integer(value) => write_number(out, *value as f64),
            D::Double(value) => write_number(out, *value),
            D::Ratio {
                numerator,
                denominator,
            } => write_number(out, *numerator as f64 / *denominator as f64),
            D::Character(value) => {
                out.push(',');
                write_text(out, [*value]);
            }
            D::String(value) => {
                out.push(',');
                write_text(out, value.iter().copied());
            }
            D::Symbol(name) | D::Keyword(name) => {
                out.push(',');
                match name.namespace() {
                    Some(ns) => write_text(out, ns.iter().copied()),
                    None => out.push_str("null"),
                }
                out.push(',');
                write_text(out, name.name().iter().copied());
            }
            D::Collection { children, .. } => {
                out.push_str(",[");
                for (i, child) in children.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    self.encode_node(
                        out,
                        child,
                        control,
                        depth - 1,
                        remaining,
                        (provenance, false, sharing.as_deref_mut()),
                    )?;
                }
                out.push(']');
            }
            D::CompilerLiteral {
                kind: L::BigInteger,
                payload,
            } => {
                let D::String(text) = payload.kind() else {
                    return Err(error("invalid Number payload"));
                };
                let value = String::from_utf16(text)
                    .ok()
                    .and_then(|s| s.parse::<f64>().ok())
                    .ok_or_else(|| error("invalid Number payload"))?;
                write_number(out, value);
            }
            D::CompilerLiteral { payload, .. } => {
                out.push(',');
                self.encode_node(
                    out,
                    payload,
                    control,
                    depth - 1,
                    remaining,
                    (provenance, false, sharing.as_deref_mut()),
                )?;
            }
        }
        if let Some(sharing) = sharing {
            let slot = if root {
                self.environments.insert_root(data)
            } else {
                None
            };
            let update = sharing.remember(data, ());
            if slot.is_some() || update.is_some() {
                out.push_str(",null,");
                if let Some(slot) = slot {
                    write!(out, "{slot}").unwrap();
                } else {
                    out.push_str("null");
                }
                if let Some(index) = update {
                    write!(out, ",{index}").unwrap();
                }
            }
        }
        out.push(']');
        Ok(())
    }
    #[cfg(light_bbp)]
    fn encode_bin(
        &mut self,
        out: &mut Vec<u8>,
        data: &Datum,
        control: &ExecutionControl,
        limits: ConversionLimits,
    ) -> Result<(), EvalError> {
        let result = self.encode_node_bin(
            out,
            data,
            control,
            limits.depth,
            &mut limits.nodes.clone(),
            (true, false, None),
        );
        self.forms.clear();
        result
    }
    #[cfg(light_bbp)]
    fn encode_environment_bin(
        &mut self,
        out: &mut Vec<u8>,
        children: &[Datum],
        control: &ExecutionControl,
        limits: ConversionLimits,
    ) -> Result<(), EvalError> {
        control.poll()?;
        if limits.depth < 2 || limits.nodes == 0 {
            control.invalidate();
            return Err(error("compiler input conversion limit"));
        }
        let mut remaining = limits.nodes - 1;
        let mut sharing = ChildImport::new();
        bbw1::write_array_head(out, 7);
        bbw1::write_str(out, "map");
        bbw1::write_null(out);
        bbw1::write_null(out);
        bbw1::write_array_head(out, children.len());
        for (i, data) in children.iter().enumerate() {
            let value = i % 2 == 1;
            if value
                && let Some(slot) =
                    self.environments
                        .root(data, &mut remaining, limits.depth - 1, control)?
            {
                bbw1::write_array_head(out, 4);
                bbw1::write_str(out, "environment");
                bbw1::write_null(out);
                bbw1::write_null(out);
                bbw1::write_usize(out, slot);
            } else {
                self.encode_node_bin(
                    out,
                    data,
                    control,
                    limits.depth - 1,
                    &mut remaining,
                    (value, value, value.then_some(&mut sharing)),
                )?;
            }
        }
        bbw1::write_null(out);
        bbw1::write_null(out);
        bbw1::write_array_head(out, sharing.added.len());
        for (data, ()) in sharing.added {
            let slot = self.environments.insert_child(data);
            bbw1::write_array_head(out, 2);
            bbw1::write_usize(out, slot);
            bbw1::write_null(out);
        }
        Ok(())
    }
    #[cfg(light_bbp)]
    #[allow(clippy::too_many_arguments)]
    fn encode_node_bin(
        &mut self,
        out: &mut Vec<u8>,
        data: &Datum,
        control: &ExecutionControl,
        depth: usize,
        remaining: &mut usize,
        (provenance, root, mut sharing): (bool, bool, Option<&mut ChildImport<()>>),
    ) -> Result<(), EvalError> {
        control.poll()?;
        if depth == 0 || *remaining == 0 {
            control.invalidate();
            return Err(error("compiler input conversion limit"));
        }
        if sharing.is_some()
            && let Some(slot) = self.environments.child(data, remaining, depth, control)?
        {
            let root_id = if root {
                self.environments.insert_root(data)
            } else {
                None
            };
            bbw1::write_array_head(out, if root_id.is_some() { 6 } else { 4 });
            bbw1::write_str(out, "environment");
            bbw1::write_null(out);
            bbw1::write_null(out);
            bbw1::write_usize(out, slot);
            if let Some(id) = root_id {
                bbw1::write_null(out);
                bbw1::write_usize(out, id);
            }
            return Ok(());
        }
        *remaining -= 1;
        let tag = match data.kind() {
            D::Nil => "nil",
            D::Boolean(_) => "bool",
            D::Integer(_) | D::Double(_) | D::Ratio { .. } => "number",
            D::CompilerLiteral {
                kind: L::BigInteger,
                ..
            } => "number",
            D::Character(_) => "character",
            D::String(_) => "string",
            D::Symbol(_) => "symbol",
            D::Keyword(_) => "keyword",
            D::Collection { kind, .. } => match kind {
                C::List | C::AnonymousFn => "list",
                C::Vector => "vector",
                C::Map => "map",
                C::Set => "set",
            },
            D::CompilerLiteral { kind, .. } => match kind {
                L::Regex => "regex",
                L::Instant => "instant",
                L::Uuid => "uuid",
                L::JsArray => "js-array",
                L::JsObject => "js-object",
                L::Queue => "queue",
                L::BigInteger => unreachable!(),
            },
        };
        let token = if provenance {
            self.next_token = self
                .next_token
                .checked_add(1)
                .ok_or_else(|| error("compiler provenance limit"))?;
            let id = self.next_token;
            self.borrowed.insert(
                id,
                Borrowed {
                    _live: crate::compile_stats::Live::new(
                        &crate::compile_stats::LIVE_BRIDGE_PAYLOADS,
                    ),
                    original: data.clone(),
                    canonical: None,
                    form: BridgeOccurrence::for_token(self.forms.get(&data.identity())),
                },
            );
            Some(id)
        } else {
            None
        };
        let count_pos = bbw1::begin_array(out);
        let mut count = 3u32;
        bbw1::write_str(out, tag);
        match token {
            Some(id) if self.managed_tokens => bbw1::write_token(out, id),
            Some(id) => bbw1::write_u64(out, u64::from(id)),
            None => bbw1::write_null(out),
        }
        match data.metadata() {
            Some(meta) => self.encode_node_bin(
                out,
                &meta,
                control,
                depth - 1,
                remaining,
                (provenance, false, sharing.as_deref_mut()),
            )?,
            None => bbw1::write_null(out),
        }
        match data.kind() {
            D::Nil => {}
            D::Boolean(value) => {
                bbw1::write_bool(out, *value);
                count += 1;
            }
            D::Integer(value) => {
                bbw1::write_f64(out, *value as f64);
                count += 1;
            }
            D::Double(value) => {
                bbw1::write_f64(out, *value);
                count += 1;
            }
            D::Ratio {
                numerator,
                denominator,
            } => {
                bbw1::write_f64(out, *numerator as f64 / *denominator as f64);
                count += 1;
            }
            D::Character(value) => {
                bbw1::write_utf16(out, &[*value]);
                count += 1;
            }
            D::String(value) => {
                bbw1::write_utf16(out, value);
                count += 1;
            }
            D::Symbol(name) | D::Keyword(name) => {
                match name.namespace() {
                    Some(ns) => bbw1::write_utf16(out, ns),
                    None => bbw1::write_null(out),
                }
                bbw1::write_utf16(out, name.name());
                count += 2;
            }
            D::Collection { children, .. } => {
                bbw1::write_array_head(out, children.len());
                for child in children.iter() {
                    self.encode_node_bin(
                        out,
                        child,
                        control,
                        depth - 1,
                        remaining,
                        (provenance, false, sharing.as_deref_mut()),
                    )?;
                }
                count += 1;
            }
            D::CompilerLiteral {
                kind: L::BigInteger,
                payload,
            } => {
                let D::String(text) = payload.kind() else {
                    return Err(error("invalid Number payload"));
                };
                let value = String::from_utf16(text)
                    .ok()
                    .and_then(|s| s.parse::<f64>().ok())
                    .ok_or_else(|| error("invalid Number payload"))?;
                bbw1::write_f64(out, value);
                count += 1;
            }
            D::CompilerLiteral { payload, .. } => {
                self.encode_node_bin(
                    out,
                    payload,
                    control,
                    depth - 1,
                    remaining,
                    (provenance, false, sharing.as_deref_mut()),
                )?;
                count += 1;
            }
        }
        if let Some(sharing) = sharing {
            let slot = if root {
                self.environments.insert_root(data)
            } else {
                None
            };
            let update = sharing.remember(data, ());
            if slot.is_some() || update.is_some() {
                bbw1::write_null(out);
                match slot {
                    Some(slot) => bbw1::write_usize(out, slot),
                    None => bbw1::write_null(out),
                }
                count += 2;
                if let Some(index) = update {
                    bbw1::write_usize(out, index);
                    count += 1;
                }
            }
        }
        bbw1::finish_array(out, count_pos, count);
        Ok(())
    }
    fn decode(
        &mut self,
        descriptor: &Json,
        control: &ExecutionControl,
        limits: ConversionLimits,
        snapshot: bool,
    ) -> Result<Datum, EvalError> {
        self.forms.clear();
        self.decode_node(
            descriptor,
            control,
            limits.depth,
            &mut limits.nodes.clone(),
            snapshot,
        )
        .map(|(value, _)| value)
    }
    fn decode_node(
        &mut self,
        descriptor: &Json,
        control: &ExecutionControl,
        depth: usize,
        remaining: &mut usize,
        snapshot: bool,
    ) -> Result<(Datum, Datum), EvalError> {
        control.poll()?;
        if depth == 0 || *remaining == 0 {
            control.invalidate();
            return Err(error("compiler output conversion limit"));
        }
        *remaining -= 1;
        // A compact snapshot still carries every edge. Only reuse the
        // immutable collection when every canonical child is the very
        // same Datum in the same slot. Check the parent token last, even
        // on a miss, so aliases and invalid edges keep their write order.
        match descriptor {
            Json::SnapshotScalar(id, value) if snapshot => self.finish_snapshot(*id, value.clone()),
            Json::Branch(kind, id, items) if snapshot => {
                self.snapshot_collection(*kind, *id, items, control, depth, remaining)
            }
            Json::SnapshotScalar(..) | Json::Branch(..) => {
                Err(error("unexpected snapshot descriptor"))
            }
            _ => self.decode_descriptor(descriptor, control, depth, remaining, snapshot),
        }
    }
    fn snapshot_collection(
        &mut self,
        kind: C,
        id: u32,
        items: &[Json],
        control: &ExecutionControl,
        depth: usize,
        remaining: &mut usize,
    ) -> Result<(Datum, Datum), EvalError> {
        let original = self.borrowed.get(&id).map(|b| b.original.clone());
        let prior = original.as_ref().and_then(|d| match d.kind() {
            D::Collection { kind: k, children }
                if *k == kind && children.len() == items.len() && d.metadata().is_none() =>
            {
                Some(children.as_ref())
            }
            _ => None,
        });
        let mut changed = prior.is_none().then(|| Vec::with_capacity(items.len()));
        for (i, item) in items.iter().enumerate() {
            let (_, child) = self.decode_node(item, control, depth - 1, remaining, true)?;
            if let Some(children) = &mut changed {
                children.push(child);
            } else if let Some(prior) = prior
                && prior[i].identity() != child.identity()
            {
                let mut children = Vec::with_capacity(items.len());
                children.extend_from_slice(&prior[..i]);
                children.push(child);
                changed = Some(children);
            }
        }
        if kind == C::Map && !items.len().is_multiple_of(2) {
            return Err(error("odd map descriptor"));
        }
        let canonical = match changed {
            None => original.unwrap(),
            Some(children) => Datum::new(D::Collection {
                kind,
                children: children.into(),
            }),
        };
        self.finish_snapshot(id, canonical)
    }
    fn finish_snapshot(&mut self, id: u32, canonical: Datum) -> Result<(Datum, Datum), EvalError> {
        if id != 0 {
            self.borrowed
                .get_mut(&id)
                .ok_or_else(|| error("invalid compiler provenance"))?
                .canonical = Some(canonical.clone());
        }
        Ok((canonical.clone(), canonical))
    }
    fn decode_descriptor(
        &mut self,
        descriptor: &Json,
        control: &ExecutionControl,
        depth: usize,
        remaining: &mut usize,
        snapshot: bool,
    ) -> Result<(Datum, Datum), EvalError> {
        // BBP sends this only after comparing the complete returned leaf
        // to the immutable input. It says nothing about the most recent
        // snapshot, which can change on a subsequent macro argument.
        if let Json::Leaf(id) = descriptor {
            let borrowed = self
                .borrowed
                .get_mut(id)
                .filter(|b| {
                    b.original.metadata().is_none()
                        && match b.original.kind() {
                            D::String(_) => true,
                            D::Symbol(n) | D::Keyword(n) => n.namespace().is_none(),
                            _ => false,
                        }
                })
                .ok_or_else(|| error("invalid compiler provenance"))?;
            let original = borrowed.original.clone();
            if snapshot {
                borrowed.canonical = Some(original.clone());
            } else if borrowed
                .canonical
                .as_ref()
                .is_some_and(|c| crate::form_bridge::exact(c, &original))
            {
                borrowed.form.restore(&mut self.forms);
            } else {
                // Prevent span lookup by the input identity when a macro
                // changed a leaf before snapshot and later changed it back.
                let fresh = Datum::new(original.kind().clone());
                return Ok((fresh.clone(), fresh));
            }
            return Ok((original.clone(), original));
        }
        let Ok(tag) = descriptor.at(0).text() else {
            return Err(error("invalid descriptor tag"));
        };
        // ABI tags are short ASCII tokens. Keep arbitrary UTF-16 in the
        // payload and avoid a String allocation for each node.
        let mut text = [0u8; 16];
        if tag.len() > text.len() || tag.iter().any(|&ch| ch > 127) {
            return Err(error("unknown compiler output descriptor"));
        }
        for (byte, &unit) in text.iter_mut().zip(tag) {
            *byte = unit as u8;
        }
        let tag = std::str::from_utf8(&text[..tag.len()]).unwrap();
        let (metadata, canonical_metadata) = match descriptor.at(2) {
            Json::Null => (None, None),
            metadata => {
                let (value, canonical) =
                    self.decode_node(metadata, control, depth - 1, remaining, snapshot)?;
                (Some(value), Some(canonical))
            }
        };
        // A snapshot needs only the canonical graph. At export allocate a
        // second node only on paths to a restored borrowed child.
        let mut restored = None;
        let canonical_kind = match tag {
            "list" | "vector" | "map" | "set" => {
                let children = descriptor.at(3).items()?;
                let mut values: Option<Vec<Datum>> = None;
                let mut canonical = Vec::with_capacity(children.len());
                for child in children {
                    let (value, canon) =
                        self.decode_node(child, control, depth - 1, remaining, snapshot)?;
                    if values.is_none() && value.identity() != canon.identity() {
                        let mut prior = Vec::with_capacity(children.len());
                        prior.extend_from_slice(&canonical);
                        values = Some(prior);
                    }
                    if let Some(values) = &mut values {
                        values.push(value);
                    }
                    canonical.push(canon);
                }
                let kind = match tag {
                    "list" => C::List,
                    "vector" => C::Vector,
                    "map" => C::Map,
                    _ => C::Set,
                };
                if kind == C::Map && children.len() % 2 != 0 {
                    return Err(error("odd map descriptor"));
                }
                restored = values.map(|values| D::Collection {
                    kind,
                    children: values.into(),
                });
                D::Collection {
                    kind,
                    children: canonical.into(),
                }
            }
            "regex" | "instant" | "uuid" | "js-array" | "js-object" | "queue" => {
                let (payload, canonical) =
                    self.decode_node(descriptor.at(3), control, depth - 1, remaining, snapshot)?;
                let kind = match tag {
                    "regex" => L::Regex,
                    "instant" => L::Instant,
                    "uuid" => L::Uuid,
                    "js-array" => L::JsArray,
                    "js-object" => L::JsObject,
                    _ => L::Queue,
                };
                if kind == L::Uuid {
                    let D::String(text) = canonical.kind() else {
                        return Err(error("invalid UUID payload"));
                    };
                    if String::from_utf16(text)
                        .ok()
                        .and_then(|s| crate::reader_literals::uuid(&s))
                        .is_none()
                    {
                        return Err(error("unsupported invalid UUID at $.payload"));
                    }
                }
                if canonical.identity() != payload.identity() {
                    restored = Some(D::CompilerLiteral { kind, payload });
                }
                D::CompilerLiteral {
                    kind,
                    payload: canonical,
                }
            }
            _ => Json::scalar_kind(tag, descriptor.at(3), descriptor.at(4))?,
        };
        let mut canonical = Datum::new(canonical_kind);
        if let Some(canon) = canonical_metadata {
            if restored.is_none()
                && metadata
                    .as_ref()
                    .is_some_and(|m| m.identity() != canon.identity())
            {
                restored = Some(canonical.kind().clone());
            }
            canonical = canonical.with_metadata(canon);
        }
        let value = if let Some(kind) = restored {
            let value = Datum::new(kind);
            match metadata {
                Some(m) => value.with_metadata(m),
                None => value,
            }
        } else {
            canonical.clone()
        };
        self.finish_descriptor(descriptor, value, canonical, snapshot)
    }
    fn finish_descriptor(
        &mut self,
        descriptor: &Json,
        mut value: Datum,
        canonical: Datum,
        snapshot: bool,
    ) -> Result<(Datum, Datum), EvalError> {
        match descriptor.at(1) {
            Json::Null => {}
            Json::Number(id) => {
                let borrowed = (*id >= 1.0 && id.fract() == 0.0 && *id <= f64::from(u32::MAX))
                    .then(|| self.borrowed.get_mut(&(*id as u32)))
                    .flatten()
                    .ok_or_else(|| error("invalid compiler provenance"))?;
                if snapshot {
                    borrowed.canonical = Some(canonical.clone());
                } else if borrowed
                    .canonical
                    .as_ref()
                    .is_some_and(|c| crate::form_bridge::exact(c, &canonical))
                {
                    value = borrowed.original.clone();
                    borrowed.form.restore(&mut self.forms);
                }
            }
            _ => return Err(error("invalid compiler provenance")),
        }
        Ok((value, canonical))
    }
}

/// Write a descriptor field `,number`; JSON has no NaN, infinities or -0.
fn write_number(out: &mut String, value: f64) {
    if value.is_nan() {
        out.push_str(",{\"$n\":\"NaN\"}");
    } else if value.is_infinite() {
        out.push_str(if value > 0.0 {
            ",{\"$n\":\"Infinity\"}"
        } else {
            ",{\"$n\":\"-Infinity\"}"
        });
    } else if value == 0.0 && value.is_sign_negative() {
        out.push_str(",{\"$n\":\"-0\"}");
    } else {
        // Rust prints the shortest text that reads back as the same double.
        let _ = write!(out, ",{value}");
    }
}

// For decimal fields with a fixed maximum width, including delimiters.
fn frame_bytes<'a>(buf: &'a mut [u8], args: std::fmt::Arguments<'_>) -> &'a [u8] {
    let mut rest = &mut buf[..];
    std::io::Write::write_fmt(&mut rest, args).unwrap();
    let unused = rest.len();
    &buf[..buf.len() - unused]
}

/// Write UTF-16 code units as a JSON string: printable ASCII as is, every
/// other unit escaped, so unpaired surrogates survive.
fn write_text(out: &mut String, units: impl IntoIterator<Item = u16>) {
    out.push('"');
    for unit in units {
        match unit {
            0x22 => out.push_str("\\\""),
            0x5c => out.push_str("\\\\"),
            0x20..=0x7e => out.push(unit as u8 as char),
            _ => {
                let _ = write!(out, "\\u{unit:04x}");
            }
        }
    }
    out.push('"');
}

/// A parsed JSON answer. Strings are UTF-16 code units, as the engine holds
/// them. `{"$n": text}` is the number it names. Only the private BBP host
/// can send `{"$r": id}` for a verified unchanged input leaf.
enum Json {
    Null,
    Leaf(u32),
    SnapshotScalar(u32, Datum),
    Branch(C, u32, Vec<Json>),
    Boolean(bool),
    Number(f64),
    String(Vec<u16>),
    Short(u8, [u16; SHORT_UNITS]),
    Array(Vec<Json>),
}

// Fit the length, tag and UTF-16 units in the same four words as
// the Vec variants. A typical BBP descriptor needs no tag allocation.
const SHORT_UNITS: usize = 2 * size_of::<usize>() - 1;
const NULL: Json = Json::Null;

impl Json {
    fn scalar_kind(tag: &str, a: &Json, b: &Json) -> Result<D, EvalError> {
        Ok(match tag {
            "nil" => D::Nil,
            "bool" => {
                let Json::Boolean(value) = a else {
                    return Err(error("invalid bool descriptor"));
                };
                D::Boolean(*value)
            }
            "number" => {
                let Json::Number(value) = a else {
                    return Err(error("Expected compiler Number"));
                };
                D::Double(*value)
            }
            "string" | "character" => {
                let value = a.text()?;
                D::String(value.into())
            }
            "symbol" | "keyword" => {
                let namespace = match a {
                    Json::Null => None,
                    namespace => Some(namespace.text()?),
                };
                let name = crate::compiler_data::Name::from_utf16(namespace, b.text()?);
                if tag == "symbol" {
                    D::Symbol(name)
                } else {
                    D::Keyword(name)
                }
            }
            _ => return Err(error("unknown compiler output descriptor")),
        })
    }
    fn parse(text: &str) -> Result<Self, EvalError> {
        Self::parse_reply(text, false)
    }
    fn parse_reply(text: &str, references: bool) -> Result<Self, EvalError> {
        Self::parse_wire(text, references, WireSlot::Ordinary)
    }
    fn parse_wire(text: &str, references: bool, slot: WireSlot) -> Result<Self, EvalError> {
        let mut parser = Parser {
            snapshots: !matches!(slot, WireSlot::Ordinary),
            bytes: text.as_bytes(),
            at: 0,
            references,
            previous: 0,
        };
        let value = parser.value(slot)?;
        parser.space();
        if parser.at != parser.bytes.len() {
            return Err(error("invalid host answer: trailing text"));
        }
        Ok(value)
    }
    /// Element `index` of an array; null past its end, as JavaScript reads
    /// a descriptor's absent fields.
    fn at(&self, index: usize) -> &Json {
        match self {
            Json::Array(items) => items.get(index).unwrap_or(&NULL),
            _ => &NULL,
        }
    }
    fn items(&self) -> Result<&[Json], EvalError> {
        match self {
            Json::Array(items) => Ok(items),
            _ => Err(error("Expected compiler descriptor array")),
        }
    }
    fn text(&self) -> Result<&[u16], EvalError> {
        match self {
            Json::String(units) => Ok(units),
            Json::Short(len, units) => Ok(&units[..usize::from(*len)]),
            _ => Err(error("Expected compiler string")),
        }
    }
    fn id(&self) -> Result<u64, EvalError> {
        match self {
            Json::Number(n) if *n >= 0.0 && n.fract() == 0.0 => Ok(*n as u64),
            _ => Err(error("Expected a value ID")),
        }
    }
}

// Only a known descriptor position may elide the five-field array.
// In particular the second field of a multi-snapshot reply must still
// support items(), even when a malformed peer sends a scalar there.
#[derive(Clone, Copy)]
enum WireSlot {
    Ordinary,
    SingleReply,
    MultiReply,
    Snapshots,
    Snapshot,
}

struct Parser<'a> {
    bytes: &'a [u8],
    at: usize,
    references: bool,
    snapshots: bool,
    previous: u32,
}

impl Parser<'_> {
    fn space(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
    }
    fn fail<T>(&self) -> Result<T, EvalError> {
        Err(EvalError(format!(
            "invalid host answer at byte {}",
            self.at
        )))
    }
    fn expect(&mut self, byte: u8) -> Result<(), EvalError> {
        self.space();
        if self.bytes.get(self.at) != Some(&byte) {
            return self.fail();
        }
        self.at += 1;
        Ok(())
    }
    // Only the private snapshot encoder emits these prefixes. Consecutive
    // provenance IDs are implicit. Null never changes the previous ID.
    fn snapshot_prefix(&mut self) -> Result<(u32, u8), EvalError> {
        let id = match self.bytes[self.at] {
            b'!' => {
                self.at += 1;
                0
            }
            prefix => {
                let delta = if prefix == b'~' {
                    self.at += 1;
                    let start = self.at;
                    self.at += usize::from(self.bytes.get(start) == Some(&b'-'));
                    while matches!(self.bytes.get(self.at), Some(b'0'..=b'9')) {
                        self.at += 1;
                    }
                    let Some(delta) = std::str::from_utf8(&self.bytes[start..self.at])
                        .ok()
                        .and_then(|s| s.parse::<i64>().ok())
                    else {
                        return self.fail();
                    };
                    delta
                } else {
                    1
                };
                let Some(id) = i64::from(self.previous)
                    .checked_add(delta)
                    .and_then(|id| u32::try_from(id).ok())
                    .filter(|&id| id != 0)
                else {
                    return self.fail();
                };
                self.previous = id;
                id
            }
        };
        let Some(&code) = self.bytes.get(self.at) else {
            return self.fail();
        };
        self.at += 1;
        Ok((id, code))
    }
    fn snapshot_scalar(&mut self, id: u32, code: u8, slot: WireSlot) -> Result<Json, EvalError> {
        let tag = match code {
            b'R' if id != 0 => return Ok(Json::Leaf(id)),
            b'K' => "keyword",
            b'Y' => "symbol",
            b'U' => "string",
            b'D' => "number",
            b'T' | b'F' => "bool",
            b'N' => "nil",
            _ => return self.fail(),
        };
        let a = match code {
            b'T' | b'F' => Json::Boolean(code == b'T'),
            b'N' => Json::Null,
            _ => self.scalar()?,
        };
        let b = if matches!(code, b'K' | b'Y') {
            self.scalar()?
        } else {
            Json::Null
        };
        // Prepare the immutable scalar once. Only decode_node can update
        // provenance, after syntax, polling and limit checks. Malformed
        // payloads keep the ordinary path and its error order.
        // Keep heap-backed text on the deferred path so its Arc copy
        // follows the conversion poll and the drop of the wire reply.
        if matches!(slot, WireSlot::Snapshot)
            && !matches!(a, Json::String(_))
            && !matches!(b, Json::String(_))
            && let Ok(kind) = Json::scalar_kind(tag, &a, &b)
        {
            return Ok(Json::SnapshotScalar(id, Datum::new(kind)));
        }
        let mut units = [0; SHORT_UNITS];
        for (unit, byte) in units.iter_mut().zip(tag.bytes()) {
            *unit = u16::from(byte);
        }
        let token = if id == 0 {
            Json::Null
        } else {
            Json::Number(f64::from(id))
        };
        Ok(Json::Array(vec![
            Json::Short(tag.len() as u8, units),
            token,
            Json::Null,
            a,
            b,
        ]))
    }
    fn value(&mut self, slot: WireSlot) -> Result<Json, EvalError> {
        self.space();
        let branch = match self.bytes.get(self.at) {
            Some(b'[') => None,
            Some(b'!' | b'~' | b'A'..=b'Z') if self.snapshots => {
                let (id, code) = self.snapshot_prefix()?;
                let kind = match code {
                    b'L' => C::List,
                    b'V' => C::Vector,
                    b'M' => C::Map,
                    b'S' => C::Set,
                    _ => return self.snapshot_scalar(id, code, slot),
                };
                if self.bytes.get(self.at) != Some(&b'[') {
                    return self.fail();
                }
                Some((kind, id))
            }
            _ => return self.scalar(),
        };
        self.at += 1;
        // Most arrays beginning with a string are five-field ABI
        // descriptors. Avoid a second allocation for the last field.
        let mut items = if self.references && self.bytes.get(self.at) == Some(&b'"') {
            Vec::with_capacity(5)
        } else {
            Vec::new()
        };
        self.space();
        if self.bytes.get(self.at) != Some(&b']') {
            loop {
                let child = match slot {
                    _ if branch.is_some() => WireSlot::Snapshot,
                    WireSlot::Snapshots => WireSlot::Snapshot,
                    WireSlot::SingleReply if items.len() == 1 => WireSlot::Snapshot,
                    WireSlot::MultiReply if items.len() == 1 => WireSlot::Snapshots,
                    _ => WireSlot::Ordinary,
                };
                items.push(self.value(child)?);
                self.space();
                match self.bytes.get(self.at) {
                    Some(b',') => self.at += 1,
                    Some(b']') => break,
                    _ => return self.fail(),
                }
            }
        }
        self.at += 1;
        Ok(match branch {
            Some((kind, id)) => Json::Branch(kind, id, items),
            None => Json::Array(items),
        })
    }
    fn scalar(&mut self) -> Result<Json, EvalError> {
        match self.bytes.get(self.at) {
            Some(b'n') => self.word("null", Json::Null),
            Some(b't') => self.word("true", Json::Boolean(true)),
            Some(b'f') => self.word("false", Json::Boolean(false)),
            Some(b'"') => {
                if self.references
                    && let Some(text) = self.short_text()
                {
                    return Ok(text);
                }
                Ok(Json::String(self.string()?))
            }
            Some(b'{') => {
                // Only the private BBP transport can originate a leaf
                // reference. JS objects never cross this wire directly.
                if self.references && self.bytes[self.at..].starts_with(b"{\"$r\":") {
                    self.at += 6;
                    let start = self.at;
                    while matches!(self.bytes.get(self.at), Some(b'0'..=b'9')) {
                        self.at += 1;
                    }
                    let Some(id) = std::str::from_utf8(&self.bytes[start..self.at])
                        .ok()
                        .and_then(|s| s.parse::<u32>().ok())
                    else {
                        return self.fail();
                    };
                    self.expect(b'}')?;
                    return Ok(Json::Leaf(id));
                }
                self.at += 1;
                self.space();
                if self.string()? != "$n".encode_utf16().collect::<Vec<_>>() {
                    return self.fail();
                }
                self.expect(b':')?;
                self.space();
                let name = String::from_utf16_lossy(&self.string()?);
                self.expect(b'}')?;
                match name.as_str() {
                    "NaN" => Ok(Json::Number(f64::NAN)),
                    "Infinity" => Ok(Json::Number(f64::INFINITY)),
                    "-Infinity" => Ok(Json::Number(f64::NEG_INFINITY)),
                    "-0" => Ok(Json::Number(-0.0)),
                    _ => self.fail(),
                }
            }
            Some(b'-' | b'0'..=b'9') => {
                let start = self.at;
                while matches!(
                    self.bytes.get(self.at),
                    Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.at += 1;
                }
                let text = std::str::from_utf8(&self.bytes[start..self.at]).unwrap_or("");
                match text.parse::<f64>() {
                    Ok(value) => Ok(Json::Number(value)),
                    Err(_) => self.fail(),
                }
            }
            _ => self.fail(),
        }
    }
    fn word(&mut self, word: &str, value: Json) -> Result<Json, EvalError> {
        if !self.bytes[self.at..].starts_with(word.as_bytes()) {
            return self.fail();
        }
        self.at += word.len();
        Ok(value)
    }
    // Only commit the cursor at a closing quote. The general decoder
    // handles escapes, non-ASCII and diagnostics from the original offset.
    fn short_text(&mut self) -> Option<Json> {
        let mut units = [0; SHORT_UNITS];
        for (len, &byte) in self.bytes[self.at + 1..].iter().enumerate() {
            match byte {
                b'"' => {
                    self.at += len + 2;
                    return Some(Json::Short(len as u8, units));
                }
                b'\\' => return None,
                0x20..=0x7e => *units.get_mut(len)? = u16::from(byte),
                _ => return None,
            }
        }
        None
    }
    fn string(&mut self) -> Result<Vec<u16>, EvalError> {
        if self.bytes.get(self.at) != Some(&b'"') {
            return self.fail();
        }
        self.at += 1;
        let mut units = Vec::new();
        loop {
            let start = self.at;
            while !matches!(self.bytes.get(self.at), Some(b'"' | b'\\') | None) {
                self.at += 1;
            }
            // The answer is a Rust string, so each run is whole UTF-8.
            let run = std::str::from_utf8(&self.bytes[start..self.at]).unwrap_or("");
            units.extend(run.encode_utf16());
            match self.bytes.get(self.at) {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(units);
                }
                Some(b'\\') => {
                    let escape = self.bytes.get(self.at + 1).copied();
                    self.at += 2;
                    units.push(match escape {
                        Some(b'"') => 0x22,
                        Some(b'\\') => 0x5c,
                        Some(b'/') => 0x2f,
                        Some(b'b') => 0x08,
                        Some(b'f') => 0x0c,
                        Some(b'n') => 0x0a,
                        Some(b'r') => 0x0d,
                        Some(b't') => 0x09,
                        Some(b'u') => {
                            let hex = self
                                .bytes
                                .get(self.at..self.at + 4)
                                .and_then(|hex| std::str::from_utf8(hex).ok())
                                .and_then(|hex| u16::from_str_radix(hex, 16).ok());
                            let Some(unit) = hex else {
                                return self.fail();
                            };
                            self.at += 4;
                            unit
                        }
                        _ => return self.fail(),
                    });
                }
                _ => return self.fail(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(light_bbp)]
    #[test]
    fn macro_export_preserves_job_boundaries_and_handles_reentry() {
        use crate::compiler_data::{Name, Source};

        let evaluator = Rc::new(HostEvaluator::new(EvaluatorOptions::default()).unwrap());
        let call = crate::MacroHost::new()
            .read_compiler_form(&Source::new("nested.cljs", "(nested)"))
            .unwrap()
            .unwrap();
        let origin = ExpansionOrigin {
            macro_name: Name::new(None, "nested"),
            call: call.span(),
            definition: None,
            helpers: vec![],
        };
        let limits = ConversionLimits::default();
        let nested_call = call.clone();
        let nested_origin = origin.clone();
        evaluator
            .clone()
            .install_compiler_service(
                "nestedInvocation",
                Rc::new(move |active, request| {
                    let run = || -> Result<String, EvalError> {
                        let identity = active.evaluate_unit("rt => x => x")?;
                        let arg = active.import_data(&Datum::new(D::Integer(41)), limits)?;
                        let result = active.invoke_macro(
                            identity,
                            &[arg],
                            &nested_call,
                            nested_origin.clone(),
                            limits,
                        )?;
                        assert!(matches!(result.data().kind(), D::Integer(41)));
                        active.release(identity)?;
                        Ok(request.to_string())
                    };
                    run().map_err(|e| e.0)
                }),
            )
            .unwrap();
        let f = evaluator
            .evaluate_unit(
                r#"rt => () => {
            const v = rt.vector(+nestedInvocation(41));
            queueMicrotask(() => { v.tail$LKEY[0]++; });
            return v;
        }"#,
            )
            .unwrap();
        let handles = evaluator.0.handles.borrow().len();
        let result = evaluator
            .invoke_macro(f, &[], &call, origin.clone(), limits)
            .unwrap();
        let data = result.data();
        let D::Collection {
            kind: C::Vector,
            children,
        } = data.kind()
        else {
            panic!("expected a vector");
        };
        assert_eq!(children.len(), 1);
        // The callback's borrowed 41 retains its integer provenance. The
        // microtask creates a new JavaScript Number before the export job.
        assert!(matches!(children[0].kind(), D::Double(42.0)), "{data:?}");
        assert_eq!(evaluator.0.handles.borrow().len(), handles);

        // A failed export invalidates this noninteractive session.
        let tiny = ConversionLimits { nodes: 1, ..limits };
        let error = evaluator
            .invoke_macro(f, &[], &call, origin, tiny)
            .err()
            .unwrap();
        assert!(error.0.contains("node limit"), "{}", error.0);
        assert!(evaluator.control().poll().is_err());
    }

    #[cfg(light_bbp)]
    #[test]
    fn namespace_hint_expires_at_the_first_host_callback() {
        let evaluator = HostEvaluator::new(EvaluatorOptions::default()).unwrap();
        let pending = Rc::new(std::cell::Cell::new(false));
        let queue = pending.clone();
        let probe = pending.clone();
        evaluator
            .install_root_service(
                Rc::new(move |request| {
                    if request == "publish" {
                        queue.set(true);
                        "changed".into()
                    } else if queue.get() {
                        "pending".into()
                    } else {
                        "unexpected callback".into()
                    }
                }),
                Rc::new(move || !probe.get()),
            )
            .unwrap();
        let f = evaluator
            .evaluate_unit(
                r#"rt => () => {
            const root = globalThis.__lightRootService;
            return [root("c\0a"), root("r\0b"), root("publish"), root("c\0c")].join("|");
        }"#,
            )
            .unwrap();
        for expected in ["||changed|pending", "pending|pending|changed|pending"] {
            let result = evaluator.call(f, &[]).unwrap();
            assert_eq!(evaluator.string(result).unwrap(), expected);
            evaluator.release(result).unwrap();
        }
        evaluator.release(f).unwrap();
    }

    /// A host that records the units and frontier transitions it receives.
    #[derive(Default)]
    struct Recording(RefCell<Vec<String>>, RefCell<Vec<String>>);
    impl ScriptHost for Recording {
        fn engine(&self) -> String {
            "recording".into()
        }
        fn open(&self, _: u64, _: &str) -> Result<(), String> {
            Ok(())
        }
        fn call(&self, _: u64, name: &str, arguments: &str) -> Result<String, String> {
            if name == "compilerFrontier" {
                self.1.borrow_mut().push(arguments.to_owned());
            } else if name == "evaluate" {
                self.0.borrow_mut().push(arguments.to_owned());
                return Ok("1".into());
            }
            Ok("null".into())
        }
        fn install(&self, _: u64, _: &str, _: usize, _: bool) -> Result<(), String> {
            Ok(())
        }
        fn close(&self, _: u64) {}
    }

    #[test]
    fn hosted_frontier_preserves_full_width_and_repeated_arguments() {
        let host = Rc::new(Recording::default());
        let evaluator =
            HostEvaluator::with_host(host.clone(), &EvaluatorOptions::default()).unwrap();
        for next in [Some(usize::MAX), Some(0), Some(0), None, None, None] {
            evaluator.compiler_frontier(next).unwrap();
        }
        assert_eq!(host.1.borrow().len(), 6);
        assert_eq!(
            host.1.borrow().join(","),
            format!("[{}],[0],[0],[null],[null],[null]", usize::MAX)
        );
    }

    #[test]
    fn hosted_reader_registration_names_only_what_changed() {
        let host = Rc::new(Recording::default());
        let evaluator =
            HostEvaluator::with_host(host.clone(), &EvaluatorOptions::default()).unwrap();
        let source = "(def x 1)";
        let program = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let mut tables = crate::reader_registration::ReaderTables::of(&program);
        let registrations = |host: &Recording| {
            host.0
                .borrow()
                .iter()
                .filter(|unit| unit.contains("registerReaderNamespace"))
                .cloned()
                .collect::<Vec<_>>()
        };
        crate::reader_registration::register(&evaluator, &tables).unwrap();
        crate::reader_registration::register(&evaluator, &tables).unwrap();
        assert_eq!(registrations(&host).len(), 1);
        let mut later = tables.globals[0].clone();
        later.name = "later".into();
        tables.globals.push(later);
        crate::reader_registration::register(&evaluator, &tables).unwrap();
        let units = registrations(&host);
        assert_eq!(units.len(), 2);
        assert!(units[0].contains("\\\"x\\\""), "{}", units[0]);
        assert!(
            units[1].contains("later") && !units[1].contains("\\\"x\\\""),
            "{}",
            units[1]
        );
    }

    #[test]
    fn json_answers_keep_code_units_and_special_numbers() {
        let mut out = String::from("[");
        write_text(&mut out, [0x41, 0xd800, 0x22, 0x5c, 0x0a, 0xe9]);
        write_number(&mut out, f64::NAN);
        write_number(&mut out, -0.0);
        write_number(&mut out, f64::NEG_INFINITY);
        write_number(&mut out, 0.1);
        write_number(&mut out, 1e300);
        out.push(']');
        let Json::Array(items) = Json::parse(&out).unwrap() else {
            panic!("array expected")
        };
        assert_eq!(
            items[0].text().unwrap(),
            [0x41, 0xd800, 0x22, 0x5c, 0x0a, 0xe9]
        );
        let numbers: Vec<f64> = items[1..]
            .iter()
            .map(|item| match item {
                Json::Number(n) => *n,
                _ => panic!("number expected"),
            })
            .collect();
        assert!(numbers[0].is_nan());
        assert!(numbers[1] == 0.0 && numbers[1].is_sign_negative());
        assert_eq!(numbers[2..], [f64::NEG_INFINITY, 0.1, 1e300]);
        // JSON.stringify writes non-ASCII text raw and escapes lone surrogates.
        let Json::String(units) = Json::parse("\"é😀\\udc00\"").unwrap() else {
            panic!("string expected")
        };
        assert_eq!(units, [0xe9, 0xd83d, 0xde00, 0xdc00]);
        assert!(Json::parse("[1,]").is_err());
        assert!(Json::parse("{\"x\":1}").is_err());
    }

    #[test]
    fn managed_reply_strings_preserve_units_and_errors() {
        let short = "a".repeat(SHORT_UNITS);
        let text = format!(r#"["","list","{short}","{short}!","\\\"","\ud800","é😀"]"#);
        let parsed = Json::parse_reply(&text, true).unwrap();
        let plain = Json::parse(&text).unwrap();
        assert!(matches!(parsed.at(2), Json::Short(..)));
        assert!(matches!(parsed.at(3), Json::String(_)));
        for i in 0..7 {
            assert_eq!(parsed.at(i).text().unwrap(), plain.at(i).text().unwrap());
        }
        for bad in [r#"["list",]"#, r#""a\u123""#, r#""abc"#, r#""foo"X"#] {
            let message = |managed| Json::parse_reply(bad, managed).err().unwrap().0;
            assert_eq!(message(true), message(false));
        }
    }

    #[test]
    fn encoded_occurrences_keep_last_span_and_distinct_tokens() {
        use crate::compiler_data::{BridgeProvenance, FormId, FormKind, FormNode, Origin, Source};
        let source = Source::new("input.cljs", "abc");
        let text = Datum::new(D::String(vec![0xd800].into()));
        let literal = Datum::new(D::CompilerLiteral {
            kind: L::Regex,
            payload: text.clone(),
        })
        .with_metadata(text.clone());
        let leaf = FormNode {
            kind: FormKind::Scalar,
            metadata: None,
            compiler_payload: None,
            origin: Origin::Source,
        };
        let form = Form::from_parts(
            vec![
                leaf.clone(),
                leaf.clone(),
                FormNode {
                    metadata: Some(FormId(0)),
                    compiler_payload: Some(FormId(1)),
                    ..leaf
                },
            ],
            vec![text.clone(), text.clone(), literal],
            (0..3).map(|i| source.span(i..i + 1).unwrap()).collect(),
            FormId(2),
        );
        let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
        let mut bridge = Bridge {
            managed_tokens: true,
            ..Default::default()
        };
        let mut out = String::new();
        bridge.retain(form.view());
        bridge
            .encode(
                &mut out,
                form.view().data(),
                &control,
                ConversionLimits { nodes: 3, depth: 2 },
            )
            .unwrap();
        assert_eq!(
            out,
            r#"["regex",{"$p":1},["string",{"$p":2},null,"\ud800"],["string",{"$p":3},null,"\ud800"]]"#
        );
        assert!(bridge.forms.is_empty());
        for id in [2, 3] {
            let token = &bridge.borrowed[&id];
            assert_eq!(token.original.identity(), text.identity());
            let (span, _) = token.form.provenance().unwrap();
            assert_eq!(span.bytes(), 1..2);
        }
    }

    #[test]
    fn export_replays_tree_and_detached_occurrences_in_reply_order() {
        use crate::compiler_data::{DataBuilder, Name, Origin, Source};
        let text = DataBuilder.string([0xd800]);
        let source = Source::new("a.cljs", "ab");
        let parent = Form::from_data(
            DataBuilder.vector(std::slice::from_ref(&text)).unwrap(),
            source.span(0..1).unwrap(),
            Origin::Quote,
        );
        let leaf = Form::from_data(text.clone(), source.span(1..2).unwrap(), Origin::Deref);
        let mut bridge = Bridge {
            managed_tokens: true,
            ..Default::default()
        };
        let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
        let limits = ConversionLimits::default();
        for input in [&parent, &leaf] {
            bridge.retain(input.view());
            bridge
                .encode(&mut String::new(), input.view().data(), &control, limits)
                .unwrap();
        }
        let snapshot = |bridge: &mut Bridge, wire| {
            let json = Json::parse_wire(wire, true, WireSlot::Snapshot).unwrap();
            bridge.decode(&json, &control, limits, true)
        };
        let export = |bridge: &mut Bridge, wire: &str| {
            bridge
                .decode(
                    &Json::parse_reply(wire, true).unwrap(),
                    &control,
                    limits,
                    false,
                )
                .unwrap()
        };
        snapshot(&mut bridge, "V[R]").unwrap();
        snapshot(&mut bridge, "~3R").unwrap();
        assert!(bridge.forms.is_empty());
        // The parent has no child token in the reply. Restoring the parent
        // must nevertheless overwrite any earlier attribution of its child.
        let tree = r#"["vector",1,null,[["string",null,null,"\ud800"]]]"#;
        let reference = r#"{"$r":3}"#;
        let full = r#"["string",3,null,"\ud800"]"#;
        for (first, second, span, origin) in [
            (reference, tree, 0..1, Origin::Quote),
            (tree, reference, 1..2, Origin::Deref),
            (tree, full, 1..2, Origin::Deref),
        ] {
            let wire = format!(r#"["list",null,null,[{first},{second}]]"#);
            let data = export(&mut bridge, &wire);
            let result = Form::from_bridge_expansion(
                data,
                &parent,
                ExpansionOrigin {
                    macro_name: Name::new(None, "expand"),
                    call: parent.span(),
                    definition: None,
                    helpers: vec![],
                },
                &bridge.forms,
            );
            assert_eq!(result.children().len(), 2);
            for item in result.children() {
                let value = item.children().pop().unwrap_or(item);
                assert_eq!(value.data().identity(), text.identity());
                assert_eq!(value.span().bytes(), span);
                assert_eq!(value.node().origin, origin);
            }
        }
        // Even a failed snapshot publishes earlier child writes. Neither
        // export path may grant the old identity based on the token alone.
        let error = snapshot(&mut bridge, r#"V[~2U"changed",!Dnull]"#).unwrap_err();
        assert_eq!(error.0, "Expected compiler Number");
        for wire in [reference, full] {
            assert_ne!(export(&mut bridge, wire).identity(), text.identity());
            assert!(bridge.forms.is_empty());
        }
    }

    #[test]
    fn snapshot_edges_preserve_order_ownership_and_limits() {
        let parse = |text: &str| Json::parse_wire(text, true, WireSlot::Snapshot);
        let limits = ConversionLimits { nodes: 3, depth: 2 };
        let mut bridge = Bridge::default();
        let a = Datum::new(D::String(vec![0xd800].into()));
        let b = Datum::new(D::String(vec![0x62].into()));
        let input = Datum::new(D::Collection {
            kind: C::Vector,
            children: vec![a.clone(), b.clone()].into(),
        });
        for (id, original) in [(1, input.clone()), (2, a.clone()), (3, b.clone())] {
            bridge.borrowed.insert(
                id,
                Borrowed {
                    #[cfg(light_bbp)]
                    _live: crate::compile_stats::Live::new(
                        &crate::compile_stats::LIVE_BRIDGE_PAYLOADS,
                    ),
                    original,
                    canonical: None,
                    form: BridgeOccurrence::Detached(None),
                },
            );
        }
        let decode = |bridge: &mut Bridge, text: &str, limits, snapshot| {
            let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
            bridge.decode(&parse(text).unwrap(), &control, limits, snapshot)
        };
        let exact = decode(&mut bridge, "V[R,R]", limits, true).unwrap();
        assert_eq!(exact.identity(), input.identity());
        let reversed = decode(&mut bridge, "V[~2R,~-1R]", limits, true).unwrap();
        assert_ne!(reversed.identity(), input.identity());
        let D::Collection { children, .. } = reversed.kind() else {
            panic!()
        };
        assert_eq!(children[0].identity(), b.identity());
        assert_eq!(children[1].identity(), a.identity());

        // An old token later used for a changed value overwrites its snapshot.
        // A subsequent $r must then lose the original source identity.
        let changed = decode(&mut bridge, r#"V[R,~0U"other"]"#, limits, true).unwrap();
        assert_ne!(changed.identity(), input.identity());
        let exported = decode(&mut bridge, r#"{"$r":2}"#, limits, false).unwrap();
        assert_ne!(exported.identity(), a.identity());
        decode(&mut bridge, "~2R", limits, true).unwrap();
        let exported = decode(&mut bridge, r#"{"$r":2}"#, limits, false).unwrap();
        assert_eq!(exported.identity(), a.identity());

        // A later semantic failure retains earlier updates, but does not
        // publish the parent. A syntax failure never reaches the bridge.
        let prior = bridge.borrowed[&1].canonical.clone().unwrap();
        let bad = r#"V[U"new",!Dnull]"#;
        assert!(parse(&format!("{bad} trailing")).is_err());
        assert_eq!(
            decode(&mut bridge, bad, limits, true).unwrap_err().0,
            "Expected compiler Number"
        );
        assert_ne!(
            bridge.borrowed[&2].canonical.as_ref().unwrap().identity(),
            a.identity()
        );
        assert_eq!(
            bridge.borrowed[&1].canonical.as_ref().unwrap().identity(),
            prior.identity()
        );

        for small in [
            ConversionLimits { nodes: 2, ..limits },
            ConversionLimits { depth: 1, ..limits },
        ] {
            assert!(decode(&mut bridge, "V[R,R]", small, true).is_err());
        }
        for bad in ["!M[!N]", "V[2]", "~4R", "~4V[]", "V[R,~0R,~0R]"] {
            assert!(decode(&mut bridge, bad, limits, true).is_err());
        }
        for bad in [
            "!R",
            "~0V[]",
            "~-1R",
            "~4294967296V[]",
            "~9223372036854775807R",
            "~2V[R,]",
            "V[~4294967294R,R]",
        ] {
            assert!(parse(bad).is_err());
        }
        assert!(Json::parse("V[R,R]").is_err());
        assert!(Json::parse_reply("V[R,R]", true).is_err());
    }

    #[test]
    fn snapshot_scalar_positions() {
        let one = Json::parse_wire("[7,!T]", true, WireSlot::SingleReply).unwrap();
        assert!(matches!(one.at(1), Json::SnapshotScalar(0, _)));
        let many = Json::parse_wire("[[7,8,9],[~3N,!F,D1]]", true, WireSlot::MultiReply).unwrap();
        assert!(matches!(
            many.at(1).items().unwrap(),
            [
                Json::SnapshotScalar(3, _),
                Json::SnapshotScalar(0, _),
                Json::SnapshotScalar(4, _)
            ]
        ));
        let short = Json::parse_wire(r#"[7,!U"x"]"#, true, WireSlot::SingleReply).unwrap();
        assert!(matches!(short.at(1), Json::SnapshotScalar(0, _)));
        let long = "x".repeat(SHORT_UNITS + 1);
        for leaf in [
            format!(r#"!U"{long}""#),
            format!(r#"!K"{long}""k""#),
            format!(r#"!Ynull"{long}""#),
        ] {
            let reply = format!("[7,{leaf}]");
            let tree = Json::parse_wire(&reply, true, WireSlot::SingleReply).unwrap();
            assert_eq!(tree.at(1).items().unwrap().len(), 5);
        }
        // This invalid list still reaches the old descriptor diagnostics.
        let bad = Json::parse_wire("[7,!T]", true, WireSlot::MultiReply).unwrap();
        assert_eq!(bad.at(1).items().unwrap().len(), 5);
    }

    #[test]
    fn snapshot_payloads_match_explicit_descriptors() {
        let mut bridge = Bridge::default();
        let compact = r#"!L[!D{"$n":"-0"},!D{"$n":"NaN"},!D{"$n":"Infinity"},!D{"$n":"-Infinity"},!T,!F,!N,!U"\ud800",!Knull"\udc00",!Y"ns""\u00e9",["vector",null,!M[],[!S[]],null]]"#;
        let full = r#"["list",null,null,[["number",null,null,{"$n":"-0"}],["number",null,null,{"$n":"NaN"}],["number",null,null,{"$n":"Infinity"}],["number",null,null,{"$n":"-Infinity"}],["bool",null,null,true],["bool",null,null,false],["nil",null,null],["string",null,null,"\ud800"],["keyword",null,null,null,"\udc00"],["symbol",null,null,"ns","\u00e9"],["vector",null,["map",null,null,[]],[["set",null,null,[]]]]]]"#;
        let mut decode = |text| {
            let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
            bridge
                .decode(
                    &Json::parse_wire(text, true, WireSlot::Snapshot).unwrap(),
                    &control,
                    ConversionLimits::default(),
                    true,
                )
                .unwrap()
        };
        assert!(crate::form_bridge::exact(&decode(compact), &decode(full)));
    }

    struct FailingOnce {
        fail_next: std::cell::Cell<bool>,
        calls: RefCell<Vec<String>>,
    }
    impl ScriptHost for FailingOnce {
        fn engine(&self) -> String {
            "failing-once".into()
        }
        fn open(&self, _: u64, _: &str) -> Result<(), String> {
            Ok(())
        }
        fn call(&self, _: u64, name: &str, arguments: &str) -> Result<String, String> {
            self.calls.borrow_mut().push(format!("{name}:{arguments}"));
            if name == "evaluate" && self.fail_next.replace(false) {
                return Err("Error: boom".into());
            }
            if name == "evaluate" {
                return Ok("1".into());
            }
            Ok("null".into())
        }
        fn install(&self, _: u64, _: &str, _: usize, _: bool) -> Result<(), String> {
            Ok(())
        }
        fn close(&self, _: u64) {}
    }

    #[test]
    fn interactive_host_evaluator_distinguishes_recoverable_and_terminal_errors() {
        // Ordinary JS exception in evaluate/call leaves an interactive session usable.
        let host = Rc::new(FailingOnce {
            fail_next: std::cell::Cell::new(true),
            calls: RefCell::default(),
        });
        let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
        let evaluator = HostEvaluator::interactive_with_host(host.clone(), control).unwrap();
        let err = evaluator.evaluate_unit("() => { throw new Error('boom'); }");
        assert!(err.is_err());
        assert!(evaluator.control().poll().is_ok());
        let ok = evaluator.evaluate_unit("() => 42");
        assert!(ok.is_ok());

        // Non-interactive sessions invalidate on any exception.
        let clean_host = Rc::new(FailingOnce {
            fail_next: std::cell::Cell::new(true),
            calls: RefCell::default(),
        });
        let clean = HostEvaluator::with_host(clean_host, &EvaluatorOptions::default()).unwrap();
        assert!(
            clean
                .evaluate_unit("() => { throw new Error('boom'); }")
                .is_err()
        );
        assert!(clean.control().poll().is_err());

        // Malformed host protocol JSON is terminal even in interactive mode.
        struct BadJsonHost;
        impl ScriptHost for BadJsonHost {
            fn engine(&self) -> String {
                "bad-json".into()
            }
            fn open(&self, _: u64, _: &str) -> Result<(), String> {
                Ok(())
            }
            fn call(&self, _: u64, _: &str, _: &str) -> Result<String, String> {
                Ok("{not-json".into())
            }
            fn install(&self, _: u64, _: &str, _: usize, _: bool) -> Result<(), String> {
                Ok(())
            }
            fn close(&self, _: u64) {}
        }
        let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
        let bad_json = HostEvaluator::interactive_with_host(Rc::new(BadJsonHost), control).unwrap();
        assert!(bad_json.evaluate_unit("() => 1").is_err());
        assert!(bad_json.control().poll().is_err());

        // Bridge conversion-limit errors (e.g. exportForm failure) are terminal even in interactive mode.
        struct BridgeLimitHost;
        impl ScriptHost for BridgeLimitHost {
            fn engine(&self) -> String {
                "bridge-limit".into()
            }
            fn open(&self, _: u64, _: &str) -> Result<(), String> {
                Ok(())
            }
            fn call(&self, _: u64, name: &str, _: &str) -> Result<String, String> {
                if name == "evaluate" {
                    return Ok("1".into());
                }
                if name == "exportForm" {
                    return Err("Error: Unsupported macro result depth limit at root".into());
                }
                Ok("null".into())
            }
            fn install(&self, _: u64, _: &str, _: usize, _: bool) -> Result<(), String> {
                Ok(())
            }
            fn close(&self, _: u64) {}
        }
        let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
        let bridge_limit =
            HostEvaluator::interactive_with_host(Rc::new(BridgeLimitHost), control).unwrap();
        let id = bridge_limit.evaluate_unit("() => 1").unwrap();
        let source = crate::compiler_data::Source::new("t.cljs", "1");
        let span = source.span(0..1).unwrap();
        let form = Form::from_data(
            Datum::new(D::Integer(1)),
            span.clone(),
            crate::compiler_data::Origin::Source,
        );
        let origin = ExpansionOrigin {
            macro_name: crate::compiler_data::Name::new(Some("t"), "m"),
            call: span,
            definition: None,
            helpers: Vec::new(),
        };
        assert!(
            bridge_limit
                .export_form(id, &form, origin, ConversionLimits::default())
                .is_err()
        );
        assert!(bridge_limit.control().poll().is_err());

        // Failed compiler callback caught by JS still invalidates an interactive session.
        struct CatchingCallbackHost {
            installed: RefCell<Option<(u64, usize)>>,
        }
        impl ScriptHost for CatchingCallbackHost {
            fn engine(&self) -> String {
                "catching-cb".into()
            }
            fn open(&self, _: u64, _: &str) -> Result<(), String> {
                Ok(())
            }
            fn call(&self, _: u64, name: &str, _: &str) -> Result<String, String> {
                if name == "evaluate"
                    && let Some((session, index)) = *self.installed.borrow()
                {
                    // Simulate JS catching the thrown compiler service error and returning normally.
                    let _ = serve(session, index, false, "0");
                    return Ok("1".into());
                }
                Ok("null".into())
            }
            fn install(
                &self,
                session: u64,
                name: &str,
                index: usize,
                strings: bool,
            ) -> Result<(), String> {
                if !strings && name == "__testFail" {
                    *self.installed.borrow_mut() = Some((session, index));
                }
                Ok(())
            }
            fn close(&self, _: u64) {}
        }
        let cb_host = Rc::new(CatchingCallbackHost {
            installed: RefCell::new(None),
        });
        let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
        let cb_eval = Rc::new(HostEvaluator::interactive_with_host(cb_host, control).unwrap());
        cb_eval
            .clone()
            .install_compiler_service("__testFail", Rc::new(|_, _| Err("unit failed".into())))
            .unwrap();
        let err = cb_eval.evaluate_unit("() => 1").unwrap_err();
        assert!(err.0.contains("unit failed"), "{}", err.0);
        assert!(cb_eval.control().poll().is_err());
    }

    #[test]
    fn dev_session_uses_script_host_and_provisional_ns_loading() {
        use crate::dev_session::{Action, DevSession};
        use crate::eval_session::EvalOptions;
        use crate::source_provider::{MemorySourceProvider, SourceInput};

        let host = Rc::new(Recording::default());
        let provider = Rc::new(MemorySourceProvider::new([(
            "demo/broken.cljs".into(),
            "(ns demo.broken) (def recovered 7)".into(),
        )]));
        let session = DevSession::new(&EvalOptions {
            script_host: Some(host.clone()),
            source_provider: Some(provider),
            ..Default::default()
        })
        .unwrap();

        // Confirm a macro-bearing form actually routes compile-time evaluation
        // through the supplied ScriptHost (not embedded V8).
        let macro_host = Rc::new(Recording::default());
        let macro_session = DevSession::new(&EvalOptions {
            script_host: Some(macro_host.clone()),
            ..Default::default()
        })
        .unwrap();
        let _ = macro_session.source(&SourceInput::new(
            "macro-probe.cljs",
            "(ns demo.macros) (defmacro id-m [x] x)",
        ));
        assert!(
            !macro_host.0.borrow().is_empty(),
            "DevSession with script_host must invoke ScriptHost during macro compilation"
        );

        let actions = session.source(&SourceInput::new(
            "inline-1.cljs",
            "(ns demo.util) (defn greet [x] x)",
        ));
        assert!(
            !actions.iter().any(|a| matches!(a, Action::Error(_))),
            "{actions:?}"
        );
        assert!(!session.loaded("demo.util"));
        session.mark_loaded("demo.util");
        assert!(session.loaded("demo.util"));

        let actions = session.source(&SourceInput::new(
            "inline-2.cljs",
            "(ns demo.main (:require [demo.util :as u :refer [greet]])) (u/greet (greet 1))",
        ));
        assert!(
            !actions.iter().any(|a| matches!(a, Action::Error(_))),
            "{actions:?}"
        );

        // With set_mark_ns_loaded(true), inline `ns` forms mark themselves loaded
        // once their section succeeds, even within a single script containing
        // multiple namespaces.
        session.set_mark_ns_loaded(true);
        let actions = session.load_file(&SourceInput::new(
            "multi-ns.cljs",
            "(ns demo.one) (def v 42) (ns demo.two (:require [demo.one :as one])) one/v",
        ));
        assert!(
            !actions.iter().any(|a| matches!(a, Action::Error(_))),
            "{actions:?}"
        );
        assert!(session.loaded("demo.one"));
        assert!(session.loaded("demo.two"));

        // A failing script must NOT mark its namespace loaded, so a subsequent
        // require can still load the namespace from the source provider.
        let failed = session.load_file(&SourceInput::new(
            "broken-inline.cljs",
            "(ns demo.broken) (def a",
        ));
        assert!(failed.iter().any(|a| matches!(a, Action::Error(_))));
        assert!(
            !session.loaded("demo.broken"),
            "failed script must not mark namespace loaded"
        );
        let recovered = session.source(&SourceInput::new(
            "use-broken.cljs",
            "(ns demo.use-broken (:require [demo.broken :as b])) b/recovered",
        ));
        assert!(
            !recovered.iter().any(|a| matches!(a, Action::Error(_))),
            "{recovered:?}"
        );
        assert!(session.loaded("demo.broken"));
    }
}
