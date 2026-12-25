//! `cljs-repl --connect` (docs/dev-workflow.md, "The connected REPL" and
//! "Phase 4: connected REPL and nREPL"), run as subprocesses: a `watch
//! --serve 0` process on a copy of examples/dev bound to 127.0.0.1, Node
//! runtimes (the Phase 0 driver, tests/support/dev_execution.mjs, with
//! `--connect`), and the terminal client reading forms from its stdin. The
//! server compiles each form with the watch's session and runs it in a
//! runtime, which prints the value.

// Some helpers and imports are used only by tests that require V8.
#![cfg_attr(
    not(light_native),
    allow(unused_imports, unused_variables, unused_mut, unused_macros, dead_code)
)]

/// `--no-cache` unless `args` name a cache: the default cache directory
/// would carry artifacts from one test to the next.
fn no_cache<'a>(mut args: impl Iterator<Item = &'a str>) -> Option<&'static str> {
    (!args.any(|arg| arg == "--cache-dir")).then_some("--no-cache")
}

#[path = "support/temp_dir.rs"]
#[allow(dead_code)]
mod temp_dir;

#[path = "support/file_watch.rs"]
#[allow(dead_code)]
mod file_watch;

use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{Receiver, RecvTimeoutError, channel},
    time::{Duration, Instant},
};
use temp_dir::TempDir;

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/dev");
const DRIVER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/support/dev_execution.mjs"
);
/// Far above a round trip's or a step's time, so a loaded machine does not
/// fail a test.
const TIMEOUT: Duration = Duration::from_secs(60);

/// The lines `stream` writes, as they come.
fn lines(stream: impl Read + Send + 'static) -> Receiver<String> {
    let (send, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else { break };
            if send.send(line).is_err() {
                break;
            }
        }
    });
    lines
}

/// The lines from `lines` up to the first that starts with `prefix`, and
/// that line.
fn until(lines: &Receiver<String>, prefix: &str, what: &str) -> (Vec<String>, String) {
    let mut before = Vec::new();
    loop {
        match lines.recv_timeout(TIMEOUT) {
            Ok(line) if line.starts_with(prefix) => return (before, line),
            Ok(line) => before.push(line),
            Err(RecvTimeoutError::Timeout) => {
                panic!("no line {prefix:?} from {what} in {TIMEOUT:?}; got {before:#?}")
            }
            Err(RecvTimeoutError::Disconnected) => {
                panic!("{what} exited before a line {prefix:?}; got {before:#?}")
            }
        }
    }
}

/// A child process, killed when dropped.
struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A `watch --serve 0` process on a copy of examples/dev.
struct Watch {
    dir: TempDir,
    process: Process,
    lines: Receiver<String>,
    /// `127.0.0.1:PORT`.
    address: String,
    /// The further `watch` options it runs with.
    args: Vec<String>,
}

impl Watch {
    fn start(label: &str) -> Self {
        let dir = TempDir::new(label);
        let src = dir.join("src");
        fs::create_dir_all(src.join("app")).unwrap();
        for name in ["state", "macros", "view", "main"] {
            let file = format!("app/{name}.cljs");
            fs::copy(Path::new(EXAMPLE).join(&file), src.join(&file)).unwrap();
        }
        let (process, lines, address) = Self::spawn(&dir, "0", &[]);
        Self {
            dir,
            process,
            lines,
            address,
            args: Vec::new(),
        }
    }

    /// [`Self::start`] with `--cache-dir`, restarted once, so that its
    /// session starts from the namespaces the cache installs.
    fn start_warm(label: &str) -> Self {
        let mut watch = Self::start(label);
        let cache = watch.dir.join("cache").to_str().unwrap().to_owned();
        watch.args = vec!["--cache-dir".into(), cache];
        watch.restart();
        watch.restart();
        watch
    }

    /// Watch `dir`'s `src` into its `dev` and serve it on `port`: the
    /// process, its stderr lines after the build, and its address.
    fn spawn(dir: &Path, port: &str, args: &[String]) -> (Process, Receiver<String>, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        let mut child = command
            .args(["watch", "--entry", "app.main", "--source-paths"])
            .arg(dir.join("src"))
            .arg("--out-dir")
            .arg(dir.join("dev"))
            .args(["--poll-ms", "20", "--serve", port])
            .args(args)
            .args(no_cache(args.iter().map(String::as_str)))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let lines = lines(child.stderr.take().unwrap());
        let process = Process(child);
        let (_, serving) = until(&lines, "light-cljs: serving ", "watch");
        let address = serving
            .rsplit_once(" at http://")
            .and_then(|(_, url)| url.strip_suffix('/'))
            .unwrap_or_else(|| panic!("no address in {serving:?}"))
            .to_owned();
        assert!(address.starts_with("127.0.0.1:"), "{serving}");
        until(&lines, "light-cljs: built ", "watch");
        (process, lines, address)
    }

    /// Stop the watch and start it again on its port.
    fn restart(&mut self) {
        let _ = self.process.0.kill();
        let _ = self.process.0.wait();
        let port = self.address.rsplit_once(':').unwrap().1.to_owned();
        let (process, lines, address) = Self::spawn(&self.dir, &port, &self.args);
        assert_eq!(address, self.address);
        (self.process, self.lines) = (process, lines);
    }

    /// Save `text` as the source file `file` at once, and return the step's
    /// lines and its summary line.
    fn save(&self, file: &str, text: &str) -> (Vec<String>, String) {
        let path = self.dir.join("src").join(file);
        let temporary = path.with_file_name(".saving");
        fs::write(&temporary, text).unwrap();
        fs::rename(&temporary, &path).unwrap();
        until(&self.lines, "light-cljs: recompiled ", "watch")
    }

    /// Append `text` to the source file `file` and save it; the line the
    /// text begins on.
    fn append(&self, file: &str, text: &str) -> usize {
        let source = fs::read_to_string(self.dir.join("src").join(file)).unwrap();
        let line = source.lines().count() + 2;
        let (step, summary) = self.save(file, &format!("{source}\n{text}"));
        assert!(
            !summary.contains("failed") && !step.iter().any(|line| line.contains("WARNING")),
            "{step:#?}\n{summary}"
        );
        line
    }

    /// A Node runtime running the first build, connected to the server.
    fn runtime(&self) -> Runtime {
        let mut child = Command::new(std::env::var_os("NODE").unwrap_or_else(|| "node".into()))
            .arg(DRIVER)
            .arg(self.dir.join("dev"))
            .arg("--start")
            .arg("--connect")
            .arg(format!("http://{}/events", self.address))
            .arg("--messages")
            .arg("1000000")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the connected REPL tests require Node");
        let lines = lines(child.stderr.take().unwrap());
        let pid = child.id();
        let process = Process(child);
        let (_, hello) = until(&lines, "message hello ", "the runtime");
        Runtime {
            _process: process,
            pid,
            id: hello["message hello ".len()..].to_owned(),
            _lines: lines,
        }
    }

    /// A terminal client connected to the server, with `flags`.
    fn repl(&self, flags: &[&str]) -> Repl {
        connect(&self.address, flags)
    }
}

/// A terminal client connected to the server at `address`, with `flags`.
fn connect(address: &str, flags: &[&str]) -> Repl {
    let mut args = vec!["cljs-repl", "--connect", address];
    args.extend(flags);
    client(&args, |_| {})
}

/// `light-cljs cljs-repl ID` in `dir`, with `LIGHT_CLJS` set to
/// `light_cljs`.
fn cljs_repl(dir: &Path, id: &str, light_cljs: &str) -> Repl {
    client(&["cljs-repl", id], |command| {
        command.current_dir(dir).env("LIGHT_CLJS", light_cljs);
    })
}

/// A terminal client, `light-cljs ARGS`, its command set up by `setup`.
fn client(args: &[&str], setup: impl FnOnce(&mut Command)) -> Repl {
    // One pipe for stdout and stderr keeps the client's lines in order.
    let (reader, writer) = std::io::pipe().unwrap();
    let stderr_writer = writer.try_clone().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    command.args(args);
    setup(&mut command);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::from(writer))
        .stderr(Stdio::from(stderr_writer))
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().unwrap();
    let lines = lines(reader);
    Repl {
        _process: Process(child),
        stdin,
        lines,
        line: 1,
    }
}

/// A Node runtime connected to the server.
struct Runtime {
    _process: Process,
    /// Its process ID, which `(.-pid js/process)` gives.
    pid: u32,
    /// The ID the server gave it.
    id: String,
    _lines: Receiver<String>,
}

/// A `cljs-repl` client.
struct Repl {
    _process: Process,
    stdin: ChildStdin,
    lines: Receiver<String>,
    /// The input line the next input begins on.
    line: usize,
}

impl Repl {
    /// End the input, which closes the session, and wait for the client to
    /// exit.
    fn close(mut self) {
        drop(self.stdin);
        let status = self._process.0.wait().unwrap();
        assert!(status.success(), "{status}");
    }

    /// Type `input`, and return what the client printed for it: the lines
    /// up to the error of a line typed after it that does not read, which
    /// the client reports without the server and leaves `*1` as it is.
    fn eval(&mut self, input: &str) -> Vec<String> {
        writeln!(self.stdin, "{input}\n)").unwrap();
        self.stdin.flush().unwrap();
        self.line += input.lines().count() + 1;
        let marker = format!(
            "light-cljs: <stdin>.cljc:{}:1: unexpected closing delimiter )",
            self.line - 1
        );
        until(&self.lines, &marker, "the REPL").0
    }

    /// The value line of `input`, which prints nothing else.
    fn value(&mut self, input: &str) -> String {
        match &self.eval(input)[..] {
            [value] => value.clone(),
            other => panic!("{input} printed {other:#?}"),
        }
    }
}

