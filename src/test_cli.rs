//! `light-cljs test`: discover the `cljs.test` namespaces of the source
//! roots, compile a runner of them as `compile --entry` does (with the
//! persistent compiler cache), and run it in the embedded JavaScript engine, exiting
//! nonzero unless every test passed (docs/cli.md, "light-cljs test").
//!
//! The source roots are the `--source-paths DIR` flags, relative to the
//! current directory, or without them the top-level `:source-paths` of
//! `light-cljs.edn`, found as `compile` finds it, whose `:cache-root`,
//! `:cache-retention` and `:cache-blockers` the run takes too. The runner's
//! two namespaces ([`light_cljs::test_runner::runner_sources`]) are written
//! under `<cache root>/test-runner`, another source root.

use std::{
    error::Error,
    ffi::OsString,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    rc::Rc,
};

use light_cljs::analyzer::AnalysisOptions;
use light_cljs::config_file::{ConfigFile, FILE_NAME, Setting, Value, ValueKind};
use light_cljs::evaluator::EvaluatorOptions;
use light_cljs::source_deps::{DepsConfig, DepsFlag, resolve_and_merge_roots, select_activation};
use light_cljs::test_runner::{self, RunOutcome};

use crate::{CompileFlags, NamespaceFlags, build_namespace_into, count_flag};

pub(crate) const USAGE: &str =
    "light-cljs test [NAMESPACE ...] [--ns-regexp REGEX] [--source-paths DIR ...] [--deps | --deps-file PATH | --deps-alias ALIAS ... | --no-deps] [FLAGS]

Discover the cljs.test namespaces of the source roots, compile a runner of them
with the persistent compiler cache, and run it in the embedded JavaScript engine. Test
output goes to stdout; the exit status is 0 only when every test passed.

  NAMESPACE           Run this namespace (repeatable); it must be under a root
  --ns-regexp REGEX   Also run each namespace whose name REGEX, a JavaScript
                      regular expression, finds a match in; -test$ when
                      neither this nor a NAMESPACE is given
  --source-paths DIR  Source root, repeatable; without one, the :source-paths
                      (and :deps) of light-cljs.edn, whose :cache-root,
                      :cache-retention and :cache-blockers apply too
  --deps              Resolve source roots from deps.edn (next to light-cljs.edn
                      when configured, or in the current directory otherwise)
  --deps-file PATH    Resolve source roots from PATH instead of deps.edn
  --deps-alias ALIAS  Apply root alias ALIAS (:extra-paths, :extra-deps,
                      :override-deps) from deps.edn (repeatable, in order;
                      implies --deps and replaces :deps :aliases)
  --no-deps           Disable :deps from light-cljs.edn
  --cache-dir DIR | --no-cache, --cache-blocker NS, --cache-retention N,
  --macro-memory-limit N, --config KEY=EDN, --elide-asserts, --jobs N,
  --stats             As for compile --entry
  --memory-limit N    JavaScript heap bytes of the run (67108864)

Synchronous tests and promise-based tests (^:async deftest, async with a
promise) run; the heap is ECMAScript only, with console but no timers, DOM or
Node APIs, so tests that need them belong in a :node-test or :browser-test
build of light-cljs.edn.";

/// The flags of `light-cljs test`.
struct TestFlags {
    names: Vec<String>,
    ns_regexp: Option<String>,
    roots: Vec<PathBuf>,
    deps: DepsFlag,
    compile: CompileFlags,
    limits: EvaluatorOptions,
}

/// The `compile` flags `test` accepts: the cache, macro limit,
/// configuration, assertion, job and stats flags, not the output's.
const COMPILE_FLAGS: &[&str] = &[
    "--cache-dir",
    "--no-cache",
    "--cache-blocker",
    "--cache-retention",
    "--config",
    "--elide-asserts",
    "--jobs",
    "--stats",
    "--macro-memory-limit",
];

