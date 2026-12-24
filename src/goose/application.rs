//! Native transport for the same data and value services used by ScriptHost.
//! The child owns the entire application heap. Only service requests, opaque
//! value IDs, ABI 5 descriptors and bounded, opaque project images cross
//! the pipes. Goose alone interprets and validates the image contents.
use super::*;
use crate::{
    compiler_evaluator::ProjectHits,
    eval_session::{HostCallback, Input},
    evaluator::{BuildResources, HostArity, HostCall, MemoryPool},
};
use std::{
    cell::Cell,
    io::{BufRead, BufReader, BufWriter, Read, Write},
    process::{Child, ChildStdin, Stdio},
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

#[cfg(unix)]
use std::os::{fd::OwnedFd, unix::net::UnixStream};

// The parent and child may nest RPCs arbitrarily during macro callbacks.
// Poll the operation control on an idle pipe *inside* a read. This keeps
// partially received UTF-8, headers and large payloads in the same reader.
// Unix does not need a second thread or a channel hop on each response.
#[cfg(unix)]
struct Replies {
    input: UnixStream,
    control: ExecutionControl,
    project: bool,
}

#[cfg(unix)]
impl Read for Replies {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        use std::io::ErrorKind;
        loop {
            // A long image can keep arriving without any idle timeout.
            if self.project {
                self.control.poll().map_err(std::io::Error::other)?;
            }
            match self.input.read(bytes) {
                Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => {
                    self.control.poll().map_err(std::io::Error::other)?;
                    crate::compilation_session::poll_earlier_units(&self.control, true)
                        .map_err(std::io::Error::other)?;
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
    // Installed only by new_for_build, never by a public ScriptHost.
    native: std::cell::OnceCell<Weak<Bbp>>,
    callbacks: RefCell<Vec<Callback>>,
    expansion: RefCell<Option<Expansion>>,
    functions: RefCell<Vec<(String, HostArity, HostCallback)>>,
    inputs: RefCell<Vec<Input>>,
    bytes: Cell<i64>,
    pub(super) headroom: Cell<usize>,
    pub(super) builtin_registry: Cell<bool>,
    pub(super) namespace_probe: RefCell<Option<(usize, crate::compiler_evaluator::NamespaceProbe)>>,
    readers: RefCell<ReaderDictionary>,
    project_usage: std::cell::OnceCell<(Vec<usize>, Arc<ProjectHits>)>,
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
    fn probe_index(&self) -> Option<usize> {
        self.namespace_probe.borrow().as_ref().map(|p| p.0)
    }

    pub(super) fn set_project_usage(&self, keys: &[usize], hits: Arc<ProjectHits>) {
        assert!(self.project_usage.set((keys.to_vec(), hits)).is_ok());
    }
    pub(super) fn prepared(&self) {
        if let Some(host) = self.native.get().and_then(Weak::upgrade) {
            host.stage.set(
                if host.stage.get() == Stage::Setup && host.registry.get() && host.idle() {
                    Stage::Fresh
                } else {
                    Stage::Disabled
                },
            );
        }
    }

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
const RESTORE: &[u8] = b"RESTORE";
const MAX_PROJECT: usize = MAX_FRAME - RESTORE.len();
const IMAGE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bbp-services.gsp"));

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Setup,
    Fresh,
    Prefix,
    Active,
    Disabled,
}

/// The reader owns the allocation while receiving FORK. The reservation
/// follows the bytes even if a non-Unix reader outlives a cancelled call.
struct Transfer {
    data: Vec<u8>,
    reservation: Reservation,
}
struct Reservation {
    pool: Arc<MemoryPool>,
    bytes: usize,
}
impl Drop for Reservation {
    fn drop(&mut self) {
        self.pool.return_image(self.bytes);
    }
}
impl Transfer {
    fn reserve(pool: &Arc<MemoryPool>, cap: usize) -> Option<Self> {
        let bytes = pool.reserve_image(cap.min(MAX_PROJECT));
        (bytes != 0).then(|| Self {
            data: Vec::new(),
            reservation: Reservation {
                pool: pool.clone(),
                bytes,
            },
        })
    }
    fn receive(&mut self, input: &mut impl Read, len: usize) -> Option<()> {
        if len == 0 || len > self.reservation.bytes || !self.data.is_empty() {
            return None;
        }
        self.data.try_reserve_exact(len).ok()?;
        self.data.resize(len, 0);
        input.read_exact(&mut self.data).ok()?;
        self.reservation
            .pool
            .return_image(self.reservation.bytes - len);
        self.reservation.bytes = len;
        Some(())
    }
}

/// Compare the ordered setup calls, including the registry's position
/// among installs, their indices and kinds, and the compiler preludes.
/// The receiving evaluator keeps its own callbacks and generation.
pub(crate) struct ProjectImage {
    setup: Vec<(String, String)>,
    embedded: bool,
    limits: (usize, usize),
    probe: Option<usize>,
    extensions: crate::evaluator::EnvironmentExtensions,
    transfer: Transfer,
}
impl ProjectImage {
    pub(crate) fn len(&self) -> usize {
        self.transfer.data.len()
    }
}

struct Reply {
    tag: String,
    text: String,
    bytes: i64,
    image: Option<Box<Transfer>>,
}
fn reply_header(line: &str) -> Option<(String, usize, i64)> {
    if !line.ends_with('\n') {
        return None;
    }
    let mut fields = line.split_ascii_whitespace();
    let tag = fields.next()?.to_owned();
    let len: usize = fields.next()?.parse().ok()?;
    let bytes: i64 = fields.next()?.parse().ok()?;
    if len > MAX_FRAME || fields.next().is_some() {
        return None;
    }
    Some((tag, len, bytes))
}
fn read_reply(reader: &mut impl BufRead, transfer: &Mutex<Option<Transfer>>) -> Option<Reply> {
    // Borrow a complete header directly. If the text also fits, validate
    // it in place and copy once. Never wait for more than this reply.
    const HEADER: usize = 128;
    let buf = loop {
        match reader.fill_buf() {
            Ok([]) => return None,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            other => break other.ok()?,
        }
    };
    let (tag, len, bytes) = if let Some(end) = buf.iter().take(HEADER).position(|&b| b == b'\n') {
        let start = end + 1;
        let header = std::str::from_utf8(&buf[..start])
            .ok()
            .and_then(reply_header);
        let Some((tag, len, bytes)) = header else {
            reader.consume(start);
            return None;
        };
        if tag != "FORK" && len <= buf.len() - start {
            let text = std::str::from_utf8(&buf[start..start + len]).map(str::to_owned);
            reader.consume(start + len);
            return Some(Reply {
                tag,
                text: text.ok()?,
                bytes,
                image: None,
            });
        }
        reader.consume(start);
        (tag, len, bytes)
    } else {
        let mut line = String::new();
        reader
            .by_ref()
            .take(HEADER as u64)
            .read_line(&mut line)
            .ok()?;
        reply_header(&line)?
    };
    if tag == "FORK" {
        // Cancellation must be able to clear the slot while the non-Unix
        // reader is blocked. The reader now owns the reservation until it
        // either drops it or delivers it with this particular reply.
        let mut image = transfer.lock().ok()?.take()?;
        image.receive(reader, len)?;
        return Some(Reply {
            tag,
            text: String::new(),
            bytes,
            image: Some(Box::new(image)),
        });
    }
    let mut raw = vec![0; len];
    reader.read_exact(&mut raw).ok()?;
    Some(Reply {
        tag,
        text: String::from_utf8(raw).ok()?,
        bytes,
        image: None,
    })
}
// Each full compiler realm starts with its reserved share. The worker
// requests more only after a collection, and releases that loan with the
// process. A worker with a large temporary loan retires between units.
struct Share {
    pool: Arc<MemoryPool>,
    base: usize,
    lease: Option<crate::evaluator::WorkerLease>,
    extra: Cell<usize>,
}
impl Share {
    fn new(pool: &Arc<MemoryPool>, main: bool) -> Result<Self, EvalError> {
        Ok(Self {
            pool: pool.clone(),
            base: if main { pool.main_base() } else { pool.base() },
            lease: if main { None } else { pool.start_worker()? },
            extra: Cell::new(0),
        })
    }
    fn grant(&self) -> usize {
        self.base - self.lease.as_ref().map_or(0, |lease| lease.withheld()) + self.extra.get()
    }
    fn finish_setup(&self) -> Result<(), EvalError> {
        if let Some(lease) = &self.lease {
            lease.finish()?;
        }
        Ok(())
    }
    fn grow(&self, used: usize) -> usize {
        // A setup GROW cannot consume the transfer credit. Once ready,
        // the first normal GROW offers the entire prepaid base for free.
        let required = used.saturating_sub(self.grant());
        if required != 0 {
            let bytes = self.pool.take(required.max(4 << 20), required);
            self.extra.set(self.extra.get() + bytes);
        }
        self.grant()
    }
}
impl Drop for Share {
    fn drop(&mut self) {
        self.pool.give(self.extra.get());
    }
}
#[cfg(light_bbp_linked)]
mod inprocess {
    use std::ffi::{CString, c_char};
    use std::sync::{Mutex, OnceLock, mpsc};

    pub(super) const EMBEDDED_IMAGE: &[u8] =
        include_bytes!(concat!(env!("OUT_DIR"), "/bbp-services.img"));

    pub(super) const TAG_OK: i32 = 1;
    pub(super) const TAG_EXPORT: i32 = 2;
    pub(super) const TAG_ERROR: i32 = 3;
    pub(super) const TAG_HOST: i32 = 4;
    pub(super) const TAG_GROW: i32 = 5;
    pub(super) const TAG_MEMORY: i32 = 6;
    pub(super) const TAG_FAULT: i32 = 7;
    pub(super) const TAG_FORK: i32 = 8;
    pub(super) const TAG_REFUSE: i32 = 9;

    unsafe extern "C" {
        fn goose_init(argc: i32, argv: *mut *mut c_char);
        fn bbp_spawn_inprocess(channel: u64);
        pub(super) fn bbp_chan_create(
            image_ptr: *const u8,
            image_len: i64,
            memory_limit: i64,
            stack_limit: i64,
            share_grant: i64,
            wire_mode: i64,
        ) -> u64;
        pub(super) fn bbp_chan_release(handle: u64);
        pub(super) fn bbp_chan_cancel(handle: u64);
        pub(super) fn bbp_chan_close(handle: u64, wait_ms: i32, cancel_now: i32);
        pub(super) fn bbp_chan_post_req(
            handle: u64,
            p0: *const u8,
            n0: i64,
            p1: *const u8,
            n1: i64,
            p2: *const u8,
            n2: i64,
        ) -> i32;
        pub(super) fn bbp_chan_wait_rep(handle: u64, timeout_ms: i32) -> i32;
        pub(super) fn bbp_chan_read_rep(
            handle: u64,
            out_tag: *mut i32,
            out_used: *mut i64,
            out_data: *mut *const u8,
            out_len: *mut i64,
            out_drops: *mut *const u32,
            out_drop_len: *mut i64,
        );
        pub(super) fn bbp_chan_consume_rep(handle: u64);
        pub(super) fn bbp_chan_read_abort(
            handle: u64,
            out_aborted: *mut i32,
            out_data: *mut *const u8,
            out_len: *mut i64,
        );
    }

    pub(super) fn enabled() -> bool {
        !matches!(
            std::env::var("BBP_TRANSPORT").as_deref(),
            Ok("subprocess" | "subprocess-json" | "subprocess-bin")
        ) && std::env::var("BBP_SUBPROCESS").as_deref() != Ok("1")
    }

    fn launcher() -> &'static Mutex<mpsc::Sender<u64>> {
        static LAUNCHER: OnceLock<Mutex<mpsc::Sender<u64>>> = OnceLock::new();
        LAUNCHER.get_or_init(|| {
            let (tx, rx) = mpsc::channel::<u64>();
            std::thread::Builder::new()
                .name("bbp-goose-launcher".into())
                .stack_size(8 << 20)
                .spawn(move || {
                    let prog = CString::new("light-cljs").unwrap();
                    let mut argv = [prog.as_ptr().cast_mut(), std::ptr::null_mut()];
                    // SAFETY: Called once on this dedicated launcher thread before any
                    // Goose export. `prog` and `argv` stay alive for the process lifetime.
                    unsafe {
                        goose_init(1, argv.as_mut_ptr());
                    }
                    while let Ok(chan) = rx.recv() {
                        // SAFETY: Always invoked on goose_init's thread; spawns a
                        // contained worker thread and its 1-region reaper.
                        unsafe {
                            bbp_spawn_inprocess(chan);
                        }
                    }
                })
                .expect("spawn BBP Goose launcher thread");
            Mutex::new(tx)
        })
    }

    pub(super) fn spawn(chan: u64) -> Result<(), String> {
        launcher()
            .lock()
            .map_err(|_| "BBP launcher poisoned".to_owned())?
            .send(chan)
            .map_err(|_| "BBP launcher closed".to_owned())
    }

    pub(super) fn tag_name(code: i32) -> &'static str {
        match code {
            TAG_OK => "OK",
            TAG_EXPORT => "EXPORT",
            TAG_ERROR => "ERROR",
            TAG_HOST => "HOST",
            TAG_GROW => "GROW",
            TAG_MEMORY => "MEMORY",
            TAG_FAULT => "FAULT",
            TAG_FORK => "FORK",
            TAG_REFUSE => "REFUSE",
            _ => "FAULT",
        }
    }
}

enum Transport {
    #[cfg(light_bbp_linked)]
    InProcess { channel: u64 },
    Subprocess {
        process: RefCell<Child>,
        _live: crate::compile_stats::LiveChild,
        directory: std::path::PathBuf,
        writer: Option<RefCell<BufWriter<ChildStdin>>>,
        #[cfg(unix)]
        replies: RefCell<BufReader<Replies>>,
        #[cfg(not(unix))]
        replies: RefCell<Option<mpsc::Receiver<Reply>>>,
    },
}

struct Bbp {
    stage: Cell<Stage>,
    limits: (usize, usize),
    worker: bool,
    registry: Cell<bool>,
    setup: RefCell<Vec<(String, String)>>,
    // Normal nested calls share this borrow. A snapshot needs exclusivity.
    calls: RefCell<()>,
    transfer: Arc<Mutex<Option<Transfer>>>,
    // The child emits EXPORT only for a completed top-level call.
    // Nested calls still return through the suspended JS request loop.
    export_pending: Cell<bool>,
    embedded: bool,
    report_jit: bool,
    writer_capacity: usize,
    transport: Transport,
    control: ExecutionControl,
    share: Option<Share>,
}
impl Drop for Bbp {
    fn drop(&mut self) {
        let graceful = self.report_jit && !self.export_pending.get() && !std::thread::panicking();
        match &mut self.transport {
            #[cfg(light_bbp_linked)]
            Transport::InProcess { channel } => {
                let cancel_now = i32::from(!(graceful && self.control.can_wait_for_exit()));
                unsafe {
                    inprocess::bbp_chan_close(*channel, 250, cancel_now);
                    inprocess::bbp_chan_release(*channel);
                }
            }
            Transport::Subprocess {
                process,
                directory,
                writer,
                ..
            } => {
                close_application(
                    process.get_mut(),
                    writer.take().unwrap().into_inner(),
                    &self.control,
                    graceful,
                    Duration::from_millis(250),
                );
                let _ = std::fs::remove_dir_all(directory);
            }
        }
    }
}

// Only EOF lets the application run its deferred jit::close. Never send
// another request, service callbacks or flush a partial frame during Drop.
fn close_application(
    process: &mut Child,
    writer: BufWriter<ChildStdin>,
    control: &ExecutionControl,
    report: bool,
    limit: Duration,
) {
    let (stdin, pending) = writer.into_parts();
    if report && pending.is_ok_and(|bytes| bytes.is_empty()) && control.can_wait_for_exit() {
        drop(stdin);
        let started = std::time::Instant::now();
        loop {
            match process.try_wait() {
                Ok(Some(_)) => return, // already reaped
                Ok(None) if started.elapsed() < limit && control.can_wait_for_exit() => {
                    std::thread::sleep(Duration::from_millis(1));
                }
                _ => break,
            }
        }
    }
    let _ = process.kill();
    let _ = process.wait();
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

// One per call, including reentrant calls. Only long or escaped service
// names need heap storage. The compiler's argument buffer stays separate.
#[derive(Default)]
struct CallEnvelope {
    head: [u8; 32],
    tail: [u8; 12], // comma, up to ten u32 digits and closing bracket
    escaped: String,
}

fn call_frame<'a>(
    envelope: &'a mut CallEnvelope,
    name: &str,
    arguments: &'a str,
    trace: Option<u32>,
) -> [&'a [u8]; 3] {
    const PREFIX: &[u8] = b"[\"call\",\"";
    let end = PREFIX.len() + name.len();
    let head = if end + 2 <= envelope.head.len()
        && name
            .bytes()
            .all(|b| matches!(b, b' '..=b'~') && b != b'"' && b != b'\\')
    {
        let head = &mut envelope.head[..end + 2];
        head[..PREFIX.len()].copy_from_slice(PREFIX);
        head[PREFIX.len()..end].copy_from_slice(name.as_bytes());
        head[end..].copy_from_slice(b"\",");
        &head[..]
    } else {
        let head = &mut envelope.escaped;
        head.clear();
        head.reserve(name.len() + 24);
        head.push_str("[\"call\",");
        write_text(head, name.encode_utf16());
        head.push(',');
        head.as_bytes()
    };
    let tail = match trace {
        Some(id) => frame_bytes(&mut envelope.tail, format_args!(",{id}]")),
        None => b"]",
    };
    [head, arguments.as_bytes(), tail]
}

enum Outgoing<'a> {
    Parts(&'a [&'a [u8]]),
    Owned(Vec<u8>),
}