#[cfg(light_native)]
/// `(+ 1 2)` goes from the terminal to the server, which compiles it, to the
/// runtime, which runs and prints it, and back; the runtime keeps `*1`,
/// `*2`, `*3` and the application's state; a value that is not finite data
/// also comes back as a reference; reader errors are the client's own.
#[test]
fn a_form_round_trips_through_a_node_runtime() {
    let watch = Watch::start("dev-repl-round-trip");
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);
    assert_eq!(repl.value("(+ 1 2)"), "3");
    // The round trip, measured at the terminal: from the line typed to the
    // value printed.
    let mut times = (0..20)
        .map(|_| {
            let begun = Instant::now();
            assert_eq!(repl.value("(+ 1 2)"), "3");
            begun.elapsed()
        })
        .collect::<Vec<_>>();
    times.sort();
    eprintln!(
        "(+ 1 2) round trip: median {:.1} ms, {:.1}-{:.1} ms over {} (with a marker form each)",
        times[times.len() / 2].as_secs_f64() * 1000.0,
        times[0].as_secs_f64() * 1000.0,
        times[times.len() - 1].as_secs_f64() * 1000.0,
        times.len()
    );
    assert!(times[times.len() / 2] < Duration::from_secs(2), "{times:?}");
    assert_eq!(repl.value("(* *1 2)"), "6");
    assert_eq!(repl.value("[*1 *2 *3]"), "[6 3 3]");
    assert_eq!(
        repl.value("@app.state/state"),
        "{:clicks 1, :card #app.view.Card{:label \"clicks\", :clicks 1}}"
    );
    assert_eq!(repl.value("(str *ns*)"), "\"app.main\"");
    assert_eq!(repl.eval("(def x 5) (inc x)"), ["5", "6"]);
    // A form's keyed names have the key the page's runtime loaded with
    // (docs/value-layout.md, section 1).
    assert_eq!(
        repl.value(
            "(let [o (js-obj)] (set! (.-cljs$core$ICounted$ o) true) \
             (set! (.-cljs$core$ICounted$_count$arity$1 o) (fn [_] 4)) (count o))"
        ),
        "4"
    );
    // Data comes back as text alone; anything else with a reference.
    assert_eq!(
        repl.value("[1 :a \"b\" {:c #{2}} nil]"),
        "[1 :a \"b\" {:c #{2}} nil]"
    );
    assert_eq!(
        repl.eval("(atom {:a 1})"),
        ["#object[cljs.core.Atom {:val {:a 1}}]", ";; ref 1"]
    );
    assert_eq!(repl.value("@(light.dev/ref 1)"), "{:a 1}");
    assert_eq!(
        repl.value("(light.dev/inspect 1)"),
        "{:ref 1, :type \"Atom\", :deref {:a 1}}"
    );
    assert_eq!(repl.eval("(range)").last().unwrap(), ";; ref 2");
    let missing = repl.eval("(light.dev/ref 9)");
    assert!(
        missing[0].starts_with("light-cljs: <stdin>.cljc:")
            && missing[0].ends_with(": Error: light.dev: no reference 9 in this runtime"),
        "{missing:#?}"
    );
    // A reader error is found locally and discards the rest of its line.
    let line = repl.line;
    assert_eq!(
        repl.eval(") (+ 1 2)"),
        [format!(
            "light-cljs: <stdin>.cljc:{line}:1: unexpected closing delimiter )"
        )]
    );
    assert_eq!(repl.value("(+ 1\n2)"), "3");
    // The server reads what the client read as the embedded REPL does: a
    // prefix over a conditional that selects nothing takes the next form,
    // and discarded forms go with the form after them.
    assert_eq!(repl.value("'#?(:clj 1) (+ 1 2)"), "(+ 1 2)");
    assert_eq!(repl.value("#_(no-such-form) (+ 1 2)"), "3");
    // A form that fails leaves the forms after it to run.
    let both = repl.eval("(throw (js/Error. \"first\")) (+ 1 2)");
    assert!(both[0].ends_with(": Error: first"), "{both:#?}");
    assert_eq!(both.last().unwrap(), "3");

    let mut short = watch.repl(&["--print-length", "3"]);
    assert_eq!(short.eval("(range 10)"), ["(0 1 2 ...)", ";; ref 3"]);
    // Each session keeps its own history.
    assert_eq!(short.value("*2"), "nil");
}

#[cfg(light_native)]
/// A watch started warm from `--cache-dir` compiles REPL forms in an
/// installed namespace as a cold one does: with the aliases, refers and
/// records the namespace's `ns` form and definitions gave it, the macro it
/// refers expanding in the session's engine, and a redefinition seen by the
/// installed namespace's callers.
#[test]
fn repl_forms_compile_in_installed_namespaces() {
    let inputs = [
        "(in-ns 'app.view)",
        "(:clicks @state/state)",
        "(labeled \"x\" 2)",
        "(describe (->Card \"c\" 3))",
        "(defn render [] (labeled \"r\" (:clicks @state/state)))",
        "(in-ns 'app.main)",
        "(view/render)",
        "(str *ns*)",
    ];
    let mut printed = Vec::new();
    for watch in [
        Watch::start("dev-repl-cold"),
        Watch::start_warm("dev-repl-warm"),
    ] {
        let _runtime = watch.runtime();
        let mut repl = watch.repl(&[]);
        printed.push(
            inputs
                .iter()
                .map(|input| repl.eval(input))
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(
        printed[0]
            .iter()
            .map(|lines| lines.join("\n"))
            .collect::<Vec<_>>(),
        [
            "nil",
            "1",
            "\"x: [2]\"",
            "\"c: [3]\"",
            "#object[Function]\n;; ref 1",
            "nil",
            "\"r: [1]\"",
            "\"app.main\""
        ]
    );
    assert_eq!(printed[0], printed[1]);
}

#[cfg(light_native)]
/// A cached namespace whose file adds requires after its `ns` form, with
/// `ns*` and a top-level `require`, keeps their aliases in a warm-started
/// watch's session, as a cold one has them.
#[test]
fn repl_forms_keep_the_later_directives_of_installed_namespaces() {
    let mut printed = Vec::new();
    for warm in [false, true] {
        let mut watch = if warm {
            Watch::start_warm("dev-repl-later-w")
        } else {
            Watch::start("dev-repl-later-c")
        };
        let main = fs::read_to_string(watch.dir.join("src/app/main.cljs")).unwrap();
        let main = main.replacen(
            "\n(defn ^:dev/before-load",
            "\n(ns* (:require '[clojure.string :as text]))\n\n(require '[clojure.set :as sets])\n\n(defn ^:dev/before-load",
            1,
        );
        watch.save("app/main.cljs", &main);
        // The edited `app.main` is published by a start, and installed by
        // the next.
        watch.restart();
        if warm {
            watch.restart();
        }
        let _runtime = watch.runtime();
        let mut repl = watch.repl(&[]);
        printed.push(
            [
                "(str *ns*)",
                "(text/upper-case \"a\")",
                "(sets/union #{1} #{2})",
            ]
            .map(|input| repl.eval(input).join("\n")),
        );
    }
    assert_eq!(printed[0], ["\"app.main\"", "\"A\"", "#{1 2}"]);
    assert_eq!(printed[0], printed[1]);
}

#[cfg(light_native)]
/// A definition made at the REPL is seen by a namespace a save reloads, and
/// a definition the reload makes is seen at the REPL: they share the
/// watch's program and the runtime's registry.
#[test]
fn definitions_cross_between_the_repl_and_reloads() {
    let watch = Watch::start("dev-repl-definitions");
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);
    assert_eq!(repl.value("(in-ns 'app.state)"), "nil");
    assert_eq!(repl.value("(def bonus 10)"), "10");
    assert_eq!(repl.value("(str *ns*)"), "\"app.state\"");
    watch.append(
        "app/view.cljs",
        "(defn bonus-label [] (str \"bonus \" state/bonus))\n",
    );
    assert_eq!(repl.value("(app.view/bonus-label)"), "\"bonus 10\"");
    assert_eq!(repl.value("(set! bonus 11)"), "11");
    assert_eq!(repl.value("(app.view/bonus-label)"), "\"bonus 11\"");
    // A REPL redefinition of a reloaded function is what its callers run.
    assert_eq!(repl.value("(in-ns 'app.view)"), "nil");
    assert_eq!(
        repl.eval("(defn bonus-label [] \"replaced\")"),
        ["#object[Function]", ";; ref 1"]
    );
    assert_eq!(
        repl.value("((fn [] (app.view/bonus-label)))"),
        "\"replaced\""
    );
}

#[cfg(light_native)]
/// An error thrown in the runtime comes back with its stack mapped to the
/// sources, of the REPL form and of a reloaded namespace, and is `*e` there;
/// an analysis error comes from the server, located, and runs nothing.
#[test]
fn errors_come_back_located() {
    let watch = Watch::start("dev-repl-errors");
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);
    let line = watch.append(
        "app/view.cljs",
        "(defn explode []\n  (throw (js/Error. \"kaboom\")))\n",
    );
    let error = repl.eval("(app.view/explode)");
    assert_eq!(
        error[0], "light-cljs: <stdin>.cljc:1:1: Error: kaboom",
        "{error:#?}"
    );
    let source = watch.dir.join("src/app/view.cljs");
    let frame = format!(
        "{}:{}:",
        light_cljs::canonical_path::canonicalize(&source)
            .unwrap()
            .display(),
        line + 1
    );
    assert!(error[1].contains(&frame), "{frame} in {error:#?}");
    assert!(
        error.last().unwrap().contains("(<stdin>.cljc:1:1)"),
        "{error:#?}"
    );
    assert_eq!(repl.value("(ex-message *e)"), "\"kaboom\"");
    let thrown = repl.eval("(throw (ex-info \"bad\" {:a 1}))");
    assert_eq!(
        thrown[0], "light-cljs: <stdin>.cljc:5:1: Error: bad",
        "{thrown:#?}"
    );
    assert!(
        thrown.iter().any(|line| line.contains("(<stdin>.cljc:5:")),
        "{thrown:#?}"
    );
    assert_eq!(thrown.last().unwrap(), "  data: {:a 1}");
    assert_eq!(
        repl.eval("(let [x] x)"),
        [
            "light-cljs: <stdin>.cljc:7:1: macro expansion: while expanding let: binding vector requires binding/initializer pairs"
        ]
    );
    // An analysis error does not change *e.
    assert_eq!(repl.value("(ex-message *e)"), "\"bad\"");
    let warned = repl.eval("(no-such-function 1)");
    assert_eq!(
        warned[0],
        "WARNING: <stdin>.cljc:11:2: Use of undeclared Var app.main/no-such-function [undeclared-var]"
    );
    assert!(
        warned[1].starts_with("light-cljs: <stdin>.cljc:11:1: TypeError"),
        "{warned:#?}"
    );
}