fn flags(mut args: impl Iterator<Item = OsString>) -> Result<Option<TestFlags>, Box<dyn Error>> {
    let mut flags = TestFlags {
        names: Vec::new(),
        ns_regexp: None,
        roots: Vec::new(),
        deps: DepsFlag::default(),
        compile: CompileFlags::default(),
        // The run has no deadline: a suite runs until it ends.
        limits: EvaluatorOptions::default(),
    };
    while let Some(arg) = args.next() {
        let text = arg
            .into_string()
            .map_err(|_| "test arguments must be valid UTF-8")?;
        match text.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(None);
            }
            "--ns-regexp" => {
                if flags.ns_regexp.is_some() {
                    return Err("--ns-regexp may only be given once".into());
                }
                flags.ns_regexp = Some(
                    args.next()
                        .ok_or("--ns-regexp requires a regular expression")?
                        .into_string()
                        .map_err(|_| "--ns-regexp must be valid UTF-8")?,
                );
            }
            "--source-paths" => flags.roots.push(PathBuf::from(
                args.next().ok_or("--source-paths requires a directory")?,
            )),
            flag if flags.deps.accept(flag, &mut args)? => {}
            "--memory-limit" => {
                flags.limits.memory_limit = usize::try_from(count_flag(&text, &mut args)?)
                    .map_err(|_| "--memory-limit value is too large")?;
            }
            flag if COMPILE_FLAGS.contains(&flag) => {
                flags.compile.accept(flag, &mut args)?;
            }
            flag if flag.starts_with('-') => {
                if let Some(hint) = crate::removed_flag_replacement(flag) {
                    return Err(format!("{flag} is not a flag of test ({hint})").into());
                }
                return Err(format!("{flag} is not a flag of test\n\n{USAGE}").into());
            }
            _ => flags.names.push(text),
        }
    }
    if flags.compile.no_cache && flags.compile.cache_dir.is_some() {
        return Err("--no-cache and --cache-dir exclude each other".into());
    }
    Ok(Some(flags))
}

/// The top-level settings of `light-cljs.edn` the run takes, when no
/// `--source-paths` is given: the roots (merged with `deps.edn` when active),
/// and the directory of the cache root.
fn configured_from(path: &Path, flags: &mut TestFlags) -> Result<PathBuf, Box<dyn Error>> {
    let environment = |name: &str| std::env::var(name).ok();
    let file = ConfigFile::read(path, &environment).map_err(|error| error.to_string())?;
    let elements = |setting| match file.setting(setting).map(|value: &Value| &value.kind) {
        Some(ValueKind::Vector(values) | ValueKind::Set(values)) => values.as_slice(),
        _ => &[],
    };
    let project_roots: Vec<PathBuf> = elements(Setting::SourcePaths)
        .iter()
        .filter_map(Value::as_str)
        .map(|root| file.resolve(Path::new(root)))
        .collect();
    let deps_config = file.deps_config();
    let activation = select_activation(&deps_config, &flags.deps, file.project_dir());
    let (merged_roots, _) = resolve_and_merge_roots(project_roots, &activation)?;
    flags.roots = merged_roots;
    if flags.roots.is_empty() {
        if flags.deps.is_disabled() && deps_config.enabled {
            return Err(format!(
                "no source paths: --no-deps disabled :deps and {} gives no :source-paths",
                path.display()
            )
            .into());
        }
        if let Some(manifest) = activation.manifest_path() {
            return Err(format!(
                "{} gives no :source-paths and {} resolved no source paths",
                path.display(),
                manifest.display()
            )
            .into());
        }
        return Err(format!("{} gives no :source-paths", path.display()).into());
    }
    // The file's blockers are namespace symbols.
    for blocker in elements(Setting::CacheBlockers)
        .iter()
        .filter_map(|value| match &value.kind {
            ValueKind::Symbol(name) => Some(name.as_str()),
            _ => None,
        })
    {
        if !flags.compile.cache_blockers.iter().any(|b| b == blocker) {
            flags.compile.cache_blockers.push(blocker.to_owned());
        }
    }
    if flags.compile.cache_retention.is_none()
        && let Some(ValueKind::Number { text, .. }) = file
            .setting(Setting::CacheRetention)
            .map(|value| &value.kind)
    {
        flags.compile.cache_retention = text.parse().ok();
    }
    let cache_root = file.resolve(Path::new(
        file.setting(Setting::CacheRoot)
            .and_then(Value::as_str)
            .unwrap_or(".light-cljs"),
    ));
    if !flags.compile.no_cache && flags.compile.cache_dir.is_none() {
        flags.compile.cache_dir = Some(cache_root.join("cache"));
    }
    eprintln!("light-cljs - config: {}", path.display());
    Ok(cache_root)
}

