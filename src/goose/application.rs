//! Native transport for the same data and value services used by ScriptHost.
//! The child owns the entire application heap. Only service requests, opaque
//! value IDs and ABI 5 descriptors cross the pipes.
use super::*;
use crate::{
    eval_session::{HostCallback, Input},
    evaluator::{BuildResources, HostArity, HostCall, MemoryPool},
};
use std::{
    borrow::Cow,
    cell::Cell,
    io::{BufRead, BufReader, BufWriter, Write},
    process::{Child, ChildStdin, Stdio},
    sync::Arc,
    time::Duration,
};

#[cfg(not(unix))]
use std::sync::mpsc;
#[cfg(unix)]
use std::{
    io::Read,
    os::{fd::OwnedFd, unix::net::UnixStream},
};

// The parent and child may nest RPCs arbitrarily during macro callbacks.
// Poll the operation control on an idle pipe *inside* a read. This keeps
// partially received UTF-8, headers and large payloads in the same reader.
// Unix does not need a second thread or a channel hop on each response.
#[cfg(unix)]
struct Replies {
    input: UnixStream,
    control: ExecutionControl,
}

#[cfg(unix)]
impl Read for Replies {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        use std::io::ErrorKind;
        loop {
            match self.input.read(bytes) {
                Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => {
                    self.control.poll().map_err(std::io::Error::other)?;
                }
                other => return other,
            }
        }
    }
}

type Callback = Rc<dyn Fn(ExecutionControl, String) -> Result<String, EvalError>>;
type Expand = Rc<dyn Fn(ExecutionControl, Form, bool) -> Result<Form, EvalError>>;
#[derive(Clone)]
struct Expansion {
    call: Form,
    origin: ExpansionOrigin,
    limits: ConversionLimits,
    expand: Expand,
}
#[derive(Default)]
pub(super) struct Bindings {
    callbacks: RefCell<Vec<Callback>>,
    expansion: RefCell<Option<Expansion>>,
    functions: RefCell<Vec<(String, HostArity, HostCallback)>>,
    inputs: RefCell<Vec<Input>>,
    bytes: Cell<i64>,
    pub(super) headroom: Cell<usize>,
    pub(super) builtin_registry: Cell<bool>,
    pub(super) namespace_probe: RefCell<Option<(usize, crate::compiler_evaluator::NamespaceProbe)>>,
    readers: RefCell<ReaderDictionary>,
}

// Every row carries fresh arrays, including for repeated full registrations.
// The service calls the current registerReaderNamespace in program order.
// Two fields add bindings, three replace without a reader context, five
// replace with aliases, refers, excludes and the namespace's macro names.
fn reader_rows(
    registration: &crate::reader_registration::Registration<'_>,
    mut dictionary: Option<&mut ReaderDictionary>,
) -> String {
    use crate::source_map::json_string;
    fn list<T>(
        out: &mut String,
        items: impl IntoIterator<Item = T>,
        mut item: impl FnMut(&mut String, T),
    ) {
        out.push('[');
        for (i, value) in items.into_iter().enumerate() {
            if i != 0 {
                out.push(',');
            }
            item(out, value);
        }
        out.push(']');
    }
    let tables = registration.tables;
    let first_slot = dictionary.as_ref().map(|dict| dict.slots.len());
    let mut added = String::new();
    let mut args = String::from("[");
    list(&mut args, registration.plan, |out, planned| {
        if let Some(dict) = dictionary.as_ref()
            && let Some((previous, id)) = dict.last.get(planned.namespace)
            && previous.ptr_eq(&Rc::downgrade(&planned.row))
        {
            write!(out, "{id}").unwrap();
            return;
        }
        let start = out.len();
        let context = planned
            .full
            .then(|| tables.reader_contexts.get(planned.namespace))
            .flatten();
        out.push('[');
        json_string(out, planned.namespace);
        out.push(',');
        let names = planned
            .row
            .ids
            .iter()
            .map(|id| tables.globals[id.0].name.as_str());
        let macros = context
            .into_iter()
            .flat_map(|ctx| &ctx.macros)
            .map(String::as_str);
        list(out, names.chain(macros), json_string);
        if let Some(ctx) = context {
            out.push(',');
            list(out, &ctx.aliases, |out, (a, b)| {
                list(out, [a.as_str(), b.as_str()], json_string)
            });
            out.push(',');
            list(out, &ctx.refers, |out, (a, b, c)| {
                list(out, [a.as_str(), b.as_str(), c.as_str()], json_string)
            });
            out.push(',');
            list(out, ctx.excludes.iter().map(String::as_str), json_string);
        } else if planned.full {
            out.push_str(",[]");
        }
        out.push(']');
        if let Some(dict) = dictionary.as_deref_mut()
            && let Some(id) = dict.reference(&out[start..], &mut added)
        {
            if planned.retained() {
                dict.last.insert(
                    planned.namespace.to_owned(),
                    (Rc::downgrade(&planned.row), id),
                );
            }
            out.truncate(start);
            write!(out, "{id}").unwrap();
        }
    });
    if let Some(start) = first_slot {
        write!(args, ",{start},[{added}]").unwrap();
    }
    args.push(']');
    args
}