#[cfg(light_native)]
/// Forms go to the most recently connected runtime unless
/// `light.dev/select!` chose another; a save's load and what a REPL form
/// loads reach every runtime; each REPL connection has its own namespace.
#[test]
fn two_runtimes_and_selection() {
    let watch = Watch::start("dev-repl-runtimes");
    let first = watch.runtime();
    let second = watch.runtime();
    let mut repl = watch.repl(&[]);
    assert_eq!(
        repl.value("(light.dev/runtimes)"),
        format!(
            "[{{:id {}, :agent \"node\", :selected false}} {{:id {}, :agent \"node\", :selected true}}]",
            first.id, second.id
        )
    );
    assert_eq!(repl.value("(.-pid js/process)"), second.pid.to_string());
    assert_eq!(
        repl.value(&format!("(light.dev/select! {})", first.id)),
        first.id
    );
    assert_eq!(repl.value("(.-pid js/process)"), first.pid.to_string());
    // What a form loads goes to every runtime.
    assert_eq!(
        repl.eval("(require '[clojure.set :as set]) (set/union #{1} #{2})"),
        ["nil", "#{1 2}"]
    );
    // What a form loaded before it failed reaches the runtimes too: the
    // session counts it as loaded.
    let failed = repl.eval("(require 'clojure.walk 'no.such.namespace)");
    assert!(
        failed[0].starts_with("light-cljs: <stdin>.cljc:")
            && failed[0].contains("no.such.namespace"),
        "{failed:#?}"
    );
    assert_eq!(
        repl.value("(clojure.walk/keywordize-keys {\"a\" 1})"),
        "{:a 1}"
    );
    watch.append("app/view.cljs", "(defn shout [] \"HEY\")\n");
    assert_eq!(
        repl.value("[(app.view/shout) (set/union #{1} #{2})]"),
        "[\"HEY\" #{1 2}]"
    );
    assert_eq!(repl.value("(light.dev/select! nil)"), "nil");
    assert_eq!(repl.value("(.-pid js/process)"), second.pid.to_string());
    assert_eq!(
        repl.value(
            "[(app.view/shout) (set/union #{1} #{2}) (clojure.walk/keywordize-keys {\"a\" 1})]"
        ),
        "[\"HEY\" #{1 2} {:a 1}]"
    );
    let line = repl.line;
    assert_eq!(
        repl.eval("(light.dev/select! 7)"),
        [format!(
            "light-cljs: <stdin>.cljc:{line}:1: no runtime 7 is connected; (light.dev/runtimes) lists those that are"
        )]
    );
    // A namespace per connection.
    assert_eq!(repl.value("(in-ns 'app.state)"), "nil");
    let mut other = watch.repl(&[]);
    assert_eq!(other.value("(str *ns*)"), "\"app.main\"");
    assert_eq!(repl.value("(str *ns*)"), "\"app.state\"");
    // A chosen runtime that went away is not replaced by another.
    assert_eq!(
        repl.value(&format!("(light.dev/select! {})", first.id)),
        first.id
    );
    let first_id = first.id.clone();
    drop(first);
    let begun = Instant::now();
    loop {
        let listed = repl.value("(light.dev/runtimes)");
        if !listed.contains(&format!(":id {},", first_id)) {
            break;
        }
        assert!(begun.elapsed() < TIMEOUT, "{listed}");
        std::thread::sleep(Duration::from_millis(20));
    }
    let gone = repl.eval("(+ 1 2)");
    assert!(
        gone[0].contains(&format!(
            "runtime {first_id}, which (light.dev/select! {first_id}) chose, is not connected"
        )),
        "{gone:#?}"
    );
}

