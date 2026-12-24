//! Compiler-backed scripts and incremental REPL with explicit standard streams.
use light_cljs::compiler_data::{Datum, DatumKind, Name};
use light_cljs::config_file::{ConfigFile, Setting, Value, ValueKind};
use light_cljs::eval_session::PrintOptions;
use light_cljs::evaluator::{EvalError, ValueId};
use light_cljs::source_deps::{DepsConfig, DepsFlag, resolve_and_merge_roots, select_activation};
use light_cljs::source_provider::{FileSourceProvider, SourceInput};
use light_cljs::{EvalDiagnostic, EvalEngine, EvalOptions, EvalSession, UnhandledRejections};
use std::{
    cell::{Cell, RefCell},
    error::Error,
    ffi::OsString,
    fs,
    io::{self, BufRead, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SYNOPSIS: &str = "Running code in the embedded JavaScript engine:
  light-cljs [OPTIONS] -e EXPR [-e EXPR ...] [ARG ...]
  light-cljs [OPTIONS] -m NAMESPACE[/FUNCTION] [ARG ...]
  light-cljs [OPTIONS] FILE [ARG ...]
  light-cljs [OPTIONS] - [ARG ...]
  light-cljs repl [OPTIONS]";

pub const OPTIONS_HELP: &str =
    "  -e EXPR            Evaluate EXPR and print its final value (repeatable
                     before any other input, evaluated in order)
  -m NAMESPACE[/FUNCTION]
                     Require NAMESPACE from the source paths and call its
                     -main, or FUNCTION of NAMESPACE/FUNCTION, with the ARGs
  --source-paths DIR Explicit .lcljs/.cljs/.cljc namespace roots (.lcljs,
                     then .cljs, then .cljc; repeatable, one DIR each;
                     replaces light-cljs.edn :source-paths and skips reading
                     light-cljs.edn)
  --deps             Resolve source roots from deps.edn (next to light-cljs.edn
                     when configured, or in the current directory otherwise)
  --deps-file PATH   Resolve source roots from PATH instead of deps.edn
  --deps-alias ALIAS Apply root alias ALIAS (:extra-paths, :extra-deps,
                     :override-deps) from deps.edn (repeatable, in order;
                     implies --deps and replaces :deps :aliases)
  --no-deps          Disable :deps from light-cljs.edn
  --engine NAME      Select the engine compiled into this executable
  --stats            Report the engine, wall time and peak RSS on stderr
  --memory-limit N   JavaScript heap bytes (repl: 67108864; scripts: 4294967296)
  --stack-limit N    JavaScript stack bytes (1048576)
  --source-limit N   Source bytes per input (4194304)
  --output-limit N   UTF-8 emitted/rendered bytes per operation
                     (repl: 1048576; scripts: unlimited)
  --print-length N   Collection result length (100)
  --print-level N    Collection result depth (20)
  --elide-asserts    Compile without assert and fn :pre/:post checks
  --warnings         Warning mode: undeclared Vars and conflicting arities are
                     warnings, printed to stderr, as compile --warnings does

-e, FILE and - print the final value only after success; program output is
immediate. All light-cljs options must come before the input; once the input
(-e, -m, FILE or -) has been seen, every remaining argument becomes a string of
*command-line-args* (dropping only the first --, so a -- --b gives [\"a\" \"--b\"]).
-m calls the function with the ARGs, as cljs.main -m and a shadow-cljs
:node-script :main do, and prints no result.
When light-cljs.edn is found in the current or a parent directory and
--source-paths is not given, its :source-paths are used (resolved against the
file's directory); an invalid light-cljs.edn fails unless --source-paths is given.
A script and a repl form run to their end, as node FILE does: there is no
deadline, only the heap limit, and no output limit stops a script by default.
js/console.log and console.info write to stdout, console.error and
console.warn to stderr.
repl retains namespaces and *1/*2/*3/*e and recovers language/reader errors.
Terminal prompts go to stderr. Terminal engine limits/cancellation exit nonzero.
Legacy --fuel/--allocation-limit/--call-depth/--evaluation-depth are rejected.
.clj inputs are retired: rename/adapt to .lcljs, .cljs or .cljc with :lcljs/:cljs conditionals.
Numbers use JavaScript semantics; ECMAScript intrinsics work. No Node/JVM process.
Package requires such as [\"react\" :as r] read globalThis.lightCljsPackages[\"react\"]
at each use; no package is loaded, so supply the registry first, for example with
(set! js/lightCljsPackages (js-obj \"react\" ...)).";
enum Input {
    Stdin,
    File(PathBuf),
    Text(String),
    /// `-m NAMESPACE[/FUNCTION]`: the function to call with the arguments.
    Main(String),
}
struct Options {
    input: Option<Input>,
    roots: Vec<PathBuf>,
    deps: DepsFlag,
    eval: EvalOptions,
    stats: bool,
}
/// The heap of a script without `--memory-limit`.
const SCRIPT_MEMORY_LIMIT: usize = 4 << 30;
impl Options {
    /// The options before any flag. Neither a REPL form nor a script has a
    /// deadline. A script is a program run to its end, as `node FILE` runs
    /// one, so it also gets a large heap and no output limit unless a flag
    /// sets one.
    fn new(repl: bool) -> Self {
        let mut eval = EvalOptions {
            print: print_defaults(),
            ..Default::default()
        };
        if !repl {
            eval.engine.memory_limit = SCRIPT_MEMORY_LIMIT;
            eval.max_output_bytes = usize::MAX;
        }
        Self {
            input: None,
            roots: Vec::new(),
            deps: DepsFlag::default(),
            stats: false,
            eval,
        }
    }
}
/// How results print without `--print-length` and `--print-level`.
pub(crate) fn print_defaults() -> PrintOptions {
    PrintOptions {
        length: Some(100),
        level: Some(20),
        ..Default::default()
    }
}
/// Read `--print-length N` or `--print-level N` into `print`, the flags of
/// the connected client: whether `flag` is one of them.
pub(crate) fn print_flag(
    flag: &str,
    args: &mut impl Iterator<Item = OsString>,
    print: &mut PrintOptions,
) -> Result<bool> {
    match flag {
        "--print-length" => print.length = Some(size(args, flag)?),
        "--print-level" => print.level = Some(size(args, flag)?),
        _ => return Ok(false),
    }
    Ok(true)
}
fn argument(args: &mut impl Iterator<Item = OsString>, flag: &str) -> Result<OsString> {
    args.next()
        .ok_or_else(|| format!("{flag} requires a value").into())
}
fn number(args: &mut impl Iterator<Item = OsString>, flag: &str) -> Result<u64> {
    let value = argument(args, flag)?;
    let text = value.to_str().unwrap_or("");
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{flag} requires a nonnegative integer").into());
    }
    text.parse()
        .map_err(|_| format!("{flag} value is too large").into())
}
fn size(args: &mut impl Iterator<Item = OsString>, flag: &str) -> Result<usize> {
    usize::try_from(number(args, flag)?).map_err(|_| format!("{flag} value is too large").into())
}
fn options(repl: bool, mut args: impl Iterator<Item = OsString>) -> Result<Option<Options>> {
    let mut options = Options::new(repl);
    let mut script_args = false;
    let mut dropped_dash_dash = false;
    let mut positional_before_input = false;
    while let Some(arg) = args.next() {
        if script_args {
            if !dropped_dash_dash && arg == "--" {
                dropped_dash_dash = true;
                continue;
            }
            options.eval.arguments.push(
                arg.into_string()
                    .map_err(|_| "script arguments must be valid UTF-8")?,
            );
            continue;
        }
        let flag = arg.to_str().unwrap_or("");
        if let Some(Input::Text(ref mut text)) = options.input {
            match flag {
                "-e" => {
                    let expr = argument(&mut args, flag)?
                        .into_string()
                        .map_err(|_| "source must be valid UTF-8")?;
                    text.push('\n');
                    text.push_str(&expr);
                    continue;
                }
                "-m" => {
                    return Err("-e and -m cannot be combined".into());
                }
                "--" => {
                    script_args = true;
                    dropped_dash_dash = true;
                    continue;
                }
                _ => {
                    script_args = true;
                    options.eval.arguments.push(
                        arg.into_string()
                            .map_err(|_| "script arguments must be valid UTF-8")?,
                    );
                    continue;
                }
            }
        }
        if !positional_before_input {
            match flag {
                "--help" | "-h" => {
                    println!("{SYNOPSIS}\n\n{OPTIONS_HELP}");
                    return Ok(None);
                }
                "--connect" if repl => {
                    return Err(
                        "repl --connect is not supported; use light-cljs cljs-repl --connect HOST:PORT"
                            .into(),
                    );
                }
                "--" => {
                    positional_before_input = true;
                    continue;
                }
                "--source-paths" => {
                    options.roots.push(argument(&mut args, flag)?.into());
                    continue;
                }
                _ if options.deps.accept(flag, &mut args)? => {
                    continue;
                }
                "--memory-limit" => {
                    options.eval.engine.memory_limit = size(&mut args, flag)?;
                    continue;
                }
                "--stats" => {
                    options.stats = true;
                    continue;
                }
                "--stack-limit" => {
                    options.eval.engine.stack_limit = size(&mut args, flag)?;
                    continue;
                }
                "--source-limit" => {
                    options.eval.max_source_bytes = size(&mut args, flag)?;
                    continue;
                }
                "--output-limit" => {
                    options.eval.max_output_bytes = size(&mut args, flag)?;
                    continue;
                }
                "--fuel" | "--allocation-limit" | "--call-depth" | "--evaluation-depth" => {
                    let replacement = match flag {
                        "--fuel" => {
                            return Err("--fuel is retired and has no replacement: nothing counts an operation's work".into());
                        }
                        "--allocation-limit" => "--memory-limit (JS heap bytes)",
                        _ => "--stack-limit (JS stack bytes)",
                    };
                    return Err(format!("{flag} is retired; use {replacement}; native resource units are not equivalent").into());
                }
                "--print-length" | "--print-level" => {
                    print_flag(flag, &mut args, &mut options.eval.print)?;
                    continue;
                }
                "--engine" => {
                    let name = argument(&mut args, flag)?;
                    options.eval.backend = EvalEngine::parse(name.to_str().unwrap_or(""))?;
                    continue;
                }
                "--elide-asserts" => {
                    options.eval.assertions = false;
                    continue;
                }
                "--warnings" => {
                    options.eval.warning_mode = true;
                    options.eval.warnings = Some(Rc::new(|warning| {
                        let mut err = io::stderr().lock();
                        writeln!(err, "WARNING: {}", diagnostic(warning))
                            .and_then(|_| err.flush())
                            .map_err(|e| EvalError(e.to_string()))
                    }));
                    continue;
                }
                "-m" if !repl => {
                    options.input = Some(Input::Main(
                        argument(&mut args, flag)?
                            .into_string()
                            .map_err(|_| "-m requires NAMESPACE or NAMESPACE/FUNCTION")?,
                    ));
                    script_args = true;
                    continue;
                }
                "-e" if !repl => {
                    options.input = Some(Input::Text(
                        argument(&mut args, flag)?
                            .into_string()
                            .map_err(|_| "source must be valid UTF-8")?,
                    ));
                    continue;
                }
                _ if flag.starts_with('-') && flag != "-" => {
                    if let Some(hint) = crate::removed_flag_replacement(flag) {
                        return Err(format!("unknown flag: {flag} ({hint})").into());
                    }
                    return Err(
                        format!("unknown flag: {flag}\n{SYNOPSIS}\n\n{OPTIONS_HELP}").into(),
                    );
                }
                _ => (),
            }
        }
        if repl {
            return Err(format!(
                "unexpected input argument: {}\n{SYNOPSIS}\n\n{OPTIONS_HELP}",
                arg.to_string_lossy()
            )
            .into());
        }
        options.input = Some(if arg == "-" {
            Input::Stdin
        } else {
            Input::File(arg.into())
        });
        script_args = true;
    }
    if !repl && options.input.is_none() {
        return Err(format!(
            "expected -e EXPR, -m NAMESPACE[/FUNCTION], FILE, or -\n{SYNOPSIS}\n\n{OPTIONS_HELP}"
        )
        .into());
    }
    Ok(Some(options))
}

/// Declared before the session so the child has exited by measurement.
struct EvalStats(EvalEngine, std::time::Instant);
impl Drop for EvalStats {
    fn drop(&mut self) {
        let mut err = io::stderr().lock();
        let _ = writeln!(
            err,
            "light-cljs-stats 1\nengine {}\ntime.wall-ms {:.3}",
            self.0.name(),
            self.1.elapsed().as_secs_f64() * 1000.0
        );
        if let Some(bytes) = light_cljs::compile_stats::peak_rss() {
            let _ = writeln!(err, "memory.peak-rss-bytes {bytes}");
        }
        #[cfg(light_bbp)]
        if let Some(bytes) = light_cljs::compile_stats::peak_child_rss() {
            let _ = writeln!(err, "memory.child-peak-rss-bytes {bytes}");
            let _ = writeln!(
                err,
                "memory.peak-children {}",
                light_cljs::compile_stats::peak_children()
            );
        }
    }
}
pub fn run(repl: bool, args: impl Iterator<Item = OsString>) -> Result<()> {
    let Some(mut options) = options(repl, args)? else {
        return Ok(());
    };
    let _stats = options
        .stats
        .then(|| EvalStats(options.eval.backend, std::time::Instant::now()));
    let main = matches!(options.input, Some(Input::Main(_)));
    let source = if repl {
        None
    } else {
        let (name, text) = match options.input.expect("validated input") {
            Input::Main(target) => ("<main>.cljc".to_owned(), main_source(&target)?),
            Input::Text(text) => ("<text>.cljc".to_owned(), text),
            Input::File(path) => {
                if path.extension().is_some_and(|s| s == "clj") {
                    return Err(".clj scripts are retired; rename/adapt to .lcljs, .cljs or .cljc using :lcljs/:cljs reader conditionals".into());
                }
                let text =
                    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                (path.to_string_lossy().into_owned(), text)
            }
            Input::Stdin => {
                let mut text = String::new();
                io::stdin().read_to_string(&mut text)?;
                ("<stdin>.cljc".into(), text)
            }
        };
        Some(SourceInput::new(name, text))
    };
    let continuation = Rc::new(Cell::new(false));
    let reader = Rc::new(RefCell::new(io::BufReader::new(io::stdin())));
    let prompt = repl && io::stdin().is_terminal();
    let continued = continuation.clone();
    options.eval.input = Some(Rc::new(move |control| {
        control.poll()?;
        if prompt && continued.replace(true) {
            eprint!("...=> ");
            io::stderr().flush().map_err(|e| EvalError(e.to_string()))?;
        }
        let mut text = String::new();
        let n = reader
            .borrow_mut()
            .read_line(&mut text)
            .map_err(|e| EvalError(e.to_string()))?;
        Ok((n != 0).then_some(text))
    }));
    options.eval.output = Some(Rc::new(|text| {
        let mut out = io::stdout().lock();
        out.write_all(text.as_bytes())
            .and_then(|_| out.flush())
            .map_err(|e| EvalError(e.to_string()))
    }));
    options.eval.error_output = Some(Rc::new(|text| {
        let mut err = io::stderr().lock();
        err.write_all(text.as_bytes())
            .and_then(|_| err.flush())
            .map_err(|e| EvalError(e.to_string()))
    }));
    if !options.roots.is_empty() {
        if options.deps.is_enabled_explicitly() {
            let start = std::env::current_dir()?;
            let activation = select_activation(&DepsConfig::disabled(), &options.deps, &start);
            let (merged, _) =
                resolve_and_merge_roots(std::mem::take(&mut options.roots), &activation)?;
            options.roots = merged;
        }
    } else {
        let start = std::env::current_dir()?;
        if let Some(path) = ConfigFile::discover(&start) {
            let environment = |name: &str| std::env::var(name).ok();
            let file = ConfigFile::read(&path, &environment).map_err(|error| error.to_string())?;
            let project_roots: Vec<PathBuf> =
                match file.setting(Setting::SourcePaths).map(|value| &value.kind) {
                    Some(ValueKind::Vector(values) | ValueKind::Set(values)) => values
                        .iter()
                        .filter_map(Value::as_str)
                        .map(|root| file.resolve(Path::new(root)))
                        .collect(),
                    _ => Vec::new(),
                };
            let activation =
                select_activation(&file.deps_config(), &options.deps, file.project_dir());
            let (merged, _) = resolve_and_merge_roots(project_roots, &activation)?;
            options.roots = merged;
        } else if options.deps.is_enabled_explicitly() {
            let activation = select_activation(&DepsConfig::disabled(), &options.deps, &start);
            let (merged, _) = resolve_and_merge_roots(Vec::new(), &activation)?;
            options.roots = merged;
        }
    }
    if !options.roots.is_empty() {
        options.eval.source_provider = Some(Rc::new(FileSourceProvider::new(options.roots)));
    }
    // A rejection no handler catches fails a script, as in Node, and is a
    // warning after the form's result in the REPL, as in Node's REPL.
    if !repl {
        options.eval.unhandled_rejections = UnhandledRejections::Fail;
    }
    let mut session = EvalSession::new(options.eval)?;
    if repl {
        return repl_loop(&mut session, continuation, prompt);
    }
    let source = source.unwrap();
    bind_file(&mut session, &source.file)?;
    let value = session
        .eval_source(&source)
        .map_err(|e| diagnostic(&e))?
        .value;
    // A main function's value is not a result, as with `cljs.main -m`.
    if main {
        session.release(value)?;
        return Ok(());
    }
    let rendered = session.print(value).map_err(|e| diagnostic(&e))?;
    session.release(value)?;
    write_result(&rendered)
}
/// The script of `-m TARGET`: require the namespace, then apply its
/// `-main`, or the function `TARGET` names after a slash, to the arguments.
fn main_source(target: &str) -> Result<String> {
    let (namespace, function) = target.split_once('/').unwrap_or((target, "-main"));
    let symbol = |text: &str| {
        !text.is_empty()
            && !text.starts_with(|c: char| c.is_ascii_digit() || c == ':')
            && !text
                .chars()
                .any(|c| c.is_whitespace() || "()[]{}\"'`~@^;,#\\/".contains(c))
    };
    if !symbol(namespace) || !symbol(function) {
        return Err(format!("-m requires NAMESPACE or NAMESPACE/FUNCTION, got {target}").into());
    }
    Ok(format!(
        "(require '{namespace})\n(apply {namespace}/{function} *command-line-args*)\n"
    ))
}
fn bind_file(session: &mut EvalSession, file: &str) -> Result<()> {
    let value = session.value(&Datum::new(DatumKind::String(
        file.encode_utf16().collect(),
    )))?;
    session.bind("cljs.core/*file*", value)?;
    session.release(value)?;
    Ok(())
}
fn write_result(text: &str) -> Result<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{text}")?;
    stdout.flush()?;
    Ok(())
}
pub(crate) fn diagnostic(error: &EvalDiagnostic) -> String {
    let mut text = error.to_string();
    if let Some(span) = &error.location {
        let bytes = span.bytes();
        text.push_str(&format!(" (bytes {}..{})", bytes.start, bytes.end));
    }
    text
}
fn remember_error(session: &mut EvalSession, error: &EvalDiagnostic, runtime: bool) -> Result<()> {
    let retained = if runtime {
        let value = session.last_exception()?;
        if matches!(session.data(value), Ok(data) if matches!(data.kind(), DatumKind::Nil)) {
            session.release(value)?;
            None
        } else {
            Some(value)
        }
    } else {
        None
    };
    let value = if let Some(value) = retained {
        value
    } else {
        let message = session.value(&Datum::new(DatumKind::String(
            diagnostic(error).encode_utf16().collect(),
        )))?;
        let phase = if runtime { "analysis" } else { "read" };
        let mut entries = vec![
            Datum::new(DatumKind::Keyword(Name::new(None, "phase"))),
            Datum::new(DatumKind::Keyword(Name::new(None, phase))),
        ];
        if let Some(span) = &error.location {
            let (line, column) = span.source().line_column(span.bytes().start).unwrap();
            for (key, value) in [
                (
                    "file",
                    DatumKind::String(span.source().name().encode_utf16().collect()),
                ),
                ("line", DatumKind::Double(line as f64)),
                ("column", DatumKind::Double(column as f64)),
            ] {
                entries.push(Datum::new(DatumKind::Keyword(Name::new(None, key))));
                entries.push(Datum::new(value));
            }
        }
        let data = session.value(&Datum::new(DatumKind::Collection {
            kind: light_cljs::CollectionKind::Map,
            children: entries.into(),
        }))?;
        let function = session.lookup("cljs.core/ex-info")?;
        let value = session.invoke(function, &[message, data])?;
        for id in [message, data, function] {
            session.release(id)?;
        }
        value
    };
    session.bind("cljs.core/*e", value)?;
    session.release(value)?;
    Ok(())
}
fn remember_result(session: &mut EvalSession, value: ValueId) -> Result<()> {
    let one = session.lookup("cljs.core/*1")?;
    let two = session.lookup("cljs.core/*2")?;
    session.bind("cljs.core/*3", two)?;
    session.bind("cljs.core/*2", one)?;
    session.bind("cljs.core/*1", value)?;
    for id in [one, two, value] {
        session.release(id)?;
    }
    Ok(())
}
fn repl_loop(session: &mut EvalSession, continuation: Rc<Cell<bool>>, prompt: bool) -> Result<()> {
    bind_file(session, "<stdin>.cljc")?;
    loop {
        continuation.set(false);
        if prompt {
            eprint!("{}=> ", session.namespace());
            io::stderr().flush()?;
        }
        let mut runtime = false;
        let result = match session.read_input_form() {
            Ok(None) => break,
            Ok(Some(form)) => {
                runtime = true;
                session
                    .eval_form(&form)
                    .and_then(|result| match session.print(result.value) {
                        Ok(text) => Ok((result.value, text)),
                        Err(error) => {
                            let _ = session.release(result.value);
                            Err(error)
                        }
                    })
            }
            Err(error) if error.location.is_none() => return Err(diagnostic(&error).into()),
            Err(error) => Err(error),
        };
        match result {
            Ok((value, text)) => {
                write_result(&text)?;
                remember_result(session, value)?;
            }
            Err(error) => {
                if error.message.contains("Maximum call stack size exceeded") {
                    return Err(
                        format!("{}; start a fresh repl command", diagnostic(&error)).into(),
                    );
                }
                // Sticky engine failure cannot be repaired by catching a language exception.
                session
                    .control()
                    .poll()
                    .map_err(|e| format!("{e}; start a fresh repl command"))?;
                eprintln!("light-cljs: {}", diagnostic(&error));
                remember_error(session, &error, runtime)?;
            }
        }
        for report in session.take_unhandled_rejections() {
            eprintln!("light-cljs: WARNING: {report}");
        }
        session.recover_input()?;
    }
    Ok(())
}