// Nested compiler callbacks can require thousands of repeated, full
// registrations. Share the encoded rows, never the mutable JS arguments.
// Only a live, identical compiler row can bypass encoding. On a miss
// the full text remains the key, including every name and binding in order.
#[derive(Default)]
struct ReaderDictionary {
    slots: HashMap<Box<str>, usize>,
    // At most one entry per namespace in slots. A weak reference keeps
    // the allocation's identity unique without retaining its IDs or text.
    last: HashMap<String, (Weak<crate::reader_registration::ReaderRow>, usize)>,
    bytes: usize,
}
impl Bindings {
    pub(super) fn reader_arguments(
        &self,
        registration: &crate::reader_registration::Registration<'_>,
        interactive: bool,
    ) -> String {
        if interactive || registration.plan.len() < 8 {
            return reader_rows(registration, None);
        }
        reader_rows(registration, Some(&mut self.readers.borrow_mut()))
    }
}
impl ReaderDictionary {
    fn reference(&mut self, row: &str, added: &mut String) -> Option<usize> {
        if let Some(&id) = self.slots.get(row) {
            return Some(id);
        }
        let id = self.slots.len();
        if id >= 2048 || self.bytes + row.len() > 1024 * 1024 {
            return None;
        }
        if !added.is_empty() {
            added.push(',');
        }
        added.push_str(row);
        self.bytes += row.len();
        self.slots.insert(row.into(), id);
        Some(id)
    }
}

const MAX_FRAME: usize = 64 * 1024 * 1024;
const IMAGE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bbp-services.gsp"));