#[cfg(light_native)]
/// A session that closes takes its history out of the runtimes, and a
/// session belongs to one server: after a restart, a client of the old
/// server opens a new session rather than take another's, and a new session
/// does not get the history a surviving runtime kept for an old one.
#[test]
fn sessions_belong_to_one_server() {
    let mut watch = Watch::start("dev-repl-sessions");
    let _runtime = watch.runtime();
    let sessions = "(.-size (.. js/globalThis -__lightDev -repl -sessions))";
    let mut first = watch.repl(&[]);
    assert_eq!(first.value("42"), "42");
    let mut second = watch.repl(&[]);
    assert_eq!(second.value(sessions), "2");
    second.close();
    let begun = Instant::now();
    while first.value(sessions) != "1" {
        assert!(
            begun.elapsed() < TIMEOUT,
            "the closed session's history stayed"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    watch.restart();
    let mut third = watch.repl(&[]);
    let begun = Instant::now();
    while third.value("(light.dev/runtimes)") == "[]" {
        assert!(begun.elapsed() < TIMEOUT, "the runtime did not reconnect");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(third.value("[*1 *2 *3]"), "[nil nil nil]");
    assert_eq!(
        first.eval("*1"),
        [
            "light-cljs: the dev server forgot this REPL's session; a new one starts in app.main",
            "nil"
        ]
    );
}

#[cfg(light_native)]
/// A page cannot use the REPL endpoint: a request with an `Origin`, or
/// without a JSON content type, which a page could send to another site, is
/// refused.
#[test]
fn pages_cannot_evaluate() {
    let watch = Watch::start("dev-repl-pages");
    let post = |headers: &str| {
        let body = r#"{"op":"open"}"#;
        let mut stream = TcpStream::connect(&watch.address).unwrap();
        write!(
            stream,
            "POST /repl HTTP/1.1\r\nHost: {}\r\n{headers}Content-Length: {}\r\n\r\n{body}",
            watch.address,
            body.len()
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response.lines().next().unwrap().to_owned()
    };
    assert_eq!(
        post("Content-Type: application/json\r\nOrigin: http://example.com\r\n"),
        "HTTP/1.1 403 Forbidden"
    );
    assert_eq!(
        post("Content-Type: text/plain\r\n"),
        "HTTP/1.1 415 Unsupported Media Type"
    );
    assert_eq!(
        post("Content-Type: application/json\r\n"),
        "HTTP/1.1 200 OK"
    );
}

/// `light-cljs watch features` on a temporary copy of examples/features
/// (docs/build-configuration.md, "Several builds in one process"): a
/// `cljs-repl --connect` session starts bound to `:features`, in its entry,
/// `(light.dev/repl :features)` binds it there again, and an id the watch
/// does not run, or an argument that is not one keyword, is an exact error
/// that leaves the session as it was. A runtime of the build is listed with
/// it.
#[test]
fn watch_features_binds_its_sessions_with_light_dev_repl() {
    let (_dir, project) = file_watch::features("dev-repl-features");
    let mut watch =
        file_watch::Light::spawn(&project, &["watch", "features"], Some("{:http {:port 0}}"));
    let (address, _, _) = watch.serving();
    watch.until("[:features] built ");
    let mut runtime = file_watch::node_runtime(
        &project.join("out/dev"),
        &format!("http://{address}/events"),
        1_000_000,
    );
    let (_, hello) = runtime.until("message hello ");
    let id = &hello["message hello ".len()..];
    let mut repl = connect(&address, &[]);
    assert_eq!(
        repl.value("(light.dev/runtimes)"),
        format!("[{{:id {id}, :build :features, :agent \"node\", :selected true}}]")
    );
    assert_eq!(repl.value("(str *ns*)"), "\"app.main\"");
    assert_eq!(repl.value("(in-ns 'app.shared)"), "nil");
    assert_eq!(
        repl.value("(light.dev/repl :features)"),
        "[:selected :features]"
    );
    assert_eq!(repl.value("(str *ns*)"), "\"app.main\"");
    for (form, message) in [
        (
            "(light.dev/repl :nope)",
            "the watch runs no build :nope; its builds are :features",
        ),
        (
            "(light.dev/repl \"features\")",
            "light.dev/repl takes one build id, a keyword such as :app",
        ),
        (
            "(light.dev/repl)",
            "light.dev/repl takes one build id, a keyword such as :app",
        ),
        (
            "(light.dev/repl :features :features)",
            "light.dev/repl takes one build id, a keyword such as :app",
        ),
        (
            "(light.dev/repl :app/features)",
            "light.dev/repl takes one build id, a keyword such as :app",
        ),
    ] {
        let line = repl.line;
        assert_eq!(
            repl.eval(form),
            [format!("light-cljs: <stdin>.cljc:{line}:1: {message}")],
            "{form}"
        );
    }
    assert_eq!(repl.value("(str *ns*)"), "\"app.main\"");
}

#[cfg(light_native)]
/// A flag-only `watch` runs one unnamed build: `(light.dev/repl ...)` is
/// an exact error saying so, and `light.dev/runtimes` names no build.
#[test]
fn a_flag_only_watch_runs_no_named_builds() {
    let watch = Watch::start("dev-repl-unnamed");
    let runtime = watch.runtime();
    let mut repl = watch.repl(&[]);
    let line = repl.line;
    assert_eq!(
        repl.eval("(light.dev/repl :app)"),
        [format!(
            "light-cljs: <stdin>.cljc:{line}:1: the watch runs no named builds: light.dev/repl switches between the builds of light-cljs watch ID ..."
        )]
    );
    assert_eq!(
        repl.value("(light.dev/runtimes)"),
        format!("[{{:id {}, :agent \"node\", :selected true}}]", runtime.id)
    );
    // Called anywhere but as a form of its own, it throws in the runtime.
    let thrown = repl.eval("(do (light.dev/repl :app))");
    assert!(
        thrown[0].contains(
            "light.dev/repl is a command of the connected REPL: evaluate it as a form of its own"
        ),
        "{thrown:#?}"
    );
}

/// The Phase 3 test project, tests/fixtures/build-configuration/multi.
const MULTI: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/build-configuration/multi"
);

#[cfg(light_native)]
/// `light-cljs watch app worker` on a temporary copy of the multi fixture:
/// a `cljs-repl app --connect` session evaluates in the app's runtime, then after
/// `(light.dev/repl :worker)` in the worker's, in its entry namespace, then
/// back in the app's, with a form after the command in the same input,
/// each reading a Var only its build defines and its runtime's process ID.
#[test]
fn connected_repl_switches_between_app_and_worker() {
    let (_dir, project) = file_watch::project("dev-repl-multi", Path::new(MULTI));
    let mut watch = file_watch::Light::spawn(
        &project,
        &["watch", "app", "worker"],
        Some("{:http {:port 0} :nrepl false}"),
    );
    let (address, _, _) = watch.serving();
    watch.until("[:app] built ");
    watch.until("[:worker] built ");
    let runtime = |build: &str| {
        let mut runtime = file_watch::node_runtime(
            &project.join("out").join(build),
            &format!("http://{address}/{build}/events"),
            1_000_000,
        );
        runtime.until("message load replay ");
        runtime
    };
    let (app, worker) = (runtime("app"), runtime("worker"));
    let (app_pid, worker_pid) = (app.child.id(), worker.child.id());
    let mut repl = connect(&address, &["app"]);
    assert_eq!(
        repl.value("[app.build-info/built-by (.-pid js/process)]"),
        format!("[\"light-cljs\" {app_pid}]")
    );
    assert_eq!(
        repl.value("(light.dev/repl :worker)"),
        "[:selected :worker]"
    );
    assert_eq!(repl.value("(str *ns*)"), "\"app.worker\"");
    assert_eq!(
        repl.value("[(jobs/run 2) (.-pid js/process)]"),
        format!("[42 {worker_pid}]")
    );
    assert_eq!(
        repl.eval("(light.dev/repl :app) [app.build-info/built-by (.-pid js/process)]"),
        [
            "[:selected :app]".to_owned(),
            format!("[\"light-cljs\" {app_pid}]")
        ]
    );
    assert_eq!(repl.value("(str *ns*)"), "\"app.main\"");
}

/// `light-cljs ARGS` in `dir`, with `LIGHT_CLJS` set to `light_cljs` or
/// unset and `input` on its stdin: its exit code, stdout and stderr.
fn run_in(
    dir: &Path,
    args: &[&str],
    light_cljs: Option<&str>,
    input: &str,
) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    command
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match light_cljs {
        Some(text) => command.env("LIGHT_CLJS", text),
        None => command.env_remove("LIGHT_CLJS"),
    };
    let mut child = command.spawn().unwrap();
    // A client that exits before reading its input closes the pipe.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    (
        output.status.code(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[cfg(light_native)]
/// `light-cljs cljs-repl worker` (docs/build-configuration.md, "Commands")
/// against a running `watch app worker` of a temporary copy of the multi
/// fixture: it finds the watch by `.light-cljs/http.port`, and its session
/// starts bound to the worker, in its entry namespace, where a Var only the
/// worker's build has runs in the worker's runtime; `(light.dev/repl :app)`
/// still switches it. An id the file defines but the watch does not run is
/// an exact error naming the ids it does.
#[test]
fn cljs_repl_evaluates_in_the_named_build_of_a_running_watch() {
    let (_dir, project) = file_watch::project("dev-repl-cljs-repl", Path::new(MULTI));
    let light_cljs = "{:http {:port 0} :nrepl false}";
    let mut watch =
        file_watch::Light::spawn(&project, &["watch", "app", "worker"], Some(light_cljs));
    let (address, _, _) = watch.serving();
    watch.until("[:app] built ");
    watch.until("[:worker] built ");
    assert_eq!(
        fs::read_to_string(project.join(".light-cljs/http.port")).unwrap(),
        address.rsplit_once(':').unwrap().1
    );
    let runtime = |build: &str| {
        let mut runtime = file_watch::node_runtime(
            &project.join("out").join(build),
            &format!("http://{address}/{build}/events"),
            1_000_000,
        );
        runtime.until("message load replay ");
        runtime
    };
    let (app, worker) = (runtime("app"), runtime("worker"));
    let (app_pid, worker_pid) = (app.child.id(), worker.child.id());
    let mut repl = cljs_repl(&project, "worker", light_cljs);
    assert_eq!(repl.value("(str *ns*)"), "\"app.worker\"");
    assert_eq!(
        repl.value("[(jobs/run 2) (.-pid js/process)]"),
        format!("[42 {worker_pid}]")
    );
    assert_eq!(repl.value("(light.dev/repl :app)"), "[:selected :app]");
    assert_eq!(
        repl.value("[app.build-info/built-by (.-pid js/process)]"),
        format!("[\"light-cljs\" {app_pid}]")
    );
    repl.close();
    // The id may carry its colon, as the other commands' ids may, and the
    // file is found from a subdirectory.
    let mut repl = cljs_repl(&project.join("src"), ":worker", light_cljs);
    assert_eq!(repl.value("(.-pid js/process)"), worker_pid.to_string());
    repl.close();
    assert_eq!(
        run_in(&project, &["cljs-repl", "test"], Some(light_cljs), "(+ 1 2)\n"),
        (
            Some(1),
            String::new(),
            "light-cljs cljs-repl test: the watch runs no build :test; its builds are :app, :worker\n"
                .to_owned()
        )
    );
}

/// `light-cljs cljs-repl features` from the `app/` subdirectory of a
/// temporary copy of examples/features with `watch features` running: the
/// form on its stdin runs in the build's runtime, and only the value is
/// printed.
#[test]
fn cljs_repl_features_evaluates_from_a_subdirectory() {
    let (_dir, project) = file_watch::features("dev-repl-cljs-repl-features");
    let light_cljs = "{:http {:port 0}}";
    let mut watch = file_watch::Light::spawn(&project, &["watch", "features"], Some(light_cljs));
    let (address, _, _) = watch.serving();
    watch.until("[:features] built ");
    let mut runtime = file_watch::node_runtime(
        &project.join("out/dev"),
        &format!("http://{address}/events"),
        1_000_000,
    );
    runtime.until("message hello ");
    assert_eq!(
        run_in(
            &project.join("app"),
            &["cljs-repl", "features"],
            Some(light_cljs),
            "(+ 1 2)\n"
        ),
        (Some(0), "3\n".to_owned(), String::new())
    );
}

/// With a `:cache-root` of the file's own, the watch writes `http.port`
/// there and `cljs-repl` finds it; `--print-length` and `--print-level`
/// shape the values it prints.
#[test]
fn cljs_repl_reads_the_cache_root_and_takes_the_print_flags() {
    let (_dir, project) = file_watch::features("dev-repl-cljs-repl-root");
    let file = project.join("light-cljs.edn");
    let text = fs::read_to_string(&file).unwrap();
    let edited = text.replacen(
        "{:source-paths [\".\"]",
        "{:source-paths [\".\"]\n :cache-root \"state/light\"",
        1,
    );
    assert_ne!(edited, text);
    fs::write(&file, edited).unwrap();
    let light_cljs = "{:http {:port 0}}";
    let mut watch = file_watch::Light::spawn(&project, &["watch", "features"], Some(light_cljs));
    let (address, _, _) = watch.serving();
    watch.until("[:features] built ");
    assert_eq!(
        fs::read_to_string(project.join("state/light/http.port")).unwrap(),
        address.rsplit_once(':').unwrap().1
    );
    assert!(!project.join(".light-cljs/http.port").exists());
    let mut runtime = file_watch::node_runtime(
        &project.join("out/dev"),
        &format!("http://{address}/events"),
        1_000_000,
    );
    runtime.until("message hello ");
    assert_eq!(
        run_in(
            &project,
            &[
                "cljs-repl",
                "features",
                "--print-length",
                "3",
                "--print-level",
                "2"
            ],
            Some(light_cljs),
            "(vec (range 10))\n[1 [2 [3 [4]]]]\n"
        ),
        (
            Some(0),
            "[0 1 2 ...]\n[1 [2 #]]\n".to_owned(),
            // A value printed short also comes back as a reference.
            ";; ref 1\n;; ref 2\n".to_owned()
        )
    );
}

#[cfg(light_native)]
/// A `cljs-repl` session the server forgot, because the watch was started
/// again on its port, is opened again bound to the same build: the next
/// form runs in the new watch's worker.
#[test]
fn cljs_repl_rebinds_a_forgotten_session() {
    let (_dir, project) = file_watch::project("dev-repl-cljs-repl-restart", Path::new(MULTI));
    let start = |port: &str| {
        let light_cljs = format!("{{:http {{:port {port} :strict true}} :nrepl false}}");
        let mut watch =
            file_watch::Light::spawn(&project, &["watch", "app", "worker"], Some(&light_cljs));
        let (address, _, _) = watch.serving();
        watch.until("[:app] built ");
        watch.until("[:worker] built ");
        let mut worker = file_watch::node_runtime(
            &project.join("out/worker"),
            &format!("http://{address}/worker/events"),
            1_000_000,
        );
        worker.until("message load replay ");
        (watch, worker, address)
    };
    let (mut watch, worker, address) = start("0");
    let mut repl = cljs_repl(&project, "worker", "{}");
    assert_eq!(
        repl.value("(.-pid js/process)"),
        worker.child.id().to_string()
    );
    let _ = watch.child.kill();
    let _ = watch.child.wait();
    drop(worker);
    let (_watch, worker, again) = start(address.rsplit_once(':').unwrap().1);
    assert_eq!(again, address);
    assert_eq!(
        repl.eval("[(jobs/run 2) (.-pid js/process)]"),
        [
            "light-cljs: the dev server forgot this REPL's session; a new one starts in app.worker"
                .to_owned(),
            format!("[42 {}]", worker.child.id())
        ]
    );
    repl.close();
}

/// `cljs-repl`'s errors, exact, on a temporary copy of examples/features
/// with no watch running: an id the file does not define, no `http.port`,
/// an `http.port` naming a port nothing listens on or holding no port, and
/// the arguments it does not take. None of them writes a file.
#[test]
fn cljs_repl_errors() {
    let (_dir, project) = file_watch::features("dev-repl-cljs-repl-errors");
    let path = project.join("light-cljs.edn");
    let file = path.display();
    let no_watch = |words: &str| {
        format!(
            "light-cljs cljs-repl {words}: no watch is running for {file}; start one with light-cljs watch features\n"
        )
    };
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let port_file = project.join(".light-cljs/http.port");
    let cases: [(&[&str], Option<String>, String); 10] = [
        (
            &["cljs-repl", "nope"],
            None,
            format!(
                "light-cljs cljs-repl nope: {file} defines no build :nope; its builds are :features\n"
            ),
        ),
        (
            &["cljs-repl", "feature"],
            None,
            format!(
                "light-cljs cljs-repl feature: {file} defines no build :feature; did you mean :features? Its builds are :features\n"
            ),
        ),
        (&["cljs-repl", "features"], None, no_watch("features")),
        (&["cljs-repl", ":features"], None, no_watch(":features")),
        (
            &["cljs-repl", "features"],
            Some(closed.to_string()),
            no_watch("features"),
        ),
        (
            &["cljs-repl", "features"],
            Some("not a port".to_owned()),
            no_watch("features"),
        ),
        (
            &["cljs-repl"],
            None,
            format!("light-cljs cljs-repl: requires one build id; {file} defines :features\n"),
        ),
        (
            &["cljs-repl", "features", "features"],
            None,
            "light-cljs cljs-repl features features: takes one build id, the build the session is bound to; (light.dev/repl :ID) binds it to another\n".to_owned(),
        ),
        (
            &["cljs-repl", "features", "--engine", "v8"],
            None,
            "light-cljs cljs-repl features: --engine is not a flag of cljs-repl, which connects to a running watch; it takes --connect, --print-length and --print-level\n".to_owned(),
        ),
        (
            &["cljs-repl", "features", "--print-level", "x"],
            None,
            "light-cljs cljs-repl features: --print-level requires a nonnegative integer\n"
                .to_owned(),
        ),
    ];
    for (args, held, message) in cases {
        let _ = fs::remove_file(&port_file);
        if let Some(text) = &held {
            fs::create_dir_all(port_file.parent().unwrap()).unwrap();
            fs::write(&port_file, text).unwrap();
        }
        let before = file_watch::tree(&project);
        assert_eq!(
            run_in(&project, args, None, "(+ 1 2)\n"),
            (Some(1), String::new(), message),
            "{args:?} {held:?}"
        );
        assert_eq!(file_watch::tree(&project), before, "{args:?}");
    }
}

#[cfg(light_native)]
/// In a watch's REPL, a `clojure.X` require that no source provides loads
/// `cljs.X`, a source root's or a bundled library's, which both qualifiers
/// name, as `compile --entry` resolves it.
#[test]
fn repl_requires_fall_back_from_clojure_to_cljs_namespaces() {
    let watch = Watch::start("dev-repl-clojure-fallback");
    fs::create_dir_all(watch.dir.join("src/cljs")).unwrap();
    fs::write(
        watch.dir.join("src/cljs/foo.cljs"),
        "(ns cljs.foo) (def v 41)",
    )
    .unwrap();
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);
    assert_eq!(
        repl.value("(require '[clojure.reader :as r] '[clojure.foo :refer [v]])"),
        "nil"
    );
    assert_eq!(
        repl.value("[(r/read-string \"{:a 1}\") (clojure.reader/read-string \"2\") (cljs.reader/read-string \"3\") v clojure.foo/v cljs.foo/v]"),
        "[{:a 1} 2 3 41 41 41]"
    );
    // A `clojure.reader` source that appears later wins from then on.
    fs::create_dir_all(watch.dir.join("src/clojure")).unwrap();
    fs::write(
        watch.dir.join("src/clojure/reader.cljs"),
        "(ns clojure.reader) (defn read-string [s] (str \"own \" s))",
    )
    .unwrap();
    assert_eq!(repl.value("(require '[clojure.reader :as own])"), "nil");
    assert_eq!(
        repl.value("[(own/read-string \"1\") (clojure.reader/read-string \"2\") (cljs.reader/read-string \"3\")]"),
        "[\"own 1\" \"own 2\" 3]"
    );
}

#[cfg(light_native)]
/// In a watch's REPL, `clojure.test` and `cljs.test` both load the bundled
/// library, whose assertions and tests run in the connected runtime.
#[test]
fn repl_defines_and_runs_cljs_tests() {
    let watch = Watch::start("dev-repl-cljs-test");
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);
    assert_eq!(
        repl.value("(require '[clojure.test :as t :refer [deftest is]] '[cljs.test :as ct])"),
        "nil"
    );
    assert_eq!(
        repl.value("(do (deftest sums (is (= 4 (+ 2 2))) (is (= 5 (+ 2 2)))) :defined)"),
        ":defined"
    );
    assert_eq!(
        repl.value(
            "[(is (= 1 1)) (ct/is (thrown? :default (throw :x))) (some? (:test (meta #'sums)))]"
        ),
        "[true :x true]"
    );
    assert_eq!(
        repl.value(
            "(binding [*print-fn* (fn [& _])] (t/clear-env!) (t/test-var #'sums) (:report-counters (t/get-and-clear-env!)))"
        ),
        "{:test 1, :pass 1, :fail 1, :error 0}"
    );
}

#[cfg(light_native)]
/// In a watch's REPL, `clojure.pprint` and `cljs.pprint` both load the bundled
/// library, `cl-format` runs in the connected runtime, and `(pp)` pretty-prints
/// `*1`.
#[test]
fn repl_requires_cljs_pprint_and_pp_prints_star_1() {
    let watch = Watch::start("dev-repl-cljs-pprint");
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);
    assert_eq!(
        repl.value(
            "(require '[clojure.pprint :as pp :refer [pp cl-format]] '[cljs.pprint :as cp])"
        ),
        "nil"
    );
    assert_eq!(
        repl.value("[(cl-format nil \"~a is ~:r\" \"Bob\" 3) (cp/cl-format nil \"~@r\" 14)]"),
        "[\"Bob is third\" \"XIV\"]"
    );
    assert_eq!(
        repl.value("(sorted-map :alpha [1 2 3] :beta [4 5 6])"),
        "{:alpha [1 2 3], :beta [4 5 6]}"
    );
    assert_eq!(
        repl.value("(with-out-str (binding [pp/*print-right-margin* 20] (pp)))"),
        "\"{:alpha [1 2 3],\\n :beta [4 5 6]}\\n\""
    );
}

#[cfg(light_native)]
/// A flag-defined `watch` started on a port (no `light-cljs.edn`) can be
/// reached with `cljs-repl --connect 127.0.0.1:PORT` and evaluates forms in
/// its runtime, accepting `--print-length` and `--print-level`. Passing a
/// build id against an unnamed watch reports that the watch runs no named
/// builds.
#[test]
fn cljs_repl_connect_reaches_flag_defined_watch() {
    let dir = TempDir::new("dev-repl-connect-flag-watch");
    fs::create_dir_all(dir.join("src/app")).unwrap();
    fs::write(
        dir.join("src/app/main.cljs"),
        "(ns app.main)\n(defn greet [] \"from-flag-watch\")\n",
    )
    .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["watch", "--entry", "app.main", "--source-paths"])
        .arg(dir.join("src"))
        .arg("--out-dir")
        .arg(dir.join("dev"))
        .args(["--poll-ms", "20", "--serve", "0", "--no-cache"])
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let watch_lines = lines(child.stderr.take().unwrap());
    let _watch = Process(child);
    let (_, serving) = until(&watch_lines, "light-cljs: serving ", "watch");
    let address = serving
        .rsplit_once(" at http://")
        .and_then(|(_, url)| url.strip_suffix('/'))
        .unwrap_or_else(|| panic!("no address in {serving:?}"))
        .to_owned();
    assert!(address.starts_with("127.0.0.1:"), "{serving}");
    until(&watch_lines, "light-cljs: built ", "watch");

    let mut runtime = file_watch::node_runtime(
        &dir.join("dev"),
        &format!("http://{address}/events"),
        1_000_000,
    );
    runtime.until("message hello ");

    assert_eq!(
        run_in(
            &dir,
            &[
                "cljs-repl",
                "--connect",
                &address,
                "--print-length",
                "2",
                "--print-level",
                "2",
            ],
            None,
            "(+ 1 2)\n(greet)\n(vec (range 5))\n",
        ),
        (
            Some(0),
            "3\n\"from-flag-watch\"\n[0 1 ...]\n".to_owned(),
            ";; ref 1\n".to_owned(),
        )
    );
    assert_eq!(
        run_in(
            &dir,
            &["cljs-repl", "app", "--connect", &address],
            None,
            "(+ 1 2)\n",
        ),
        (
            Some(1),
            String::new(),
            "light-cljs cljs-repl app: the watch runs no named builds: light.dev/repl switches between the builds of light-cljs watch ID ...\n".to_owned(),
        )
    );
}