/// Write `text` to `path` unless it already holds it, so an unchanged
/// runner keeps its file as it was.
fn write_if_changed(path: &Path, text: &str) -> Result<(), Box<dyn Error>> {
    if fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    Ok(())
}

pub(crate) fn run(args: impl Iterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
    let Some(mut flags) = flags(args)? else {
        return Ok(());
    };
    let cache_root = if !flags.roots.is_empty() {
        if flags.deps.is_enabled_explicitly() {
            let cwd = std::env::current_dir()?;
            let activation = select_activation(&DepsConfig::disabled(), &flags.deps, &cwd);
            let (merged, _) =
                resolve_and_merge_roots(std::mem::take(&mut flags.roots), &activation)?;
            flags.roots = merged;
        }
        PathBuf::from(".light-cljs")
    } else {
        let start = std::env::current_dir()?;
        if let Some(path) = ConfigFile::discover(&start) {
            configured_from(&path, &mut flags)?
        } else if flags.deps.is_enabled_explicitly() {
            let activation = select_activation(&DepsConfig::disabled(), &flags.deps, &start);
            let (merged, _) = resolve_and_merge_roots(Vec::new(), &activation)?;
            flags.roots = merged;
            if flags.roots.is_empty() {
                return Err(
                    "no source paths resolved from deps.edn; pass --source-paths DIR or add :paths / :deps"
                        .into(),
                );
            }
            PathBuf::from(".light-cljs")
        } else {
            return Err(format!(
                "test requires --source-paths DIR or a {FILE_NAME} with :source-paths in {} or a \
                 parent directory (or --deps with deps.edn)",
                start.display()
            )
            .into());
        }
    };
    let namespaces =
        test_runner::test_namespaces(&flags.roots, &flags.names, flags.ns_regexp.as_deref())
            .map_err(|error| match &flags.ns_regexp {
                Some(_) if error.starts_with("invalid regular expression") => {
                    format!("--ns-regexp: {error}")
                }
                _ => error,
            })?;
    if namespaces.is_empty() {
        return Err(format!(
            "no test namespaces match {} under the source roots {}",
            flags
                .ns_regexp
                .as_deref()
                .unwrap_or(test_runner::DEFAULT_NS_REGEXP),
            test_runner::describe_roots(&flags.roots)
        )
        .into());
    }
    let runner_root = cache_root.join("test-runner");
    for (path, text) in test_runner::runner_sources(&namespaces) {
        write_if_changed(&runner_root.join(path), &text)?;
    }
    let mut roots = flags.roots.clone();
    roots.push(runner_root);
    let namespace = NamespaceFlags {
        module: light_cljs::module::Module {
            entries: vec![test_runner::RUNNER_NAMESPACE.to_owned()],
            ..Default::default()
        },
        roots,
        ..NamespaceFlags::default()
    };
    let mut js = String::new();
    build_namespace_into(
        namespace,
        AnalysisOptions::default(),
        flags.compile,
        Some(&mut js),
    )?;
    let out: test_runner::TextOutput = Rc::new(|text| {
        let mut out = io::stdout().lock();
        out.write_all(text.as_bytes())
            .and_then(|_| out.flush())
            .map_err(|error| error.to_string())
    });
    let err: test_runner::TextOutput = Rc::new(|text| {
        let mut err = io::stderr().lock();
        err.write_all(text.as_bytes())
            .and_then(|_| err.flush())
            .map_err(|error| error.to_string())
    });
    match test_runner::run_script(&js, &flags.limits, out, err)? {
        RunOutcome::Passed => Ok(()),
        RunOutcome::Failed => Err("tests failed".into()),
        RunOutcome::Unfinished => Err(
            "the test run did not finish: a test waits on something other than a promise, \
             such as a timer, a DOM event or a Node API, which the embedded JavaScript engine does not \
             have; run such tests in a Node or browser build"
                .into(),
        ),
    }
}