struct Reply {
    tag: String,
    text: String,
    bytes: i64,
}
fn read_reply(reader: &mut impl BufRead) -> Option<Reply> {
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut fields = line.split_ascii_whitespace();
    let tag = fields.next()?.to_owned();
    let len: usize = fields.next()?.parse().ok()?;
    let bytes: i64 = fields.next()?.parse().ok()?;
    if len > MAX_FRAME || fields.next().is_some() {
        return None;
    }
    let mut raw = vec![0; len];
    reader.read_exact(&mut raw).ok()?;
    Some(Reply {
        tag,
        text: String::from_utf8(raw).ok()?,
        bytes,
    })
}
// Each full compiler realm starts with its reserved share. The worker
// requests more only after a collection, and releases that loan with the
// process. A worker with a large temporary loan retires between units.
struct Share {
    pool: Arc<MemoryPool>,
    base: usize,
    extra: Cell<usize>,
}
impl Share {
    fn grow(&self, used: usize) -> usize {
        let required = used.saturating_sub(self.base + self.extra.get());
        if required != 0 {
            let bytes = self.pool.take(required.max(4 << 20), required);
            self.extra.set(self.extra.get() + bytes);
        }
        self.base + self.extra.get()
    }
}
impl Drop for Share {
    fn drop(&mut self) {
        self.pool.give(self.extra.get());
    }
}
struct Bbp {
    // The child emits EXPORT only for a completed top-level call.
    // Nested calls still return through the suspended JS request loop.
    export_pending: Cell<bool>,
    process: RefCell<Child>,
    _live: crate::compile_stats::LiveChild,
    embedded: bool,
    directory: std::path::PathBuf,
    writer: RefCell<BufWriter<ChildStdin>>,
    #[cfg(unix)]
    replies: RefCell<BufReader<Replies>>,
    #[cfg(not(unix))]
    replies: mpsc::Receiver<Reply>,
    control: ExecutionControl,
    share: Option<Share>,
}
impl Drop for Bbp {
    fn drop(&mut self) {
        let process = self.process.get_mut();
        let _ = process.kill();
        let _ = process.wait();
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}
fn session(id: u64) -> Result<HostEvaluator, EvalError> {
    SESSIONS
        .with(|s| s.borrow().get(&id).and_then(Weak::upgrade))
        .map(HostEvaluator)
        .ok_or_else(|| error("expired BBP session"))
}
fn quoted(text: &str) -> String {
    let mut encoded = String::new();
    write_text(&mut encoded, text.encode_utf16());
    encoded
}
fn string(value: &Json) -> Result<String, EvalError> {
    Ok(String::from_utf16_lossy(value.text()?))
}
impl Bbp {
    fn start(options: &EvaluatorOptions, control: ExecutionControl) -> Result<Self, EvalError> {
        Self::start_with_share(options, control, None)
    }
    fn start_with_share(
        options: &EvaluatorOptions,
        control: ExecutionControl,
        share: Option<Share>,
    ) -> Result<Self, EvalError> {
        #[cfg(test)]
        crate::goose_evaluator::APPLICATION_STARTS
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let directory =
            std::env::temp_dir().join(format!("light-cljs-session-{}-{id}", std::process::id()));
        #[cfg(unix)]
        let (replies, stdout) = (|| -> std::io::Result<_> {
            let (input, output) = UnixStream::pair()?;
            input.set_read_timeout(Some(Duration::from_millis(5)))?;
            let replies = RefCell::new(BufReader::new(Replies {
                input,
                control: control.clone(),
            }));
            Ok((replies, Stdio::from(OwnedFd::from(output))))
        })()
        .map_err(|e| EvalError(format!("BBP response pipe: {e}")))?;
        #[cfg(not(unix))]
        let stdout = Stdio::piped();
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder
            .create(&directory)
            .map_err(|e| EvalError(format!("BBP session directory: {e}")))?;
        let live = crate::compile_stats::LiveChild::starting();
        let (mut process, embedded) = crate::goose_evaluator::runner_command(&directory)
            .and_then(|(mut command, embedded)| {
                command.env_remove("BBP_SESSION_SHARE");
                if let Some(share) = &share {
                    command.env("BBP_SESSION_SHARE", share.base.to_string());
                }
                command
                    .arg("--application")
                    .arg(options.memory_limit.min(i64::MAX as usize).to_string())
                    .arg(options.stack_limit.min(i64::MAX as usize).to_string())
                    .stdin(Stdio::piped())
                    .stdout(stdout)
                    .spawn()
                    .map(|child| (child, embedded))
            })
            .map_err(|e| {
                let _ = std::fs::remove_dir_all(&directory);
                EvalError(format!("start BBP session: {e}"))
            })?;
        #[cfg(not(unix))]
        let mut reader = BufReader::new(process.stdout.take().unwrap());
        let writer = RefCell::new(BufWriter::new(process.stdin.take().unwrap()));
        #[cfg(not(unix))]
        let (tx, replies) = mpsc::sync_channel(1);
        let host = Self {
            export_pending: Cell::new(false),
            process: RefCell::new(process),
            _live: live,
            embedded,
            directory,
            writer,
            replies,
            control,
            share,
        };
        #[cfg(not(unix))]
        std::thread::Builder::new()
            .name("bbp-session".into())
            .spawn(move || {
                while let Some(reply) = read_reply(&mut reader) {
                    if tx.send(reply).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| EvalError(e.to_string()))?;
        Ok(host)
    }
    // Do not hold either pipe's borrow across a callback. A callback may
    // itself invoke the child, then reply to the still-suspended operation.
    fn exchange(&self, generation: u64, mut frame: Cow<'_, [u8]>) -> Result<String, String> {
        let evaluator = session(generation).map_err(|e| e.0)?;
        loop {
            self.control.poll().map_err(|e| e.0)?;
            if frame.len() > MAX_FRAME {
                return Err("BBP session frame limit exceeded".into());
            }
            if !frame.is_empty() {
                let mut writer = self.writer.borrow_mut();
                writeln!(writer, "{}", frame.len())
                    .and_then(|_| writer.write_all(&frame))
                    .and_then(|_| writer.flush())
                    .map_err(|e| format!("BBP session write: {e}"))?;
            }
            let reply = loop {
                #[cfg(unix)]
                let reply = read_reply(&mut *self.replies.borrow_mut()).ok_or_else(|| {
                    let _ = self.process.borrow_mut().kill();
                    if let Err(error) = self.control.poll() {
                        return error.0;
                    }
                    self.control.invalidate();
                    "BBP session ended unexpectedly".to_owned()
                })?;
                #[cfg(not(unix))]
                let reply = loop {
                    match self.replies.recv_timeout(Duration::from_millis(5)) {
                        Ok(reply) => break reply,
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            if let Err(e) = self.control.poll() {
                                let _ = self.process.borrow_mut().kill();
                                return Err(e.0);
                            }
                        }
                        Err(_) => {
                            self.control.invalidate();
                            return Err("BBP session ended unexpectedly".into());
                        }
                    }
                };
                if reply.tag != "DROP" {
                    break reply;
                }
                // GC reports only opaque tokens that no live descriptor or
                // primitive/weak provenance table still holds. No reply is due.
                let mut bridge = evaluator.0.bridge.borrow_mut();
                let mut ids = reply.text.split_ascii_whitespace().map(str::parse::<u32>);
                while let Some(first) = ids.next() {
                    let Ok(first) = first else {
                        return Err("invalid BBP token range".into());
                    };
                    let Some(Ok(last)) = ids.next() else {
                        return Err("invalid BBP token range".into());
                    };
                    if first == 0 || first > last || last > bridge.next_token {
                        return Err("invalid BBP token range".into());
                    }
                    for id in first..=last {
                        if bridge.borrowed.remove(&id).is_none() {
                            return Err("missing BBP token".into());
                        }
                    }
                }
            };
            if reply.bytes > 0 {
                evaluator.0.application.bytes.set(reply.bytes);
            }
            match reply.tag.as_str() {
                "EXPORT" => {
                    self.export_pending.set(true);
                    return Ok(reply.text);
                }
                "OK" => return Ok(reply.text),
                "ERROR" => return Err(reply.text),
                "GROW" => {
                    let share = self.share.as_ref().ok_or("unexpected BBP heap request")?;
                    let used = usize::try_from(reply.bytes).map_err(|_| "invalid BBP heap size")?;
                    let granted = share.grow(used);
                    evaluator.0.application.headroom.set(share.extra.get());
                    frame = Cow::Owned(granted.to_string().into_bytes());
                    continue;
                }
                "MEMORY" => {
                    self.control.memory_exhausted();
                    return Err(self.control.check().expect_err("terminal memory error").0);
                }
                "FAULT" => {
                    evaluator.0.remember_error(&EvalError(reply.text.clone()));
                    self.control.invalidate();
                    return Err(reply.text);
                }
                "HOST" => {}
                _ => {
                    self.control.invalidate();
                    return Err("invalid BBP response".into());
                }
            }
            if let Some(result) = reply
                .text
                .strip_prefix("[\"return\",")
                .and_then(|s| s.strip_suffix(']'))
            {
                return Ok(result.to_owned());
            }
            let request = Json::parse(&reply.text).map_err(|e| e.0)?;
            if request
                .at(0)
                .text()
                .is_ok_and(|v| v.iter().copied().eq("throw".encode_utf16()))
            {
                return Err(string(request.at(1)).unwrap_or_else(|e| e.0));
            }
            frame = Cow::Owned(
                match evaluator.callback(&request) {
                    Ok(data) => format!("[\"ok\",{data}]"),
                    Err(e) => format!("[\"error\",{}]", quoted(&e.0)),
                }
                .into_bytes(),
            );
        }
    }
}
impl ScriptHost for Bbp {
    fn engine(&self) -> String {
        "bbp".into()
    }
    fn open(&self, session: u64, _services: &str) -> Result<(), String> {
        // This private host only ever opens the canonical services that
        // build.rs compiled with the bundled engine.
        let current = self::session(session).map_err(|e| e.0)?;
        current.0.bridge.borrow_mut().managed_tokens = true;
        current.0.application.builtin_registry.set(true);
        self.exchange(
            session,
            Cow::Borrowed(if self.embedded { &[] } else { IMAGE }),
        )
        .map(drop)
    }
    fn call(&self, session: u64, name: &str, arguments: &str) -> Result<String, String> {
        // The bridge check runs in the child at the end of this call. A
        // nested compiler entry can change frames before the next request.
        let frame = if self.export_pending.replace(false) {
            if name != "exportForm" {
                self.control.invalidate();
                return Err("BBP export continuation out of order".into());
            }
            Cow::Borrowed(&[][..])
        } else {
            let text = match crate::compile_trace::frame() {
                Some(id) => format!("[\"call\",{},{arguments},{id}]", quoted(name)),
                None => format!("[\"call\",{},{arguments}]", quoted(name)),
            };
            Cow::Owned(text.into_bytes())
        };
        let traced = crate::compile_trace::engine_enter();
        let result = self.exchange(session, frame);
        crate::compile_trace::engine_exit(traced, name);
        result
    }
    fn install(&self, session: u64, name: &str, index: usize, strings: bool) -> Result<(), String> {
        self.call(
            session,
            "install",
            &format!("[{},{index},{strings}]", quoted(name)),
        )
        .map(drop)
    }
    fn close(&self, _: u64) {}
}
impl HostEvaluator {
    fn callback(&self, request: &Json) -> Result<String, EvalError> {
        let tag = string(request.at(0))?;
        let index = request.at(1).id()? as usize;
        let bindings = &self.0.application;
        match tag.as_str() {
            "string" | "unit" => {
                let value = serve(
                    self.0.generation,
                    index,
                    tag == "string",
                    &string(request.at(2))?,
                )
                .map_err(EvalError)?;
                Ok(quoted(&value))
            }
            "callback" => {
                let callback = bindings
                    .callbacks
                    .borrow()
                    .get(index)
                    .cloned()
                    .ok_or_else(|| error("unknown callback"))?;
                let argument = String::from_utf16(request.at(2).text()?)
                    .map_err(|_| error("invalid Unicode in callback argument"))?;
                let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    callback(self.control(), argument)
                }))
                .unwrap_or_else(|_| Err(error("host string callback panicked")));
                if let Err(e) = &answer {
                    self.0.remember_error(e);
                    self.control().invalidate();
                }
                answer.map(|answer| quoted(&answer))
            }
            "expand" => {
                let expansion = bindings
                    .expansion
                    .borrow()
                    .clone()
                    .ok_or_else(|| error("macroexpansion service is unavailable"))?;
                let data = self.0.bridge.borrow_mut().decode(
                    request.at(2),
                    &self.control(),
                    expansion.limits,
                    false,
                )?;
                let input = Form::from_bridge_expansion(
                    data,
                    &expansion.call,
                    expansion.origin,
                    &self.0.bridge.borrow().forms,
                );
                let form = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    (expansion.expand)(self.control(), input, index != 0)
                }))
                .unwrap_or_else(|_| {
                    self.control().invalidate();
                    Err(error("compiler macro service panicked"))
                })?;
                Ok(self.import_form(&form, expansion.limits)?.index.to_string())
            }
            "input" => {
                let input = bindings
                    .inputs
                    .borrow()
                    .get(index)
                    .cloned()
                    .ok_or_else(|| error("unknown input provider"))?;
                let chunk = input(self.control())?;
                if chunk.as_deref() == Some("") {
                    return Err(error("input provider returned an empty chunk"));
                }
                Ok(chunk
                    .as_deref()
                    .map(quoted)
                    .unwrap_or_else(|| "null".into()))
            }
            "host" => {
                let (name, arity, callback) = bindings
                    .functions
                    .borrow()
                    .get(index)
                    .cloned()
                    .ok_or_else(|| error("unknown host function"))?;
                let args = request
                    .at(2)
                    .items()?
                    .iter()
                    .map(|id| id.id().map(|i| self.value_id(i)))
                    .collect::<Result<Vec<_>, _>>()?;
                if !arity.accepts(args.len()) {
                    return Err(EvalError(format!("{name}: invalid arity {}", args.len())));
                }
                let scope = HostCall::new(self);
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    callback(&scope, &args)
                }))
                .unwrap_or_else(|_| {
                    self.control().invalidate();
                    Err(EvalError(format!("{name}: host callback panicked")))
                })
                .and_then(|id| self.check(id));
                let owned = scope.into_owned();
                if outcome.is_ok() {
                    // The JS callback wrapper releases these temporary roots.
                    let mut handles = self.0.handles.borrow_mut();
                    for id in &owned {
                        handles.remove(&id.index);
                    }
                }
                match outcome {
                    Ok(index) => Ok(format!(
                        "[{}]",
                        std::iter::once(index)
                            .chain(owned.into_iter().map(|id| id.index))
                            .map(|id| id.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    )),
                    Err(error) => {
                        for id in owned {
                            let _ = self.release(id);
                        }
                        Err(error)
                    }
                }
            }
            _ => Err(error("invalid BBP callback")),
        }
    }
    pub fn new(options: EvaluatorOptions) -> Result<Self, EvalError> {
        let control = ExecutionControl::new(&options)?;
        Self::open(
            Rc::new(Bbp::start(&options, control.clone())?),
            control,
            false,
        )
    }
    pub(crate) fn new_for_build(
        options: EvaluatorOptions,
        build: &BuildResources,
        main: bool,
    ) -> Result<Self, EvalError> {
        let (control, share) = if main && build.isolates == 1 {
            (build.control.clone(), None)
        } else {
            let control = ExecutionControl::linked(
                &options,
                if main { &build.control } else { &build.workers },
            )?;
            let base = if main {
                build.memory.main_base()
            } else {
                build.memory.base()
            };
            (
                control,
                Some(Share {
                    pool: build.memory.clone(),
                    base,
                    extra: Cell::new(0),
                }),
            )
        };
        Self::open(
            Rc::new(Bbp::start_with_share(&options, control.clone(), share)?),
            control,
            false,
        )
    }
    pub(crate) fn new_data_reader(
        options: EvaluatorOptions,
        parent: Option<&ExecutionControl>,
        interactive: bool,
    ) -> Result<Self, EvalError> {
        let control = ExecutionControl::for_data_reader(&options, parent, interactive)?;
        Self::open(
            Rc::new(Bbp::start(&options, control.clone())?),
            control,
            interactive,
        )
    }
    pub fn interactive(options: EvaluatorOptions) -> Result<Self, EvalError> {
        let control = ExecutionControl::new(&options)?;
        Self::interactive_with_control(options, control)
    }
    pub(crate) fn interactive_with_control(
        options: EvaluatorOptions,
        control: ExecutionControl,
    ) -> Result<Self, EvalError> {
        let child = Bbp::start(&options, control.clone())?;
        if child.embedded {
            // The native CLI child opens its embedded image independently.
            // Load core operations for analysis while the child starts.
            crate::core_operations::operations();
        }
        Self::interactive_with_host(Rc::new(child), control)
    }
    pub fn control(&self) -> ExecutionControl {
        self.0.control.clone()
    }
    pub fn evaluate(&self, program: &crate::Program) -> Result<ValueId, EvalError> {
        self.control().poll()?;
        self.evaluate_unit(&crate::emitter::emit_js_unit(program))
    }
    pub fn evaluate_unit(&self, source: &str) -> Result<ValueId, EvalError> {
        MacroEvaluator::evaluate_unit(self, source)
    }
    pub fn evaluate_js(&self, expression: &str) -> Result<ValueId, EvalError> {
        CompilerEvaluator::evaluate_js(self, expression)
    }
    pub fn call(&self, func: ValueId, args: &[ValueId]) -> Result<ValueId, EvalError> {
        MacroEvaluator::call(self, func, args)
    }
    pub fn release(&self, id: ValueId) -> Result<(), EvalError> {
        MacroEvaluator::release(self, id)
    }
    pub fn import_data(
        &self,
        data: &Datum,
        limits: ConversionLimits,
    ) -> Result<ValueId, EvalError> {
        MacroEvaluator::import_data(self, data, limits)
    }
    pub fn export_data(&self, id: ValueId, limits: ConversionLimits) -> Result<Datum, EvalError> {
        CompilerEvaluator::export_data(self, id, limits)
    }
    pub fn import_form(&self, form: &Form, limits: ConversionLimits) -> Result<ValueId, EvalError> {
        MacroEvaluator::import_form(self, form, limits)
    }
    pub fn export_form(
        &self,
        id: ValueId,
        call: &Form,
        origin: ExpansionOrigin,
        limits: ConversionLimits,
    ) -> Result<Form, EvalError> {
        MacroEvaluator::export_form(self, id, call, origin, limits)
    }
    fn service(&self, name: &str, args: &str) -> Result<Json, EvalError> {
        self.enter_recoverable(|| self.invoke_recoverable(name, args))
    }
    fn item(&self, name: &str, id: ValueId) -> Result<Json, EvalError> {
        self.service(name, &format!("[{}]", self.check(id)?))
    }
    pub fn print(&self, id: ValueId) -> Result<String, EvalError> {
        string(&self.item("print", id)?)
    }
    pub fn string(&self, id: ValueId) -> Result<String, EvalError> {
        string(&self.item("string", id)?)
    }
    pub fn number(&self, id: ValueId) -> Result<f64, EvalError> {
        match self.item("number", id)? {
            Json::Number(x) => Ok(x),
            _ => Err(error("Expected Number")),
        }
    }
    pub fn memory_usage_bytes(&self) -> i64 {
        self.0.application.bytes.get()
    }
    pub fn collect_garbage(&self) {
        let _ = self.service("collect", "[]");
    }
    #[doc(hidden)]
    pub fn object_memory_usage_bytes(&self) -> i64 {
        self.service("objectBytes", "[]")
            .and_then(|v| v.id())
            .map(|n| n as i64)
            .unwrap_or_else(|_| self.memory_usage_bytes())
    }
    #[doc(hidden)]
    pub fn begin_operation(&self, options: &EvaluatorOptions) -> Result<(), EvalError> {
        self.control().begin(options)
    }
    pub fn value_roots(&self) -> Result<usize, EvalError> {
        CompilerEvaluator::value_roots(self)
    }
    pub fn install_gc_callback(&self, name: &str) -> Result<(), EvalError> {
        self.service("installGC", &format!("[{}]", quoted(name)))
            .map(drop)
    }
    pub fn install_callback(
        &self,
        name: &str,
        callback: impl Fn(ExecutionControl, String) -> Result<String, EvalError> + 'static,
    ) -> Result<(), EvalError> {
        let id = self.0.application.callbacks.borrow().len();
        self.0
            .application
            .callbacks
            .borrow_mut()
            .push(Rc::new(callback));
        self.service("installCallback", &format!("[{},{id}]", quoted(name)))
            .map(drop)
    }
    pub fn install_form_services(
        &self,
        call: Form,
        origin: ExpansionOrigin,
        limits: ConversionLimits,
        service: impl Fn(ExecutionControl, Form, bool) -> Result<Form, EvalError> + 'static,
    ) -> Result<(), EvalError> {
        self.service(
            "installExpansion",
            &format!("[{},{}]", limits.nodes, limits.depth),
        )?;
        self.0.application.expansion.replace(Some(Expansion {
            call,
            origin,
            limits,
            expand: Rc::new(service),
        }));
        Ok(())
    }
    pub fn input_provider(
        &self,
        name: &str,
        provider: impl Fn(ExecutionControl) -> Result<Option<String>, EvalError> + 'static,
    ) -> Result<ValueId, EvalError> {
        crate::evaluator::SessionEvaluator::input_provider(self, name, Rc::new(provider))
    }
}