#[cfg(light_native)]
/// Against a watch running several builds, `cljs-repl --connect HOST:PORT`
/// without a build id refuses and lists the builds the watch runs; with a
/// build id (before or after `--connect`, with or without its colon) it binds
/// directly to that build without reading `light-cljs.edn`.
#[test]
fn cljs_repl_connect_multi_build_requires_id_and_binds_by_address() {
    let (_dir, project) = file_watch::project("dev-repl-connect-multi", Path::new(MULTI));
    let mut watch = file_watch::Light::spawn(
        &project,
        &["watch", "app", "worker"],
        Some("{:http {:port 0} :nrepl false}"),
    );
    let (address, _, _) = watch.serving();
    watch.until("[:app] built ");
    watch.until("[:worker] built ");
    let mut worker = file_watch::node_runtime(
        &project.join("out/worker"),
        &format!("http://{address}/worker/events"),
        1_000_000,
    );
    worker.until("message load replay ");

    // Run from an unrelated directory containing an invalid light-cljs.edn to
    // prove --connect never reads the file.
    let outside = TempDir::new("dev-repl-connect-outside");
    fs::write(outside.join("light-cljs.edn"), "{:broken").unwrap();

    assert_eq!(
        run_in(
            &outside,
            &["cljs-repl", "--connect", &address],
            None,
            "(+ 1 2)\n"
        ),
        (
            Some(1),
            String::new(),
            format!(
                "light-cljs cljs-repl: the watch at {address} runs several builds (:app, :worker); pass a build id\n"
            ),
        )
    );
    for args in [
        vec!["cljs-repl", "worker", "--connect", &address],
        vec!["cljs-repl", "--connect", &address, ":worker"],
    ] {
        assert_eq!(
            run_in(&outside, &args, None, "[(str *ns*) (jobs/run 2)]\n"),
            (Some(0), "[\"app.worker\" 42]\n".to_owned(), String::new()),
            "{args:?}"
        );
    }
    assert_eq!(
        run_in(&outside, &["cljs-repl", "--connect"], None, ""),
        (
            Some(1),
            String::new(),
            "light-cljs cljs-repl: --connect requires HOST:PORT\n".to_owned(),
        )
    );
    assert_eq!(
        run_in(
            &outside,
            &["cljs-repl", ":", "--connect", &address],
            None,
            ""
        ),
        (
            Some(1),
            String::new(),
            "light-cljs cljs-repl :: build id cannot be empty\n".to_owned(),
        )
    );
    assert_eq!(
        run_in(
            &outside,
            &["cljs-repl", "app", "worker", "--connect", &address],
            None,
            ""
        ),
        (
            Some(1),
            String::new(),
            "light-cljs cljs-repl app worker: takes one build id, the build the session is bound to; (light.dev/repl :ID) binds it to another\n".to_owned(),
        )
    );
    let (code, stdout, stderr) = run_in(&outside, &["repl", "--connect", &address], None, "");
    assert_eq!(code, Some(1));
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("cljs-repl --connect HOST:PORT"),
        "expected migration hint in stderr, got: {stderr:?}"
    );
    let (code, stdout, stderr) = run_in(&outside, &["--repl", "--connect", &address], None, "");
    assert_eq!(code, Some(1));
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("unknown flag: --repl"),
        "expected unknown flag in stderr, got: {stderr:?}"
    );
}