fn prepare_call<'a>(parts: &'a [&'a [u8]], capacity: usize) -> Outgoing<'a> {
    // Assemble large calls before engine timing and the final pre-send
    // poll. Leave errors to write_frame so cancellation still wins.
    let len: usize = parts.iter().map(|p| p.len()).sum();
    if len >= capacity && len <= MAX_FRAME {
        Outgoing::Owned(parts.concat())
    } else {
        Outgoing::Parts(parts)
    }
}

fn write_frame(writer: &mut BufWriter<impl Write>, frame: Outgoing<'_>) -> Result<(), String> {
    let parts = match &frame {
        Outgoing::Parts(parts) => *parts,
        Outgoing::Owned(bytes) => &[bytes.as_slice()][..],
    };
    let len: usize = parts.iter().map(|p| p.len()).sum();
    if len > MAX_FRAME {
        return Err("BBP session frame limit exceeded".into());
    }
    if len == 0 {
        return Ok(());
    }
    writeln!(writer, "{len}")
        .and_then(|_| parts.iter().try_for_each(|part| writer.write_all(part)))
        .and_then(|_| writer.flush())
        .map_err(|e| format!("BBP session write: {e}"))
}

impl Bbp {
    fn cancel_transport(&self) {
        match &self.transport {
            #[cfg(light_bbp_linked)]
            Transport::InProcess { channel } => unsafe {
                inprocess::bbp_chan_cancel(*channel);
            },
            Transport::Subprocess { process, .. } => {
                let _ = process.borrow_mut().kill();
            }
        }
    }

    fn send_frame(&self, frame: Outgoing<'_>) -> Result<(), String> {
        match &self.transport {
            #[cfg(light_bbp_linked)]
            Transport::InProcess { channel } => {
                let parts = match &frame {
                    Outgoing::Parts(parts) => *parts,
                    Outgoing::Owned(bytes) => &[bytes.as_slice()][..],
                };
                let len: usize = parts.iter().map(|p| p.len()).sum();
                if len > MAX_FRAME {
                    return Err("BBP session frame limit exceeded".into());
                }
                if len == 0 {
                    return Ok(());
                }
                let p0 = parts.first().copied().unwrap_or(&[]);
                let p1 = parts.get(1).copied().unwrap_or(&[]);
                let p2 = parts.get(2).copied().unwrap_or(&[]);
                debug_assert!(parts.len() <= 3);
                let ok = unsafe {
                    inprocess::bbp_chan_post_req(
                        *channel,
                        p0.as_ptr(),
                        p0.len() as i64,
                        p1.as_ptr(),
                        p1.len() as i64,
                        p2.as_ptr(),
                        p2.len() as i64,
                    )
                };
                if ok == 0 {
                    return Err("BBP session write: out of memory".into());
                }
                Ok(())
            }
            Transport::Subprocess { writer, .. } => write_frame(
                &mut writer
                    .as_ref()
                    .expect("writer taken only in Drop")
                    .borrow_mut(),
                frame,
            ),
        }
    }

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
        let report_jit = matches!(std::env::var("BBP_JIT").as_deref(), Ok("stats" | "verify"));
        #[cfg(light_bbp_linked)]
        if inprocess::enabled() {
            let mem = options.memory_limit.min(i64::MAX as usize) as i64;
            let stack = options.stack_limit.min(i64::MAX as usize) as i64;
            let share_grant = share
                .as_ref()
                .map_or(0, |s| s.grant().min(i64::MAX as usize) as i64);
            let channel = unsafe {
                inprocess::bbp_chan_create(
                    inprocess::EMBEDDED_IMAGE.as_ptr(),
                    inprocess::EMBEDDED_IMAGE.len() as i64,
                    mem,
                    stack,
                    share_grant,
                    0,
                )
            };
            if channel == 0 {
                return Err(EvalError("start BBP session: out of memory".into()));
            }
            if let Err(e) = inprocess::spawn(channel) {
                unsafe {
                    // Release both Rust and unspawned reaper references.
                    inprocess::bbp_chan_release(channel);
                    inprocess::bbp_chan_release(channel);
                }
                return Err(EvalError(format!("start BBP session: {e}")));
            }
            return Ok(Self {
                stage: Cell::new(Stage::Disabled),
                limits: (options.memory_limit, options.stack_limit),
                worker: false,
                registry: Cell::new(false),
                setup: RefCell::default(),
                calls: RefCell::default(),
                transfer: Arc::new(Mutex::new(None)),
                export_pending: Cell::new(false),
                embedded: true,
                report_jit,
                writer_capacity: usize::MAX,
                transport: Transport::InProcess { channel },
                control,
                share,
            });
        }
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
                project: false,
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
                command.env("BBP_SNAPSHOT_WIRE", "1");
                command.env_remove("BBP_SESSION_SHARE");
                if let Some(share) = &share {
                    command.env("BBP_SESSION_SHARE", share.grant().to_string());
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
        let writer = BufWriter::new(process.stdin.take().unwrap());
        #[cfg(not(unix))]
        let (tx, replies) = mpsc::sync_channel(1);
        #[cfg(not(unix))]
        let replies = RefCell::new(Some(replies));
        let transfer = Arc::new(Mutex::new(None));
        let host = Self {
            stage: Cell::new(Stage::Disabled),
            limits: (options.memory_limit, options.stack_limit),
            worker: false,
            registry: Cell::new(false),
            setup: RefCell::default(),
            calls: RefCell::default(),
            transfer: transfer.clone(),
            export_pending: Cell::new(false),
            embedded,
            report_jit,
            writer_capacity: writer.capacity(),
            transport: Transport::Subprocess {
                process: RefCell::new(process),
                _live: live,
                directory,
                writer: Some(RefCell::new(writer)),
                replies,
            },
            control,
            share,
        };
        #[cfg(not(unix))]
        std::thread::Builder::new()
            .name("bbp-session".into())
            .spawn(move || {
                while let Some(reply) = read_reply(&mut reader, &transfer) {
                    if tx.send(reply).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| EvalError(e.to_string()))?;
        Ok(host)
    }
    fn receive(&self, evaluator: &HostEvaluator, project: bool) -> Result<Reply, String> {
        #[cfg(light_bbp_linked)]
        if let Transport::InProcess { channel } = self.transport {
            loop {
                if project {
                    self.control.poll().map_err(|e| e.0)?;
                }
                match unsafe { inprocess::bbp_chan_wait_rep(channel, 2) } {
                    0 => {
                        if let Err(e) = self.control.poll().and_then(|()| {
                            crate::compilation_session::poll_earlier_units(&self.control, true)
                        }) {
                            unsafe {
                                inprocess::bbp_chan_cancel(channel);
                            }
                            return Err(e.0);
                        }
                    }
                    1 => {
                        let mut tag_code = 0i32;
                        let mut used = 0i64;
                        let mut data_ptr = std::ptr::null();
                        let mut data_len = 0i64;
                        let mut drop_ptr = std::ptr::null();
                        let mut drop_len = 0i64;
                        unsafe {
                            inprocess::bbp_chan_read_rep(
                                channel,
                                &mut tag_code,
                                &mut used,
                                &mut data_ptr,
                                &mut data_len,
                                &mut drop_ptr,
                                &mut drop_len,
                            );
                        }
                        if drop_len > 0 {
                            self.control.poll().map_err(|e| e.0)?;
                            let drops =
                                unsafe { std::slice::from_raw_parts(drop_ptr, drop_len as usize) };
                            let mut bridge = evaluator.0.bridge.borrow_mut();
                            for &id in drops {
                                if id == 0 || id > bridge.next_token {
                                    unsafe { inprocess::bbp_chan_consume_rep(channel) };
                                    return Err("invalid BBP token range".into());
                                }
                                if bridge.borrowed.remove(&id).is_none() {
                                    unsafe { inprocess::bbp_chan_consume_rep(channel) };
                                    return Err("missing BBP token".into());
                                }
                            }
                        }
                        let raw = if data_len > 0 {
                            unsafe { std::slice::from_raw_parts(data_ptr, data_len as usize) }
                        } else {
                            &[]
                        };
                        let reply = if tag_code == inprocess::TAG_FORK {
                            let mut image =
                                self.transfer.lock().ok().and_then(|mut slot| slot.take());
                            let ok = image
                                .as_mut()
                                .and_then(|img| {
                                    let mut slice = raw;
                                    img.receive(&mut slice, raw.len())
                                })
                                .is_some();
                            unsafe { inprocess::bbp_chan_consume_rep(channel) };
                            if !ok {
                                return Err("invalid BBP project image".into());
                            }
                            Reply {
                                tag: "FORK".to_owned(),
                                text: String::new(),
                                bytes: used,
                                image: image.map(Box::new),
                            }
                        } else {
                            let text = std::str::from_utf8(raw).map(str::to_owned);
                            unsafe { inprocess::bbp_chan_consume_rep(channel) };
                            let text = text.map_err(|_| "invalid BBP reply UTF-8".to_owned())?;
                            Reply {
                                tag: inprocess::tag_name(tag_code).to_owned(),
                                text,
                                bytes: used,
                                image: None,
                            }
                        };
                        if !self.worker
                            && let Err(error) =
                                crate::compilation_session::poll_earlier_units(&self.control, false)
                        {
                            unsafe { inprocess::bbp_chan_cancel(channel) };
                            return Err(error.0);
                        }
                        if reply.bytes > 0 {
                            evaluator.0.application.bytes.set(reply.bytes);
                        }
                        return Ok(reply);
                    }
                    _ => {
                        let mut aborted = 0i32;
                        let mut msg_ptr = std::ptr::null();
                        let mut msg_len = 0i64;
                        unsafe {
                            inprocess::bbp_chan_read_abort(
                                channel,
                                &mut aborted,
                                &mut msg_ptr,
                                &mut msg_len,
                            );
                        }
                        if aborted != 0 {
                            let reason = if msg_len > 0 {
                                let bytes = unsafe {
                                    std::slice::from_raw_parts(msg_ptr, msg_len as usize)
                                };
                                String::from_utf8_lossy(bytes).into_owned()
                            } else {
                                "BBP worker aborted".to_owned()
                            };
                            evaluator.0.remember_error(&EvalError(reason.clone()));
                            self.control.invalidate();
                            return Err(reason);
                        }
                        if let Err(error) = self.control.poll() {
                            return Err(error.0);
                        }
                        self.control.invalidate();
                        return Err("BBP session ended unexpectedly".to_owned());
                    }
                }
            }
        }
        let Transport::Subprocess {
            process, replies, ..
        } = &self.transport
        else {
            unreachable!()
        };
        #[cfg(not(unix))]
        let channel = replies.borrow();
        #[cfg(not(unix))]
        let replies = channel.as_ref().ok_or("closed BBP session")?;
        let reply = loop {
            #[cfg(unix)]
            let reply = {
                let mut reader = replies.borrow_mut();
                reader.get_mut().project = project;
                let res = read_reply(&mut *reader, &self.transfer);
                reader.get_mut().project = false;
                res.ok_or_else(|| {
                    let _ = process.borrow_mut().kill();
                    if let Err(error) = self.control.poll() {
                        return error.0;
                    }
                    self.control.invalidate();
                    "BBP session ended unexpectedly".to_owned()
                })?
            };
            #[cfg(not(unix))]
            let reply = loop {
                match replies.recv_timeout(Duration::from_millis(5)) {
                    Ok(reply) => break reply,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if let Err(e) = self.control.poll().and_then(|()| {
                            crate::compilation_session::poll_earlier_units(&self.control, true)
                        }) {
                            let _ = process.borrow_mut().kill();
                            return Err(e.0);
                        }
                    }
                    Err(_) => {
                        self.control.poll().map_err(|e| e.0)?;
                        self.control.invalidate();
                        return Err("BBP session ended unexpectedly".into());
                    }
                }
            };
            if !self.worker
                && let Err(error) =
                    crate::compilation_session::poll_earlier_units(&self.control, false)
            {
                let _ = process.borrow_mut().kill();
                return Err(error.0);
            }
            if reply.tag != "DROP" {
                break reply;
            }
            self.control.poll().map_err(|e| e.0)?;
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
        Ok(reply)
    }
    fn idle(&self) -> bool {
        !self.export_pending.get() && self.calls.try_borrow_mut().is_ok()
    }

    // A large RESTORE can block on a full stdin pipe before the ordinary
    // response timeout applies. Watch only this write and join before
    // returning. No extra copy of the payload or detached write remains.
    fn write_project(&self, prefix: &[u8], payload: &[u8]) -> std::io::Result<()> {
        match &self.transport {
            #[cfg(light_bbp_linked)]
            Transport::InProcess { channel } => {
                if prefix.len() + payload.len() > MAX_FRAME {
                    return Err(std::io::Error::other("BBP project frame limit exceeded"));
                }
                let ok = unsafe {
                    inprocess::bbp_chan_post_req(
                        *channel,
                        prefix.as_ptr(),
                        prefix.len() as i64,
                        payload.as_ptr(),
                        payload.len() as i64,
                        std::ptr::null(),
                        0,
                    )
                };
                if ok == 0 {
                    return Err(std::io::Error::other("BBP project write: out of memory"));
                }
                Ok(())
            }
            Transport::Subprocess {
                process, writer, ..
            } => {
                let mut writer = writer
                    .as_ref()
                    .expect("writer taken only in Drop")
                    .borrow_mut();
                let mut write_frame = || {
                    writeln!(writer, "{}", prefix.len() + payload.len())?;
                    writer.write_all(prefix)?;
                    writer.write_all(payload)?;
                    writer.flush()
                };
                let mut process = process.borrow_mut();
                let child = &mut *process;
                let control = &self.control;
                std::thread::scope(|scope| {
                    let (done, wait) = mpsc::channel::<()>();
                    std::thread::Builder::new()
                        .name("bbp-project-write".into())
                        .spawn_scoped(scope, move || {
                            while let Err(mpsc::RecvTimeoutError::Timeout) =
                                wait.recv_timeout(Duration::from_millis(5))
                            {
                                if control.poll().is_err() {
                                    let _ = child.kill();
                                    break;
                                }
                            }
                        })?;
                    let result = write_frame();
                    drop(done);
                    result
                })
            }
        }
    }

    // This control protocol has no callback, expansion, export or growth
    // continuation. A malformed reply cannot resume normal service.
    fn project_exchange(
        &self,
        evaluator: &HostEvaluator,
        prefix: &[u8],
        payload: &[u8],
    ) -> Result<Reply, EvalError> {
        let _exclusive = self
            .calls
            .try_borrow_mut()
            .map_err(|_| error("nested BBP project transfer"))?;
        self.stage.set(Stage::Active);
        let result = evaluator.enter(|| {
            self.write_project(prefix, payload)
                .map_err(|e| EvalError(format!("BBP project write: {e}")))?;
            let reply = self.receive(evaluator, true).map_err(EvalError)?;
            let share = self
                .share
                .as_ref()
                .ok_or_else(|| error("BBP project without a memory share"))?;
            match reply.tag.as_str() {
                "FAULT" => return Err(EvalError(reply.text)),
                "MEMORY" => {
                    self.control.memory_exhausted();
                    return Err(self.control.check().expect_err("terminal memory error"));
                }
                "REFUSE" if prefix != RESTORE => {}
                "FORK" if prefix != RESTORE => {}
                "OK" if prefix == RESTORE && reply.text == "null" => {}
                _ => return Err(error("unexpected BBP project response")),
            }
            if reply.bytes <= 0 || reply.bytes as u64 > share.grant() as u64 {
                return Err(error("invalid BBP project memory charge"));
            }
            Ok(reply)
        });
        if result.is_err() {
            self.cancel_transport();
            // Drop a queued image or disconnect an in-flight delivery
            // immediately, even if the invalid evaluator is retained.
            #[cfg(not(unix))]
            if let Transport::Subprocess { replies, .. } = &self.transport {
                replies.take();
            }
        }
        result
    }

    // Do not hold either pipe's borrow across a callback. A callback may
    // itself invoke the child, then reply to the still-suspended operation.
    fn exchange(&self, generation: u64, mut frame: Outgoing<'_>) -> Result<String, String> {
        let _call = self.calls.borrow();
        if matches!(self.stage.get(), Stage::Fresh | Stage::Prefix) {
            self.stage.set(Stage::Active);
        }
        let evaluator = session(generation).map_err(|e| e.0)?;
        loop {
            self.control.poll().map_err(|e| e.0)?;
            self.send_frame(frame)?;
            let reply = self.receive(&evaluator, false)?;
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
                    frame = Outgoing::Owned(granted.to_string().into_bytes());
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
                // Equal setup calls can still observe different host
                // answers. Finish the callback normally, but never copy
                // that result or overwrite a realm that observed one.
                "HOST" => self.stage.set(Stage::Disabled),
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
            let response = match evaluator.callback(&request) {
                Ok(data) => format!("[\"ok\",{data}]"),
                Err(e) => format!("[\"error\",{}]", quoted(&e.0)),
            };
            frame = Outgoing::Owned(response.into_bytes());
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
        let image = if self.embedded { &[][..] } else { IMAGE };
        self.exchange(session, Outgoing::Parts(&[image])).map(drop)
    }
    fn call(&self, session: u64, name: &str, arguments: &str) -> Result<String, String> {
        // The bridge check runs in the child at the end of this call. A
        // nested compiler entry can change frames before the next request.
        let mut envelope = CallEnvelope::default();
        let frame = if self.export_pending.replace(false) {
            if name != "exportForm" {
                self.control.invalidate();
                return Err("BBP export continuation out of order".into());
            }
            [&[][..]; 3]
        } else {
            call_frame(
                &mut envelope,
                name,
                arguments,
                crate::compile_trace::frame(),
            )
        };
        let outgoing = prepare_call(&frame, self.writer_capacity);
        let traced = crate::compile_trace::engine_enter();
        // A shared prefix has just three decimal counters and its tag.
        // Never reparse a speculative source batch as setup metadata.
        let first_sync = self.stage.get() == Stage::Fresh
            && !self.worker
            && name == "syncCatalog"
            && arguments.len() <= 96;
        let result = self.exchange(session, outgoing);
        if first_sync
            && result.is_ok()
            && self.stage.get() == Stage::Active
            && self.idle()
            && let Ok(args) = Json::parse(arguments)
            && let Ok([Json::String(tag), Json::String(through)]) = args.at(2).items()
            && tag.iter().copied().eq("\0shared".encode_utf16())
            && !through.is_empty()
            && through
                .iter()
                .all(|&c| (u16::from(b'0')..=u16::from(b'9')).contains(&c))
        {
            self.stage.set(Stage::Prefix);
        }
        match self.stage.get() {
            Stage::Disabled => {}
            Stage::Setup
                if result.is_ok()
                    && self.idle()
                    && matches!(name, "install" | "evaluate" | "release" | "installRegistry")
                    && (name != "installRegistry" || !self.registry.replace(true)) =>
            {
                self.setup
                    .borrow_mut()
                    .push((name.to_owned(), arguments.to_owned()));
            }
            // Small reader registrations bypass the slot dictionary, but
            // still change the JS reader. GC installs also have no Rust ID.
            Stage::Setup => self.stage.set(Stage::Disabled),
            _ if matches!(
                name,
                "install" | "installRegistry" | "registerReaderRows" | "installGC"
            ) =>
            {
                self.stage.set(Stage::Disabled);
            }
            _ => {}
        }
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
    pub(super) fn clean_project_boundary(&self) -> bool {
        self.project_host().is_some_and(|host| {
            host.stage.get() == Stage::Fresh && self.0.bridge.borrow().next_token == 0
        })
    }

    // Exactly the compiler setup, optionally followed by one pure shared
    // cursor sync. A nested request, registration, job or other JS entry
    // permanently rules this donor out, even if it left no handles.
    pub(super) fn clean_macro_boundary(&self) -> bool {
        self.project_host().is_some_and(|host| {
            !host.worker
                && matches!(host.stage.get(), Stage::Fresh | Stage::Prefix)
                && self.0.bridge.borrow().next_token == 0
        })
    }

    pub(super) fn evaluate_project_macro(
        &self,
        key: usize,
        source: &str,
    ) -> Result<ValueId, EvalError> {
        let Some((keys, hits)) = self.0.application.project_usage.get() else {
            return self.evaluate_unit(source);
        };
        if !keys.contains(&key) {
            return self.evaluate_unit(source);
        }
        use std::fmt::Write as _;
        let mut args = String::from("[");
        write_text(&mut args, source.encode_utf16());
        write!(args, ",\"{key}\"]").unwrap();
        let id = self.enter_recoverable(|| {
            let reply = self.invoke_recoverable("evaluate", &args)?;
            let id = reply.at(0).id().map_err(HostFailure::Fatal)?;
            match reply.at(1).id().map_err(HostFailure::Fatal)? {
                1 => {
                    hits.macros
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
                0 => {}
                _ => return Err(HostFailure::Fatal(error("bad project macro reply"))),
            }
            Ok(id)
        })?;
        Ok(self.value(id))
    }

    pub(super) fn finish_project_setup(&self) -> Result<(), EvalError> {
        if let Some(host) = self.0.application.native.get().and_then(Weak::upgrade)
            && let Some(share) = &host.share
        {
            share.finish_setup()?;
        }
        Ok(())
    }

    fn project_host(&self) -> Option<Rc<Bbp>> {
        let state = &self.0;
        let bindings = &state.application;
        let host = bindings.native.get()?.upgrade()?;
        if host.share.is_none()
            || !matches!(
                host.stage.get(),
                Stage::Fresh | Stage::Prefix | Stage::Active
            )
            || !host.idle()
            || !state.handles.borrow().is_empty()
            || !bindings.callbacks.borrow().is_empty()
            || !bindings.inputs.borrow().is_empty()
            || !bindings.functions.borrow().is_empty()
            || bindings.expansion.borrow().is_some()
            || !bindings.readers.borrow().slots.is_empty()
        {
            return None;
        }
        Some(host)
    }
    pub(super) fn capture_image(
        &self,
        max_bytes: usize,
    ) -> Result<Option<Arc<ProjectImage>>, EvalError> {
        self.0.control.poll()?;
        let Some(host) = self.project_host() else {
            return Ok(None);
        };
        let share = host.share.as_ref().unwrap();
        // A worker donor must own its full base before reserving anything
        // from a different worker's unclaimed setup credit.
        share.finish_setup()?;
        let Some(transfer) = Transfer::reserve(&share.pool, max_bytes) else {
            return Ok(None);
        };
        let request = format!("FORK {}", transfer.reservation.bytes);
        *host.transfer.lock().unwrap() = Some(transfer);
        let result = host.project_exchange(self, request.as_bytes(), &[]);
        // On refusal or an early error the reader never took the charge.
        host.transfer.lock().unwrap().take();
        let reply = result?;
        if reply.tag == "REFUSE" || !self.0.bridge.borrow().borrowed.is_empty() {
            return Ok(None);
        }
        Ok(Some(Arc::new(ProjectImage {
            setup: host.setup.borrow().clone(),
            embedded: host.embedded,
            limits: host.limits,
            probe: self.0.application.probe_index(),
            extensions: self.0.environment_extensions.get(),
            transfer: *reply.image.ok_or_else(|| error("missing BBP image"))?,
        })))
    }
    pub(super) fn restore_image(&self, image: &ProjectImage) -> Result<(), EvalError> {
        self.0.control.poll()?;
        let host = self
            .project_host()
            .ok_or_else(|| error("BBP project restore requires an idle prepared worker"))?;
        let share = host.share.as_ref().unwrap();
        if !host.worker
            || host.stage.get() != Stage::Fresh
            || !Arc::ptr_eq(&share.pool, &image.transfer.reservation.pool)
            || host.embedded != image.embedded
            || host.limits != image.limits
            || *host.setup.borrow() != image.setup
            || self.0.application.probe_index() != image.probe
            || self.0.bridge.borrow().next_token != 0
            || image.len() == 0
            || image.len() > MAX_PROJECT
        {
            return Err(error("incompatible BBP project restore boundary"));
        }
        host.project_exchange(self, RESTORE, &image.transfer.data)?;
        self.0.environment_extensions.set(image.extensions);
        self.0.reader_namespaces.borrow_mut().forget();
        Ok(())
    }

    fn callback(&self, request: &Json) -> Result<String, EvalError> {
        let tag = string(request.at(0))?;
        let index = request.at(1).id()? as usize;
        let bindings = &self.0.application;
        match tag.as_str() {
            // This private tag is never selected by the public root service.
            // Count on the receiving evaluator, even across nested requests.
            "projectHit" => {
                let (_, hits) = bindings
                    .project_usage
                    .get()
                    .ok_or_else(|| error("unexpected project hit"))?;
                hits.roots
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                Ok("null".into())
            }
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
            (control, Some(Share::new(&build.memory, main)?))
        };
        let mut host = Bbp::start_with_share(&options, control.clone(), share)?;
        host.worker = !main;
        if build.project_images {
            host.stage.set(Stage::Setup);
        }
        let host = Rc::new(host);
        let evaluator = Self::open(host.clone(), control, false)?;
        if build.project_images {
            let _ = evaluator.0.application.native.set(Rc::downgrade(&host));
        }
        Ok(evaluator)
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

#[cfg(test)]
mod project_tests {
    use super::*;

    #[test]
    fn diagnostic_wait_does_not_charge_or_expire_a_session() {
        let options = EvaluatorOptions::default();
        let control = ExecutionControl::new(&options).unwrap();
        control.cancel_after_checks(1);
        assert!(control.can_wait_for_exit());
        control.check().unwrap();
        let worker = ExecutionControl::linked(&options, &control).unwrap();
        let reader = ExecutionControl::for_data_reader(&options, Some(&worker), true).unwrap();
        assert!(reader.can_wait_for_exit());
        control.cancel();
        assert!(!reader.can_wait_for_exit());

        let expired = ExecutionControl::new(&EvaluatorOptions {
            timeout: Duration::ZERO,
            ..options.clone()
        })
        .unwrap();
        assert!(!expired.can_wait_for_exit());
        expired.begin(&options).unwrap();
    }

    #[test]
    fn diagnostic_wait_follows_terminal_builds_and_interactive_deadlines() {
        let options = EvaluatorOptions::default();
        let expired = EvaluatorOptions {
            timeout: Duration::ZERO,
            ..options.clone()
        };
        let session = ExecutionControl::new(&options).unwrap();
        let reader = ExecutionControl::for_data_reader(&expired, Some(&session), true).unwrap();
        let worker = ExecutionControl::linked(&options, &reader).unwrap();
        assert!(worker.can_wait_for_exit());
        session.invalidate();
        assert!(!worker.can_wait_for_exit());

        let build = ExecutionControl::new(&options).unwrap();
        let reader = ExecutionControl::for_data_reader(&options, Some(&build), false).unwrap();
        build.memory_exhausted();
        assert!(!reader.can_wait_for_exit());
    }

    #[test]
    fn application_exit() {
        // Run just this test as a pipe peer, with no shell or global env changes.
        const MODE: &str = "LIGHT_CLJS_TEST_APPLICATION_EXIT";
        if let Ok(mode) = std::env::var(MODE) {
            std::io::stderr().write_all(b"ready\n").unwrap();
            if mode == "eof" {
                let mut bytes = Vec::new();
                std::io::stdin().read_to_end(&mut bytes).unwrap();
                assert!(bytes.is_empty());
            } else if mode == "stuck" {
                // The parent does not drain diagnostics during shutdown.
                std::io::stderr().write_all(&vec![0; 2 << 20]).unwrap();
            } else {
                std::thread::sleep(Duration::from_secs(10));
            }
            return;
        }
        let run = |mode: &str, report: bool, limit: Duration| {
            let module = module_path!().split_once("::").unwrap().1;
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    &format!("{module}::application_exit"),
                    "--nocapture",
                ])
                .env(MODE, mode)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let stderr = BufReader::new(child.stderr.as_mut().unwrap());
            assert!(stderr.lines().any(|line| line.unwrap() == "ready"));
            let control = ExecutionControl::new(&EvaluatorOptions::default()).unwrap();
            let mut writer = BufWriter::with_capacity(4 << 20, child.stdin.take().unwrap());
            if mode == "partial" {
                writer.write_all(&vec![0; 2 << 20]).unwrap();
            }
            if mode == "cancel" {
                control.cancel();
            }
            let during = (mode == "during").then(|| {
                let control = control.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(20));
                    control.cancel();
                })
            });
            let start = std::time::Instant::now();
            close_application(&mut child, writer, &control, report, limit);
            let elapsed = start.elapsed();
            if let Some(thread) = during {
                thread.join().unwrap();
            }
            assert_eq!(child.try_wait().unwrap().unwrap().success(), mode == "eof");
            assert!(elapsed < Duration::from_secs(3), "{mode}: {elapsed:?}");
            elapsed
        };
        let long = Duration::from_secs(5);
        run("eof", true, long);
        let short = Duration::from_millis(20);
        assert!(run("stuck", true, short) >= short);
        run("partial", true, long);
        run("cancel", true, long);
        run("during", true, long);
        run("normal", false, long);
    }

    #[test]
    fn reply_buffer_boundaries_preserve_order_and_byte_lengths() {
        let wire =
            "DROP 4 0\n1 2 HOST 2 0\n[]EXPORT 2 20\n42OK 4 21\nnullGROW 0 99\nERROR 7 -1\nλ\n🐦";
        let slot = Mutex::new(None);
        for cap in 1..=wire.len() {
            let mut reader = BufReader::with_capacity(cap, wire.as_bytes());
            for (tag, bytes, text) in [
                ("DROP", 0, "1 2 "),
                ("HOST", 0, "[]"),
                ("EXPORT", 20, "42"),
                ("OK", 21, "null"),
                ("GROW", 99, ""),
                ("ERROR", -1, "λ\n🐦"),
            ] {
                let reply = read_reply(&mut reader, &slot).unwrap();
                assert_eq!(
                    (reply.tag.as_str(), reply.bytes, reply.text.as_str()),
                    (tag, bytes, text)
                );
            }
            assert!(read_reply(&mut reader, &slot).is_none());
        }
    }

    #[test]
    fn reply_header_limit_and_invalid_frames_match_on_split_reads() {
        let slot = Mutex::new(None);
        for cap in [1, 8, 128, 256] {
            let valid = format!("OK 1 0{}\nx", " ".repeat(121));
            let mut reader = BufReader::with_capacity(cap, valid.as_bytes());
            assert_eq!(read_reply(&mut reader, &slot).unwrap().text, "x");
            let long = format!("OK 1 0{}\nx", " ".repeat(122));
            for wire in [
                long.as_bytes(),
                b"OK 0 0 extra\n",
                b"OK 0 0",
                b"OK 67108865 0\n",
                b"OK 1 9223372036854775808\nx",
                b"OK 2 0\nx",
                b"OK 1 0\n\xff",
                b"\xff 0 0\n",
                b"FORK 1 0\nx",
            ] {
                let mut reader = BufReader::with_capacity(cap, wire);
                assert!(read_reply(&mut reader, &slot).is_none());
            }
        }
    }

    #[test]
    fn interrupted_reply_read_retries_without_losing_the_header() {
        struct InterruptOnce(bool);
        impl Read for InterruptOnce {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                if std::mem::take(&mut self.0) {
                    return Err(std::io::ErrorKind::Interrupted.into());
                }
                b"OK 4 0\nnull".as_slice().read(buf)
            }
        }
        let mut reader = BufReader::new(InterruptOnce(true));
        assert_eq!(
            read_reply(&mut reader, &Mutex::new(None)).unwrap().text,
            "null"
        );
    }

    #[test]
    fn project_pool_charges_retained_bytes_once() {
        let options = EvaluatorOptions {
            memory_limit: 128 << 20,
            ..Default::default()
        };
        let ordinary = BuildResources::new(&options, 2, true).unwrap();
        assert_eq!(ordinary.memory.headroom(), 0);
        assert!(Transfer::reserve(&ordinary.memory, 10).is_none());
        let build = BuildResources::new_with_project_images(&options, 2, true).unwrap();
        assert!(build.project_images);
        assert!(
            !BuildResources::new_with_project_images(&options, 2, false)
                .unwrap()
                .project_images
        );
        assert!(
            !BuildResources::new_with_project_images(&options, 1, true)
                .unwrap()
                .project_images
        );
        assert_eq!(build.memory.base(), ordinary.memory.base());
        assert_eq!(build.memory.headroom(), 0);
        let options = EvaluatorOptions {
            memory_limit: 144 << 20,
            ..options
        };
        let build = BuildResources::new_with_project_images(&options, 2, true).unwrap();
        assert!(build.project_images);
        let pool = &build.memory;
        assert_eq!(
            (pool.main_base(), pool.base(), pool.headroom()),
            (64 << 20, 64 << 20, 16 << 20)
        );
        let spare = pool.headroom();
        assert!(Transfer::reserve(pool, 0).is_none());
        let slot = Mutex::new(Transfer::reserve(pool, usize::MAX));
        assert_eq!(pool.headroom(), 0);
        let mut input = b"FORK 3 123\n\xff\0\nOK 4 123\nnull".as_slice();
        let reply = read_reply(&mut input, &slot).unwrap();
        assert_eq!(reply.tag, "FORK");
        assert!(slot.lock().unwrap().is_none());
        let saved = Arc::new(*reply.image.unwrap());
        assert_eq!(saved.data, b"\xff\0\n");
        assert_eq!(read_reply(&mut input, &slot).unwrap().text, "null");
        let worker = saved.clone();
        drop(saved);
        assert_eq!(pool.headroom(), spare - 3);
        drop(worker);
        assert_eq!(pool.headroom(), spare);
        pool.release_unused_worker_shares();
        assert_eq!(pool.headroom() + pool.main_base(), options.memory_limit);
    }

    #[test]
    fn call_frames_keep_plain_names_inline_and_reentrant_traces_separate() {
        let mut outer = CallEnvelope::default();
        let frame = call_frame(&mut outer, "outer", "[1]", Some(u32::MAX));
        let args = "[2]";
        for (name, inline) in [
            ("", true),
            (" !#[]~", true),
            ("123456789012345678901", true),
            ("1234567890123456789012", false),
            ("\"", false),
            ("\\", false),
            ("\x1f", false),
            ("\x7f", false),
            ("雪🐦", false),
        ] {
            let mut inner = CallEnvelope::default();
            for trace in [Some(u32::MAX), Some(0), None] {
                let parts = call_frame(&mut inner, name, args, trace);
                let head = format!("[\"call\",{},", quoted(name));
                let tail = trace.map_or_else(|| "]".to_owned(), |id| format!(",{id}]"));
                assert_eq!(parts, [head.as_bytes(), args.as_bytes(), tail.as_bytes()]);
                assert_eq!(parts[1].as_ptr(), args.as_ptr());
                let len = head.len() + args.len() + tail.len();
                assert!(matches!(prepare_call(&parts, len + 1), Outgoing::Parts(_)));
                assert!(matches!(prepare_call(&parts, len), Outgoing::Owned(_)));
            }
            assert_eq!(inner.escaped.capacity() == 0, inline);
        }
        assert_eq!(frame.concat(), br#"["call","outer",[1],4294967295]"#);
    }

    #[test]
    fn call_frames_preserve_escaping_and_boundaries() {
        let mut writer = BufWriter::with_capacity(64, Vec::new());
        let mut expected = String::new();
        let mut envelope = CallEnvelope::default();
        for (name, args, trace) in [
            ("importSnapshot", "[]", None),
            ("x\"\\雪", "[42]", Some(u32::MAX)),
            (
                "evaluate",
                "[\"a longer argument that crosses the buffer boundary\"]",
                Some(0),
            ),
        ] {
            let frame = call_frame(&mut envelope, name, args, trace);
            assert_eq!(frame[1].as_ptr(), args.as_ptr());
            let outgoing = prepare_call(&frame, writer.capacity());
            assert_eq!(matches!(&outgoing, Outgoing::Owned(_)), name == "evaluate");
            write_frame(&mut writer, outgoing).unwrap();
            let suffix = trace.map(|id| format!(",{id}")).unwrap_or_default();
            let body = format!("[\"call\",{},{args}{suffix}]", quoted(name));
            write!(expected, "{}\n{body}", body.len()).unwrap();
        }
        write_frame(&mut writer, Outgoing::Parts(&[b"", b"", b""])).unwrap();
        write_frame(&mut writer, Outgoing::Parts(&[b"123"])).unwrap();
        expected.push_str("3\n123");
        assert_eq!(writer.get_ref(), expected.as_bytes());
    }

    #[test]
    fn project_128_mib_charges_setup_then_restores_the_full_worker_base() {
        let pool = tight_pool(2);
        let main = Share::new(&pool, true).unwrap();
        assert!(Transfer::reserve(&pool, 0).is_none());
        let mut image = Transfer::reserve(&pool, MAX_PROJECT).unwrap();
        assert_eq!(image.reservation.bytes, 8 << 20);
        assert_eq!(main.grow(65 << 20), 64 << 20);
        assert_eq!(pool.headroom(), 0);
        image.receive(&mut b"abc".as_slice(), 3).unwrap();
        assert_eq!(image.reservation.bytes, 3);
        let receiver = Share::new(&pool, false).unwrap();
        assert_eq!(receiver.grant(), 56 << 20);
        assert!(Share::new(&pool, false).is_err());
        assert!(Transfer::reserve(&pool, 1).is_none());
        assert_eq!(receiver.grow(57 << 20), 56 << 20);
        assert!(receiver.finish_setup().is_err());
        assert_eq!(main.grow(65 << 20), 64 << 20);
        drop(image);
        receiver.finish_setup().unwrap();
        receiver.finish_setup().unwrap();
        assert_eq!(receiver.grow(57 << 20), 64 << 20);
        assert_eq!(receiver.grow(65 << 20), 64 << 20);
        assert_eq!(receiver.extra.get(), 0);
        assert!(Transfer::reserve(&pool, 1).is_none());
        assert_eq!(pool.headroom(), 0);
    }

    fn tight_pool(isolates: usize) -> Arc<MemoryPool> {
        let options = EvaluatorOptions {
            memory_limit: isolates * (64 << 20),
            ..Default::default()
        };
        BuildResources::new_with_project_images(&options, isolates, true)
            .unwrap()
            .memory
    }

    #[test]
    fn project_readers_handoff_credit_without_waiting_for_siblings() {
        let pool = tight_pool(4);
        let donor = Share::new(&pool, false).unwrap();
        donor.finish_setup().unwrap();
        let early = Share::new(&pool, false).unwrap();
        let late = Share::new(&pool, false).unwrap();
        let image = Arc::new(Transfer::reserve(&pool, MAX_PROJECT).unwrap());
        let reader = image.clone();
        drop(image);
        early.finish_setup().unwrap();
        assert_eq!(early.grow(60 << 20), 64 << 20);
        assert_eq!(donor.grow(65 << 20), 64 << 20);
        assert_eq!(late.grant(), 56 << 20);
        assert!(Transfer::reserve(&pool, 1).is_none());
        // Destroying and replacing a full worker must not release the
        // stalled reader's bytes or make them available for another image.
        std::thread::scope(|s| {
            s.spawn(move || drop(early)).join().unwrap();
            let replacement = Share::new(&pool, false).unwrap();
            replacement.finish_setup().unwrap();
            assert!(late.finish_setup().is_err());
            assert!(Transfer::reserve(&pool, 1).is_none());
            drop(reader);
            late.finish_setup().unwrap();
            assert_eq!(late.grant(), 64 << 20);
            assert!(Transfer::reserve(&pool, 1).is_none());
        });
        assert_eq!(pool.headroom(), 0);
    }

    #[test]
    fn project_cancelled_setup_and_unstarted_pool_release_only_on_elision() {
        let pool = tight_pool(3);
        let donor = Share::new(&pool, false).unwrap();
        donor.finish_setup().unwrap();
        let receiver = Share::new(&pool, false).unwrap();
        let slot = Mutex::new(Transfer::reserve(&pool, 8));
        assert!(read_reply(&mut b"FORK 8 1\nshort".as_slice(), &slot).is_none());
        drop(receiver);
        let image = Transfer::reserve(&pool, 8).unwrap();
        assert_eq!(donor.grow(65 << 20), 64 << 20);
        drop(image);
        assert_eq!(pool.headroom(), 0);
        let replacement = Share::new(&pool, false).unwrap();
        replacement.finish_setup().unwrap();
        assert_eq!(replacement.grant(), 64 << 20);

        // Elision can race a detached reader that already took the
        // reservation. It cannot double-spend those bytes, even briefly.
        let unused = tight_pool(2);
        let reader = Transfer::reserve(&unused, MAX_PROJECT).unwrap();
        unused.release_unused_worker_shares();
        assert_eq!(unused.headroom(), 0);
        assert!(Share::new(&unused, false).is_err());
        assert!(Transfer::reserve(&unused, 1).is_none());
        drop(reader);
        unused.release_unused_worker_shares();
        assert_eq!(unused.headroom(), 64 << 20);
        assert!(Transfer::reserve(&unused, 1).is_none());
    }

    #[test]
    fn project_read_does_not_lock_out_cancellation() {
        struct Interrupted<'a>(&'a Mutex<Option<Transfer>>);
        impl Read for Interrupted<'_> {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                assert!(self.0.try_lock().unwrap().is_none());
                Ok(0)
            }
        }
        let pool = MemoryPool::new(192 << 20, 2);
        let spare = pool.headroom();
        let slot = Mutex::new(Transfer::reserve(&pool, 8));
        let input = b"FORK 8 1\n".as_slice().chain(Interrupted(&slot));
        assert!(read_reply(&mut BufReader::new(input), &slot).is_none());
        assert_eq!(pool.headroom(), spare);
    }

    #[test]
    fn project_frames_reject_unexpected_oversized_and_partial_images() {
        let pool = MemoryPool::new(192 << 20, 2);
        let spare = pool.headroom();
        assert!(read_reply(&mut b"FORK 1 1\nx".as_slice(), &Mutex::new(None)).is_none());
        for frame in [
            "FORK 0 8\n",
            "FORK 4 8\nxxxx",
            "FORK 3 8\nxx",
            "FORK 1 8 extra\nx",
            "FORK 1 8",
            "FORK 18446744073709551616 1\n",
        ] {
            let slot = Mutex::new(Transfer::reserve(&pool, 3));
            assert!(read_reply(&mut frame.as_bytes(), &slot).is_none());
            drop(slot);
            assert_eq!(pool.headroom(), spare);
        }
    }

    #[test]
    fn project_restores_compiler_roots_with_private_services() {
        let options = EvaluatorOptions {
            memory_limit: 256 << 20,
            ..Default::default()
        };
        let build = BuildResources::new_with_project_images(&options, 3, true).unwrap();
        let prepare = |answer: &'static str| {
            let engine =
                Rc::new(HostEvaluator::new_for_build(options.clone(), &build, false).unwrap());
            let weak = Rc::downgrade(&engine);
            engine
                .install_string_service(
                    "__lightBuildService",
                    Rc::new(move |_| {
                        // Reentrant capture must not send FORK into a suspended callback.
                        assert!(
                            weak.upgrade()
                                .unwrap()
                                .capture_project(MAX_PROJECT)
                                .unwrap()
                                .is_none()
                        );
                        answer.to_owned()
                    }),
                )
                .unwrap();
            engine.install_registry().unwrap();
            engine.project_prepared();
            engine
        };
        let donor = prepare("donor");
        let root = donor.evaluate_js(
            r#"__lightDefineCompilerRoot("demo/helper", () => { const n = 41; return () => n + 1; }, false)"#
        ).unwrap();
        assert!(donor.capture_project(MAX_PROJECT).unwrap().is_none());
        donor.release(root).unwrap();
        let spare = build.memory.headroom();
        assert!(donor.capture_project(1).unwrap().is_none());
        assert_eq!(build.memory.headroom(), spare);
        let mut image = donor
            .capture_project(MAX_PROJECT)
            .unwrap()
            .expect("quiescent worker image");
        assert_eq!(build.memory.headroom(), spare - image.len());
        {
            // The same string service installed after the registry does
            // not provide the same binding during its initialization.
            let other = HostEvaluator::new_for_build(options.clone(), &build, false).unwrap();
            other.install_registry().unwrap();
            other
                .install_string_service("__lightBuildService", Rc::new(|_| String::new()))
                .unwrap();
            other.project_prepared();
            assert!(other.restore_project(&image).is_err());
            other.control().poll().unwrap();
        }
        {
            let other = prepare("other");
            other
                .service("registerReaderRows", r#"[[["small",[],[]]]]"#)
                .unwrap();
            assert!(other.capture_project(MAX_PROJECT).unwrap().is_none());
            assert!(other.restore_project(&image).is_err());
            other.control().poll().unwrap();
        }
        let worker = prepare("worker");
        assert_ne!(donor.heap(), worker.heap());
        let metadata = Arc::get_mut(&mut image).unwrap();
        metadata.embedded = !metadata.embedded;
        assert!(worker.restore_project(metadata).is_err());
        metadata.embedded = !metadata.embedded;
        metadata.limits.1 ^= 1;
        assert!(worker.restore_project(metadata).is_err());
        metadata.limits.1 ^= 1;
        worker.restore_project(&image).unwrap();
        assert!(worker.restore_project(&image).is_err());
        drop(image);
        assert_eq!(build.memory.headroom(), spare);
        let value = worker
            .evaluate_js(r#"__lightCompilerRoots["demo/helper"]() + __lightBuildService("x")"#)
            .unwrap();
        assert_eq!(worker.string(value).unwrap(), "42worker");
        worker.release(value).unwrap();
        let changed = worker
            .evaluate_js(r#"__lightDefineCompilerRoot("demo/helper", () => () => 9, false)"#)
            .unwrap();
        worker.release(changed).unwrap();
        let original = donor
            .evaluate_js(r#"__lightCompilerRoots["demo/helper"]() + __lightBuildService("x")"#)
            .unwrap();
        assert_eq!(donor.string(original).unwrap(), "42donor");
        donor.release(original).unwrap();
        assert!(donor.capture_project(MAX_PROJECT).unwrap().is_none());
        donor.control().cancel();
        assert!(donor.capture_project(MAX_PROJECT).is_err());
    }
}