impl crate::evaluator::HostScope for HostEvaluator {
    fn control(&self) -> ExecutionControl {
        self.control()
    }
    fn check(&self, id: ValueId) -> Result<u64, EvalError> {
        self.check(id)
    }
    fn number(&self, id: ValueId) -> Result<f64, EvalError> {
        self.number(id)
    }
    fn string(&self, id: ValueId) -> Result<String, EvalError> {
        self.string(id)
    }
    fn print(&self, id: ValueId) -> Result<String, EvalError> {
        self.print(id)
    }
    fn data(&self, id: ValueId) -> Result<Datum, EvalError> {
        self.export_data(id, ConversionLimits::default())
    }
    fn value(&self, d: &Datum) -> Result<ValueId, EvalError> {
        self.import_data(d, ConversionLimits::default())
    }
    fn invoke(&self, function: ValueId, args: &[ValueId]) -> Result<ValueId, EvalError> {
        self.call(function, args)
    }
    fn release(&self, id: ValueId) -> Result<(), EvalError> {
        self.release(id)
    }
    fn unit(&self, source: &str) -> Result<ValueId, EvalError> {
        self.evaluate_unit(source)
    }
}
impl crate::evaluator::SessionEvaluator for HostEvaluator {
    fn control(&self) -> ExecutionControl {
        self.control()
    }
    fn evaluate_unit(&self, source: &str) -> Result<ValueId, EvalError> {
        self.evaluate_unit(source)
    }
    fn call(&self, function: ValueId, args: &[ValueId]) -> Result<ValueId, EvalError> {
        self.call(function, args)
    }
    fn number(&self, id: ValueId) -> Result<f64, EvalError> {
        self.number(id)
    }
    fn string(&self, id: ValueId) -> Result<String, EvalError> {
        self.string(id)
    }
    fn print(&self, id: ValueId) -> Result<String, EvalError> {
        self.print(id)
    }
    fn release(&self, id: ValueId) -> Result<(), EvalError> {
        self.release(id)
    }
    fn import_data(&self, d: &Datum, limits: ConversionLimits) -> Result<ValueId, EvalError> {
        self.import_data(d, limits)
    }
    fn export_data(&self, id: ValueId, limits: ConversionLimits) -> Result<Datum, EvalError> {
        self.export_data(id, limits)
    }
    fn validate(&self, id: ValueId) -> Result<(), EvalError> {
        self.item("validate", id).map(drop)
    }
    fn bind(&self, name: &str, id: ValueId, core: bool) -> Result<(), EvalError> {
        self.service(
            if core { "coreBinding" } else { "bind" },
            &format!("[{},{}]", quoted(name), self.check(id)?),
        )
        .map(drop)
    }
    fn bind_core_data(&self, settings: &[(&str, Datum)]) -> Result<(), EvalError> {
        self.enter(|| {
            let limits = ConversionLimits::default();
            let state = &self.0;
            let mut args = format!("[{},{},[", limits.nodes, limits.depth);
            for (i, (name, data)) in settings.iter().enumerate() {
                if i != 0 {
                    args.push(',');
                }
                let _ = write!(args, "[{},", quoted(name));
                state
                    .bridge
                    .borrow_mut()
                    .encode(&mut args, data, &state.control, limits)?;
                args.push(']');
            }
            args.push_str("]]");
            let reply = self.invoke("coreBindings", &args)?;
            let snapshots = reply.items()?;
            if snapshots.len() != settings.len() {
                return Err(error("invalid core binding snapshots"));
            }
            for snapshot in snapshots {
                state
                    .bridge
                    .borrow_mut()
                    .decode(snapshot, &state.control, limits, true)?;
            }
            Ok(())
        })
    }
    fn lookup(&self, name: &str, core: bool) -> Result<ValueId, EvalError> {
        let id = self
            .service(
                if core { "coreLookup" } else { "lookup" },
                &format!("[{}]", quoted(name)),
            )?
            .id()?;
        Ok(self.value(id))
    }
    fn error_data(&self) -> Option<Datum> {
        let id = self.value(self.service("errorData", "[]").ok()?.id().ok()?);
        let result = self.export_data(id, ConversionLimits::default());
        let _ = self.release(id);
        result.ok().filter(|v| !matches!(v.kind(), D::Nil))
    }
    fn last_exception(&self) -> Result<ValueId, EvalError> {
        Ok(self.value(self.service("lastError", "[]")?.id()?))
    }
    fn run_jobs(&self, keep: bool) -> Result<(), EvalError> {
        self.service("runJobs", &format!("[{keep}]")).map(drop)
    }
    fn unhandled_rejections(&self, limit: u32, raise: bool) -> Result<Vec<String>, EvalError> {
        self.service("takeRejections", &format!("[{limit},{raise}]"))?
            .items()?
            .iter()
            .map(string)
            .collect()
    }
    fn input_provider(&self, name: &str, provider: Input) -> Result<ValueId, EvalError> {
        let index = self.0.application.inputs.borrow().len();
        self.0.application.inputs.borrow_mut().push(provider);
        Ok(self.value(
            self.service("inputProvider", &format!("[{},{index}]", quoted(name)))?
                .id()?,
        ))
    }
    fn input_window(&self, more: bool) -> Result<(String, usize, bool, usize), EvalError> {
        let w = self.service("inputWindow", &format!("[{more}]"))?;
        Ok((
            string(w.at(0))?,
            w.at(1).id()? as usize,
            matches!(w.at(2), Json::Boolean(true)),
            w.at(3).id()? as usize,
        ))
    }
    fn input_action(&self, action: &str, units: usize) -> Result<(), EvalError> {
        self.service(action, &format!("[{units}]")).map(drop)
    }
    fn install_host_function(
        &self,
        name: &str,
        arity: HostArity,
        callback: HostCallback,
    ) -> Result<ValueId, EvalError> {
        let index = self.0.application.functions.borrow().len();
        self.0
            .application
            .functions
            .borrow_mut()
            .push((name.to_owned(), arity, callback));
        Ok(self.value(self.service("hostFunction", &format!("[{index}]"))?.id()?))
    }
    fn memory_usage_bytes(&self) -> i64 {
        self.memory_usage_bytes()
    }
}