/// `cljs-repl --connect` bounds its open request so connecting to a listener
/// that accepts and never replies (such as an nREPL port) fails with a clear
/// timeout error instead of hanging forever.
#[test]
fn cljs_repl_connect_times_out_when_server_never_replies() {
    let dir = TempDir::new("dev-repl-connect-timeout");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (done_tx, done_rx) = channel();
    let accept = std::thread::spawn(move || {
        let _accepted = listener.accept();
        let _ = done_rx.recv();
    });
    let result = run_in(&dir, &["cljs-repl", "--connect", &address], None, "");
    let _ = done_tx.send(());
    let _ = accept.join();
    assert_eq!(
        result,
        (
            Some(1),
            String::new(),
            format!("light-cljs cljs-repl: no light-cljs dev server answered at {address}\n"),
        )
    );
}

/// `cljs-repl --connect` rejects a repeated `--connect` flag, a missing port,
/// and an unresolvable host with clear errors.
#[test]
fn cljs_repl_connect_address_and_flag_errors() {
    let dir = TempDir::new("dev-repl-connect-errors");
    assert_eq!(
        run_in(
            &dir,
            &[
                "cljs-repl",
                "--connect",
                "127.0.0.1:1",
                "--connect",
                "127.0.0.1:2",
            ],
            None,
            "",
        ),
        (
            Some(1),
            String::new(),
            "light-cljs cljs-repl: --connect may only be given once\n".to_owned(),
        )
    );
    let (code, stdout, stderr) = run_in(&dir, &["cljs-repl", "--connect", "127.0.0.1"], None, "");
    assert_eq!(code, Some(1));
    assert_eq!(stdout, "");
    assert!(
        stderr.starts_with("light-cljs cljs-repl: cannot open a REPL session at 127.0.0.1: "),
        "unexpected missing-port error: {stderr:?}"
    );
    let (code, stdout, stderr) = run_in(
        &dir,
        &["cljs-repl", "--connect", "nonexistent.invalid:9630"],
        None,
        "",
    );
    assert_eq!(code, Some(1));
    assert_eq!(stdout, "");
    assert!(
        stderr.starts_with(
            "light-cljs cljs-repl: cannot open a REPL session at nonexistent.invalid:9630: "
        ),
        "unexpected unknown-host error: {stderr:?}"
    );
}

#[cfg(light_native)]
/// A REPL command form (`light.dev/*`) containing an unreachable `:lcljs`
/// reader branch reports its `unreachable-reader-branch` warning on that
/// command's response (for both valid and invalid command forms) and does not
/// carry it onto the following form.
#[test]
fn repl_command_form_reports_unreachable_reader_branch_without_leaking() {
    let watch = Watch::start("dev-repl-cmd-warning");
    let runtime = watch.runtime();
    let mut repl = watch.repl(&[]);

    let warned = repl.eval("#?(:cljs (light.dev/runtimes) :lcljs nil)");
    assert_eq!(warned.len(), 2, "{warned:#?}");
    assert_eq!(
        warned[0],
        "WARNING: <stdin>.cljc:1:31: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch]"
    );
    assert_eq!(
        warned[1],
        format!("[{{:id {}, :agent \"node\", :selected true}}]", runtime.id)
    );
    assert_eq!(repl.eval("(+ 1 2)"), ["3"]);

    let bad = repl.eval("#?(:default (light.dev/select! :bad) :lcljs nil)");
    assert_eq!(bad.len(), 2, "{bad:#?}");
    assert!(
        bad[0].contains("[unreachable-reader-branch]")
            && bad[0].contains("after :default is never read"),
        "{bad:#?}"
    );
    assert!(bad[1].starts_with("light-cljs: <stdin>.cljc:"), "{bad:#?}");
    assert_eq!(repl.eval("(+ 3 4)"), ["7"]);
}

#[cfg(light_native)]
/// In a watch's connected REPL, requiring `clojure.core.protocols`,
/// `clojure.datafy`, `clojure.data`, `clojure.zip`, `cljs.math`, and
/// `clojure.math` after startup loads each bundled namespace and runs its
/// functions in the connected runtime.
#[test]
fn repl_requires_and_calls_bundled_standard_namespaces_after_startup() {
    let watch = Watch::start("dev-repl-standard-namespaces");
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);
    // Evaluate a plain form first so the requires below run after startup.
    assert_eq!(repl.value("(+ 1 2)"), "3");
    assert_eq!(
        repl.value(
            "(require '[clojure.core.protocols :as p] \
                      '[clojure.datafy :as d] \
                      '[clojure.data :as data] \
                      '[clojure.zip :as z] \
                      '[cljs.math :as cm] \
                      '[clojure.math :as m])"
        ),
        "nil"
    );
    assert_eq!(
        repl.eval(
            "(defrecord Box [x] \
               p/Datafiable (datafy [_] {:x x}) \
               p/Navigable (nav [_ k v] [:nav k v]))"
        ),
        ["app.main/Box", ";; ref 1"]
    );
    assert_eq!(
        repl.value(
            "(let [b (->Box 5) df (d/datafy b)] \
               [df (identical? b (:clojure.datafy/obj (meta df))) (d/nav b :x 5) (d/datafy (atom :ok))])"
        ),
        "[{:x 5} true [:nav :x 5] [:ok]]"
    );
    assert_eq!(
        repl.value("(data/diff {:a 1 :b [1 2 3]} {:a 1 :b [1 5]})"),
        "({:b [nil 2 3]} {:b [nil 5]} {:b [1], :a 1})"
    );
    assert_eq!(
        repl.value("(-> (z/vector-zip [1 [2 3]]) z/down z/right z/down (z/edit * 10) z/root)"),
        "[1 [20 3]]"
    );
    assert_eq!(
        repl.value("[(cm/sqrt 16) (m/floor-div 7 2) (= #'clojure.math/E #'cljs.math/E)]"),
        "[4 3 true]"
    );
}

#[cfg(light_native)]
/// Connected REPL with `.lcljs` and two-file namespaces (warm-cached startup):
/// - `(in-ns 'app.two)` sees definitions, macros, and aliases from BOTH halves;
/// - Var `:file` metadata names the right half;
/// - Runtime error stack traces map frames from each half to its own file & line;
/// - `(require '[app.late :as late])` and `:reload` load/reload both halves;
/// - Errors in either half during require/reload report against the right file.
#[test]
fn repl_in_ns_require_reload_stacks_and_errors_for_two_file_namespaces() {
    let dir = TempDir::new("dev-repl-two-file");
    let src = dir.join("src");
    fs::create_dir_all(src.join("app")).unwrap();
    fs::write(
        src.join("app/helper.cljs"),
        "(ns app.helper)\n(def h-val \"from-helper\")\n",
    )
    .unwrap();
    fs::write(
        src.join("app/other.lcljs"),
        "(ns app.other)\n(def o-val #?(:lcljs \"from-other\" :cljs \"wrong\"))\n",
    )
    .unwrap();
    fs::write(
        src.join("app/two.cljc"),
        "(ns app.two (:require [app.helper :as h]))\n\
         (defmacro wrap-pair [x] `(vector \"macro\" ~x))\n\
         (defn cljc-fn [] h/h-val)\n\
         (defn cljc-throw []\n\
           (throw (js/Error. \"cljc-boom\")))\n",
    )
    .unwrap();
    fs::write(
        src.join("app/two.lcljs"),
        "(ns app.two (:require [app.other :as o]))\n\
         (defn rt-fn [] (wrap-pair #?(:lcljs o/o-val :cljs \"wrong\")))\n\
         (defn rt-throw []\n\
           (throw (js/Error. \"rt-boom\")))\n",
    )
    .unwrap();
    fs::write(
        src.join("app/main.lcljs"),
        "(ns app.main (:require [app.two :as two]))\n\
         (defn start [] (js/console.log (two/cljc-fn)))\n\
         start\n",
    )
    .unwrap();

    // Start with a persistent cache and restart warm so `DevSession::install`
    // must merge both halves' `ns` forms (aliases `h` and `o`).
    let cache = dir.join("cache").to_str().unwrap().to_owned();
    let args = vec!["--cache-dir".to_owned(), cache];
    let (process, lines, address) = Watch::spawn(&dir, "0", &args);
    let mut watch = Watch {
        dir,
        process,
        lines,
        address,
        args,
    };
    watch.restart();

    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);

    // 1. `(in-ns 'app.two)` sees defs, macros, and aliases from BOTH halves.
    assert_eq!(repl.value("(in-ns 'app.two)"), "nil");
    assert_eq!(repl.value("(cljc-fn)"), "\"from-helper\"");
    assert_eq!(repl.value("(rt-fn)"), "[\"macro\" \"from-other\"]");
    assert_eq!(
        repl.value("(wrap-pair h/h-val)"),
        "[\"macro\" \"from-helper\"]"
    );
    assert_eq!(
        repl.value("[h/h-val o/o-val]"),
        "[\"from-helper\" \"from-other\"]"
    );

    // 2. Var `:file` metadata names the right half.
    let cljc_file = repl.value("(:file (meta #'cljc-fn))");
    assert!(
        cljc_file.replace("\\\\", "/").contains("app/two.cljc"),
        "{cljc_file}"
    );
    let rt_file = repl.value("(:file (meta #'rt-fn))");
    assert!(
        rt_file.replace("\\\\", "/").contains("app/two.lcljs"),
        "{rt_file}"
    );

    // 3. Mapped error stack traces name `app/two.cljc:5` and `app/two.lcljs:4`.
    let cljc_err = repl.eval("(cljc-throw)");
    assert!(
        cljc_err
            .iter()
            .any(|l| l.replace('\\', "/").contains("app/two.cljc:5:")),
        "expected mapped stack naming app/two.cljc:5, got {cljc_err:#?}"
    );
    let rt_err = repl.eval("(rt-throw)");
    assert!(
        rt_err
            .iter()
            .any(|l| l.replace('\\', "/").contains("app/two.lcljs:4:")),
        "expected mapped stack naming app/two.lcljs:4, got {rt_err:#?}"
    );

    // 4. Require and reload an unrequired two-file namespace `app.late`.
    let late_cljc = watch.dir.join("src/app/late.cljc");
    let late_lcljs = watch.dir.join("src/app/late.lcljs");
    fs::write(
        &late_cljc,
        "(ns app.late)\n(defmacro tag-late [x] `(str \"v1:\" ~x))\n(def cljc-v 1)\n",
    )
    .unwrap();
    fs::write(
        &late_lcljs,
        "(ns app.late)\n(defn show [] (tag-late #?(:lcljs cljc-v :cljs 0)))\n",
    )
    .unwrap();
    assert_eq!(repl.value("(require '[app.late :as late])"), "nil");
    assert_eq!(repl.value("(late/show)"), "\"v1:1\"");

    // Edit `app/late.cljc` and reload via REPL `(require '[app.late :as late] :reload)`.
    fs::write(
        &late_cljc,
        "(ns app.late)\n(defmacro tag-late [x] `(str \"v2:\" ~x))\n(def cljc-v 2)\n",
    )
    .unwrap();
    assert_eq!(repl.value("(require '[app.late :as late] :reload)"), "nil");
    assert_eq!(repl.value("(late/show)"), "\"v2:2\"");

    // 5. Errors during reload report against the failing half's file.
    fs::write(&late_cljc, "(ns app.late)\n(defn broken [\n").unwrap();
    let bad_cljc = repl.eval("(require '[app.late :as late] :reload)");
    assert!(
        bad_cljc
            .iter()
            .any(|l| l.replace('\\', "/").contains("app/late.cljc")),
        "expected error naming app/late.cljc, got {bad_cljc:#?}"
    );
    fs::write(
        &late_cljc,
        "(ns app.late)\n(defmacro tag-late [x] `(str \"v3:\" ~x))\n(def cljc-v 3)\n",
    )
    .unwrap();
    fs::write(&late_lcljs, "(ns app.late)\n(defn show [\n").unwrap();
    let bad_lcljs = repl.eval("(require '[app.late :as late] :reload)");
    assert!(
        bad_lcljs
            .iter()
            .any(|l| l.replace('\\', "/").contains("app/late.lcljs")),
        "expected error naming app/late.lcljs, got {bad_lcljs:#?}"
    );
}

#[cfg(light_native)]
/// Requiring and `:reload`ing a two-file namespace in the connected REPL with
/// `--warnings` reports each `unreachable-reader-branch` (in `ns` or either
/// half's body) and each `undeclared-var` from `.cljc` exactly once.
#[test]
fn repl_reload_two_file_namespace_reports_each_warning_once() {
    let dir = TempDir::new("dev-repl-two-file-warnings");
    let src = dir.join("src");
    fs::create_dir_all(src.join("app")).unwrap();
    fs::write(src.join("app/dep.cljs"), "(ns app.dep)\n(def d 1)\n").unwrap();
    fs::write(
        src.join("app/main.lcljs"),
        "(ns app.main)\n(defn start [] :ok)\nstart\n",
    )
    .unwrap();

    let args = vec!["--no-cache".to_owned(), "--warnings".to_owned()];
    let (process, lines, address) = Watch::spawn(&dir, "0", &args);
    let watch = Watch {
        dir,
        process,
        lines,
        address,
        args,
    };
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);

    let warned_cljc = watch.dir.join("src/app/warned.cljc");
    let warned_lcljs = watch.dir.join("src/app/warned.lcljs");
    fs::write(
        &warned_cljc,
        "(ns app.warned #?(:cljs (:require [app.dep :as d]) :lcljs (:require [app.dep :as d])))\n\
         (defn half-c [] #?(:cljs \"cc\" :lcljs \"ll\"))\n\
         (defn bad-c [] missing-cljc-var)\n",
    )
    .unwrap();
    fs::write(
        &warned_lcljs,
        "(ns app.warned)\n\
         (defn half-r [] #?(:cljs \"rr\" :lcljs \"ll\"))\n",
    )
    .unwrap();

    let check_warnings = |lines: &[String]| {
        let warnings: Vec<_> = lines
            .iter()
            .filter(|line| line.starts_with("WARNING:"))
            .map(|line| line.replace('\\', "/"))
            .collect();
        assert_eq!(warnings.len(), 4, "{warnings:#?}");
        assert_eq!(
            warnings
                .iter()
                .filter(|l| l.contains("app/warned.cljc:1:")
                    && l.contains("[unreachable-reader-branch]"))
                .count(),
            1,
            "{warnings:#?}"
        );
        assert_eq!(
            warnings
                .iter()
                .filter(|l| l.contains("app/warned.cljc:2:")
                    && l.contains("[unreachable-reader-branch]"))
                .count(),
            1,
            "{warnings:#?}"
        );
        assert_eq!(
            warnings
                .iter()
                .filter(|l| l.contains("app/warned.cljc:3:") && l.contains("[undeclared-var]"))
                .count(),
            1,
            "{warnings:#?}"
        );
        assert_eq!(
            warnings
                .iter()
                .filter(|l| l.contains("app/warned.lcljs:2:")
                    && l.contains("[unreachable-reader-branch]"))
                .count(),
            1,
            "{warnings:#?}"
        );
    };

    let first = repl.eval("(require '[app.warned :as w])");
    check_warnings(&first);
    assert_eq!(repl.value("[(w/half-c) (w/half-r)]"), "[\"cc\" \"rr\"]");

    let cljc_orig = fs::read_to_string(&warned_cljc).unwrap();
    fs::write(&warned_cljc, cljc_orig.replace("\"cc\"", "\"cc2\"")).unwrap();
    let reloaded = repl.eval("(require '[app.warned :as w] :reload)");
    check_warnings(&reloaded);
    assert_eq!(repl.value("[(w/half-c) (w/half-r)]"), "[\"cc2\" \"rr\"]");
}

#[cfg(light_native)]
/// Connected REPL `:reload` and `watch` reload unbind Vars deleted or renamed
/// in one-file and two-file namespaces, fail callers as on a fresh start,
/// emit `undeclared-var` again, and keep Vars defined only at the REPL.
#[test]
fn repl_reload_and_watch_unbind_deleted_vars_and_keep_repl_defs() {
    let watch = Watch::start("dev-repl-unbind-vars");
    let _runtime = watch.runtime();
    let mut repl = watch.repl(&[]);

    // 1. One-file REPL `:reload` on `app.late` (not in watch's build graph).
    let late_path = watch.dir.join("src/app/late.cljs");
    fs::write(
        &late_path,
        "(ns app.late)\n\
         (defn gone [] \"old\")\n\
         (defn rename-me [] \"v1\")\n\
         (defn keep-me [] \"kept\")\n",
    )
    .unwrap();
    assert_eq!(repl.value("(require '[app.late :as late])"), "nil");
    assert_eq!(
        repl.value("[(late/gone) (late/rename-me) (late/keep-me)]"),
        "[\"old\" \"v1\" \"kept\"]"
    );
    // Define a Var at the REPL in `app.late` (not in `app/late.cljs`).
    assert_eq!(repl.value("(in-ns 'app.late)"), "nil");
    assert_eq!(repl.value("(def repl-only 123)"), "123");
    assert_eq!(repl.value("(in-ns 'app.main)"), "nil");
    // Capture a caller before reload.
    repl.eval("(defn call-late-gone [] (late/gone))");
    assert_eq!(repl.value("(call-late-gone)"), "\"old\"");

    // Delete `gone` and rename `rename-me` -> `renamed`, then `:reload`.
    fs::write(
        &late_path,
        "(ns app.late)\n\
         (defn renamed [] \"v2\")\n\
         (defn keep-me [] \"kept\")\n",
    )
    .unwrap();
    assert_eq!(repl.value("(require '[app.late :as late] :reload)"), "nil");
    // Caller fails with TypeError, just like calling an undefined Var on a fresh start.
    let err = repl.eval("(call-late-gone)");
    assert!(
        err.iter().any(|l| l.contains("TypeError:")),
        "expected TypeError calling deleted Var, got {err:#?}"
    );
    let fresh_err = repl.eval("(never-defined-repl-fn)");
    assert!(
        fresh_err.iter().any(|l| l.contains("TypeError:")),
        "expected TypeError on fresh undefined Var, got {fresh_err:#?}"
    );
    // Direct call emits `undeclared-var` warning and fails.
    let direct_gone = repl.eval("(late/gone)");
    assert!(
        direct_gone
            .iter()
            .any(|l| l.contains("Use of undeclared Var app.late/gone [undeclared-var]"))
            && direct_gone.iter().any(|l| l.contains("TypeError:")),
        "expected undeclared-var + TypeError for late/gone, got {direct_gone:#?}"
    );
    let direct_renamed = repl.eval("(late/rename-me)");
    assert!(
        direct_renamed
            .iter()
            .any(|l| l.contains("Use of undeclared Var app.late/rename-me [undeclared-var]"))
            && direct_renamed.iter().any(|l| l.contains("TypeError:")),
        "expected undeclared-var + TypeError for late/rename-me, got {direct_renamed:#?}"
    );
    // Renamed Var, kept Var, and REPL-only Var all work with no warnings.
    assert_eq!(
        repl.eval("[(exists? late/gone) (exists? late/rename-me)]")
            .last()
            .map(String::as_str),
        Some("[false false]")
    );
    assert_eq!(
        repl.value("[(late/renamed) (late/keep-me) late/repl-only]"),
        "[\"v2\" \"kept\" 123]"
    );

    // Mid-file analysis error during REPL `:reload`: changing `keep-me` from
    // 0-arg to 2-arg and defining `partial-new` before a later failing form
    // must leave both the compiler and running page on the previous 0-arg
    // `keep-me`, with `partial-new` absent.
    fs::write(
        &late_path,
        "(ns app.late)\n\
         (defn keep-me [x y] (+ x y))\n\
         (def partial-new 99)\n\
         (defn broken [x] (recur))\n",
    )
    .unwrap();
    let mid_err = repl.eval("(require '[app.late :as late] :reload)");
    assert!(
        mid_err.iter().any(|l| l.contains("recur")),
        "expected mid-file analysis error, got {mid_err:#?}"
    );
    assert_eq!(
        repl.value("[(late/keep-me) (late/renamed)]"),
        "[\"kept\" \"v2\"]"
    );
    let bad_arity = repl.eval("(late/keep-me 1 2)");
    assert!(
        bad_arity.iter().any(|l| l.contains("[fn-arity]")),
        "compiler must keep restored 0-arg arity after failed reload: {bad_arity:#?}"
    );
    assert_eq!(
        repl.eval("(exists? late/partial-new)")
            .last()
            .map(String::as_str),
        Some("false")
    );
    let partial_use = repl.eval("late/partial-new");
    assert!(
        partial_use
            .iter()
            .any(|l| l.contains("Use of undeclared Var app.late/partial-new [undeclared-var]")),
        "{partial_use:#?}"
    );

    // Mid-file runtime throw during connected page REPL `:reload`: forms before
    // the throw run in the page while forms after the throw do not; calling
    // Vars afterwards observes the executed definition and previous untouched
    // definitions, and a clean `:reload` recovers.
    fs::write(
        &late_path,
        "(ns app.late)\n\
         (defn renamed [] \"before-throw\")\n\
         (throw (ex-info \"reload-runtime-boom\" {}))\n\
         (defn keep-me [] \"after-throw\")\n",
    )
    .unwrap();
    let rt_throw = repl.eval("(require '[app.late :as late] :reload)");
    assert!(
        rt_throw.iter().any(|l| l.contains("reload-runtime-boom")),
        "expected mid-file runtime throw from page, got {rt_throw:#?}"
    );
    assert_eq!(
        repl.value("[(late/renamed) (late/keep-me) late/repl-only]"),
        "[\"before-throw\" \"kept\" 123]"
    );

    // Delete ALL defs from `app/late.cljs` (only `(ns app.late)` remains):
    // file Vars are gone, REPL-only Var is still kept.
    fs::write(&late_path, "(ns app.late)\n").unwrap();
    assert_eq!(repl.value("(require '[app.late :as late] :reload)"), "nil");
    assert_eq!(
        repl.eval("[(exists? late/renamed) (exists? late/keep-me)]")
            .last()
            .map(String::as_str),
        Some("[false false]")
    );
    assert_eq!(repl.value("late/repl-only"), "123");

    // 2. Two-file REPL `:reload` on `app.two` (`.cljc` + `.lcljs`).
    let two_cljc = watch.dir.join("src/app/two.cljc");
    let two_lcljs = watch.dir.join("src/app/two.lcljs");
    fs::write(
        &two_cljc,
        "(ns app.two)\n\
         (defn cljc-gone [] \"cg\")\n\
         (defn cljc-kept [] \"ck\")\n",
    )
    .unwrap();
    fs::write(
        &two_lcljs,
        "(ns app.two)\n\
         (defn rt-gone [] #?(:lcljs \"rg\" :cljs \"wrong\"))\n\
         (defn rt-kept [] #?(:lcljs \"rk\" :cljs \"wrong\"))\n",
    )
    .unwrap();
    assert_eq!(repl.value("(require '[app.two :as two])"), "nil");
    assert_eq!(repl.value("(in-ns 'app.two)"), "nil");
    assert_eq!(repl.value("(def two-repl-only :kept)"), ":kept");
    assert_eq!(repl.value("(in-ns 'app.main)"), "nil");
    assert_eq!(
        repl.value(
            "[(two/cljc-gone) (two/cljc-kept) (two/rt-gone) (two/rt-kept) two/two-repl-only]"
        ),
        "[\"cg\" \"ck\" \"rg\" \"rk\" :kept]"
    );
    // Delete `cljc-gone` from the compile-time half.
    fs::write(&two_cljc, "(ns app.two)\n(defn cljc-kept [] \"ck\")\n").unwrap();
    assert_eq!(repl.value("(require '[app.two :as two] :reload)"), "nil");
    let gone_cljc = repl.eval("(two/cljc-gone)");
    assert!(
        gone_cljc
            .iter()
            .any(|l| l.contains("Use of undeclared Var app.two/cljc-gone [undeclared-var]"))
            && gone_cljc.iter().any(|l| l.contains("TypeError:")),
        "{gone_cljc:#?}"
    );
    assert_eq!(
        repl.eval("(exists? two/cljc-gone)")
            .last()
            .map(String::as_str),
        Some("false")
    );
    assert_eq!(
        repl.value("[(two/cljc-kept) (two/rt-gone) (two/rt-kept) two/two-repl-only]"),
        "[\"ck\" \"rg\" \"rk\" :kept]"
    );
    // Delete `rt-gone` from the runtime half.
    fs::write(
        &two_lcljs,
        "(ns app.two)\n(defn rt-kept [] #?(:lcljs \"rk\" :cljs \"wrong\"))\n",
    )
    .unwrap();
    assert_eq!(repl.value("(require '[app.two :as two] :reload)"), "nil");
    let gone_rt = repl.eval("(two/rt-gone)");
    assert!(
        gone_rt
            .iter()
            .any(|l| l.contains("Use of undeclared Var app.two/rt-gone [undeclared-var]"))
            && gone_rt.iter().any(|l| l.contains("TypeError:")),
        "{gone_rt:#?}"
    );
    assert_eq!(
        repl.eval("(exists? two/rt-gone)")
            .last()
            .map(String::as_str),
        Some("false")
    );
    assert_eq!(
        repl.value("[(two/cljc-kept) (two/rt-kept) two/two-repl-only]"),
        "[\"ck\" \"rk\" :kept]"
    );

    // 3. Watch reload keeps a REPL-defined Var in `app.state` while unbinding a
    //    deleted file-defined Var from `app/state.cljs`, and rolls back a
    //    mid-file analysis error without desynchronizing compiler and runtime.
    let state_orig = fs::read_to_string(watch.dir.join("src/app/state.cljs")).unwrap();
    watch.append("app/state.cljs", "(defn temp-file-fn [] \"temp\")\n");
    assert_eq!(repl.value("(app.state/temp-file-fn)"), "\"temp\"");
    assert_eq!(repl.value("(in-ns 'app.state)"), "nil");
    assert_eq!(repl.value("(def repl-bonus 77)"), "77");
    assert_eq!(repl.value("(in-ns 'app.main)"), "nil");
    // Mid-file analysis error in watch reload: change `temp-file-fn` from 0-arg
    // to 2-arg and define `partial-watch-var` before a failing `recur`.
    let state_broken = format!(
        "{state_orig}\n(defn temp-file-fn [x y] (+ x y))\n(def partial-watch-var 99)\n(defn broken [x] (recur))\n"
    );
    let (_, broken_step) = watch.save("app/state.cljs", &state_broken);
    assert!(broken_step.contains("app.state failed"), "{broken_step}");
    assert_eq!(repl.value("(app.state/temp-file-fn)"), "\"temp\"");
    let watch_bad_arity = repl.eval("(app.state/temp-file-fn 1 2)");
    assert!(
        watch_bad_arity.iter().any(|l| l.contains("[fn-arity]")),
        "watch rollback must restore 0-arg arity in compiler: {watch_bad_arity:#?}"
    );
    assert_eq!(
        repl.eval("(exists? app.state/partial-watch-var)")
            .last()
            .map(String::as_str),
        Some("false")
    );
    let watch_partial = repl.eval("app.state/partial-watch-var");
    assert!(
        watch_partial
            .iter()
            .any(|l| l
                .contains("Use of undeclared Var app.state/partial-watch-var [undeclared-var]")),
        "{watch_partial:#?}"
    );
    // Delete `temp-file-fn` by restoring original `app/state.cljs` and wait for watch reload.
    file_watch::save(&watch.dir.join("src/app/state.cljs"), &state_orig);
    until(&watch.lines, "light-cljs: recompiled app.state", "watch");
    let deleted_state = repl.eval("(app.state/temp-file-fn)");
    assert!(
        deleted_state
            .iter()
            .any(|l| l.contains("Use of undeclared Var app.state/temp-file-fn [undeclared-var]"))
            && deleted_state.iter().any(|l| l.contains("TypeError:")),
        "{deleted_state:#?}"
    );
    assert_eq!(
        repl.eval("(exists? app.state/temp-file-fn)")
            .last()
            .map(String::as_str),
        Some("false")
    );
    assert_eq!(repl.value("app.state/repl-bonus"), "77");
    // Defining `temp-file-fn` at the REPL after it was deleted from the file is
    // kept across a subsequent watch save of `app/state.cljs`.
    assert_eq!(repl.value("(in-ns 'app.state)"), "nil");
    assert_eq!(
        repl.value("(def temp-file-fn \"from-repl\")"),
        "\"from-repl\""
    );
    assert_eq!(repl.value("(in-ns 'app.main)"), "nil");
    file_watch::save(
        &watch.dir.join("src/app/state.cljs"),
        &format!("{state_orig}\n;; touch\n"),
    );
    until(&watch.lines, "light-cljs: recompiled app.state", "watch");
    assert_eq!(
        repl.value("[app.state/temp-file-fn app.state/repl-bonus]"),
        "[\"from-repl\" 77]"
    );
}
