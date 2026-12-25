use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::time::Instant;

use light_cljs::analyzer::{analyze, AnalysisOptions, Program};
use light_cljs::application::{
    prepare_application, prepare_owned_application, ApplicationOptions, ApplicationStats,
    OptimizationLevel,
};
use light_cljs::compiler::{analyze_module, analyze_namespace_entry_with_sources};
use light_cljs::defines::{Define, DefineValue};
use light_cljs::generated_names;
use light_cljs::module::Module;
use light_cljs::parser::parse;
use light_cljs::sha256;
use light_cljs::source_map::SourceFile;
use light_cljs::MacroHost;

fn decode_hex(hex: &str) -> String {
    let bytes = hex.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i + 1 < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16).unwrap_or(0) as u8;
        let lo = (bytes[i + 1] as char).to_digit(16).unwrap_or(0) as u8;
        out.push((hi << 4) | lo);
        i += 2;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn sha_hex(s: &str) -> String {
    sha256::hex(&sha256::digest(s.as_bytes()))
}

fn opt_for_mode(mode: &str) -> (OptimizationLevel, bool) {
    match mode {
        "none" => (OptimizationLevel::None, false),
        "prep" => (OptimizationLevel::Prepare, false),
        "adv_r" => (OptimizationLevel::Advanced, true),
        "adv_t" => (OptimizationLevel::Advanced, false),
        other => panic!("unknown mode {other}"),
    }
}

fn push_stats(out: &mut String, s: &ApplicationStats) {
    let _ = write!(
        out,
        "rm={} sp={} rg={} ut={} dm={} dv={} dc={} dr={} hm={} tp={} in={} fo={}",
        s.removed_definitions,
        s.specialized_calls,
        s.retained_globals,
        s.uninstantiated_types,
        s.dropped_methods,
        s.devirtualized_calls,
        s.direct_calls,
        s.dispatchers_removed,
        s.hoisted_methods,
        s.typed_parameters,
        s.inlined_calls,
        s.folded_expressions,
    );
}

fn short_names_digest(names: &[(String, String)]) -> String {
    let mut b = String::new();
    for (s, f) in names {
        let _ = writeln!(b, "{s}={f}");
    }
    format!("{}:{}", names.len(), sha_hex(&b))
}

struct SuiteSpec {
    name: String,
    mode: String,
    no_folding: bool,
    no_inlining: bool,
    export_names: Vec<String>,
    defines: Vec<Define>,
    runtime_key: Option<String>,
    source: String,
}

fn parse_suite(stdin: &str) -> Vec<SuiteSpec> {
    let mut out = Vec::new();
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts[0] != "CASE" || parts.len() < 6 {
            continue;
        }
        let mut no_folding = false;
        let mut no_inlining = false;
        let mut export_names = Vec::new();
        let mut defines = Vec::new();
        if parts[3] != "-" && !parts[3].is_empty() {
            for flag in parts[3].split(',') {
                if flag == "no_fold" {
                    no_folding = true;
                } else if flag == "no_inline" {
                    no_inlining = true;
                } else if let Some(exp) = flag.strip_prefix("export=") {
                    export_names.push(exp.to_owned());
                } else if let Some(def_s) = flag.strip_prefix("def=") {
                    let dp: Vec<&str> = def_s.splitn(3, ':').collect();
                    if dp.len() == 3 {
                        let name = dp[0].to_owned();
                        let val = match dp[1] {
                            "bool" => DefineValue::Boolean(dp[2] == "true"),
                            "num" => DefineValue::Number(dp[2].parse::<f64>().unwrap()),
                            "str" => DefineValue::String(decode_hex(dp[2])),
                            other => panic!("unknown define kind {other}"),
                        };
                        defines.push(Define { name, value: val });
                    }
                }
            }
        }
        let runtime_key = if parts[4] == "-" {
            None
        } else {
            Some(decode_hex(parts[4]))
        };
        out.push(SuiteSpec {
            name: parts[1].to_owned(),
            mode: parts[2].to_owned(),
            no_folding,
            no_inlining,
            export_names,
            defines,
            runtime_key,
            source: decode_hex(parts[5]),
        });
    }
    out
}

fn find_exports(prog: &Program, names: &[String]) -> Vec<light_cljs::analyzer::GlobalId> {
    let mut out = Vec::new();
    for full in names {
        if let Some((ns, nm)) = full.rsplit_once('/') {
            for (gi, g) in prog.globals.iter().enumerate() {
                if g.namespace == ns && g.name == nm {
                    out.push(light_cljs::analyzer::GlobalId(gi));
                }
            }
        }
    }
    out
}

fn dump_prepared(
    out: &mut String,
    mode: &str,
    src: &str,
    prepared: &light_cljs::application::PreparedApplication,
) {
    let js = prepared.emit_js();
    let esm = prepared.emit_esm();
    let (jsm, mp) = prepared.emit_js_mapped();
    let map_json = mp.to_json(
        Some("out.js"),
        &[SourceFile {
            url: "in.cljs",
            text: src,
        }],
        false,
    );
    let rep = prepared.retention().to_string();
    let sn = short_names_digest(&prepared.short_names());
    let rc = prepared.replaced_core().join(",");
    let _ = write!(out, "  {mode}|");
    push_stats(out, prepared.stats());
    let _ = writeln!(
        out,
        "|rej={}|rc={rc}|sn={sn}|js={}:{}|esm={}:{}|jsm={}:{}|sm={}:{}|rep={}:{}",
        prepared.rejected_defines().len(),
        js.len(),
        sha_hex(&js),
        esm.len(),
        sha_hex(&esm),
        jsm.len(),
        sha_hex(&jsm),
        map_json.len(),
        sha_hex(&map_json),
        rep.len(),
        sha_hex(&rep),
    );
}

fn run_suite(stdin: &str) -> String {
    let specs = parse_suite(stdin);
    let mut out = String::new();
    for spec in specs {
        let _ = writeln!(out, "=== CASE {} ===", spec.name);
        let Ok(tree) = parse(&spec.source) else {
            let _ = writeln!(out, "  PARSE_ERR");
            continue;
        };
        let Ok(prog) = generated_names::with_namespace_scope(7, || analyze(&spec.source, &tree)) else {
            let _ = writeln!(out, "  ANALYZE_ERR");
            continue;
        };
        let (level, pseudo_names) = opt_for_mode(&spec.mode);
        let exports = find_exports(&prog, &spec.export_names);
        let opts = ApplicationOptions {
            optimize: level,
            exports,
            defines: spec.defines,
            no_inlining: spec.no_inlining,
            no_folding: spec.no_folding,
            pseudo_names,
            runtime_key: spec.runtime_key,
        };
        let prepared = prepare_owned_application(prog, opts);
        dump_prepared(&mut out, &spec.mode, &spec.source, &prepared);
    }
    out
}

struct NsSpec {
    name: String,
    source: String,
}

struct ChunkCaseSpec {
    name: String,
    mode: String,
    entry: String,
    runtime_key: Option<String>,
    has_module: bool,
    mod_entries: Vec<String>,
    mod_init_fn: Option<String>,
    mod_exports: Vec<(String, String)>,
    namespaces: Vec<NsSpec>,
}

fn split_csv(s: &str) -> Vec<String> {
    if s == "-" || s.is_empty() {
        Vec::new()
    } else {
        s.split(',').map(|p| p.to_owned()).collect()
    }
}

fn parse_chunk_cases(stdin: &str) -> Vec<ChunkCaseSpec> {
    let mut cases = Vec::new();
    let mut cur: Option<ChunkCaseSpec> = None;
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[0] {
            "CASE" if parts.len() >= 5 => {
                cur = Some(ChunkCaseSpec {
                    name: parts[1].to_owned(),
                    mode: parts[2].to_owned(),
                    entry: parts[3].to_owned(),
                    runtime_key: if parts[4] == "-" {
                        None
                    } else {
                        Some(decode_hex(parts[4]))
                    },
                    has_module: false,
                    mod_entries: Vec::new(),
                    mod_init_fn: None,
                    mod_exports: Vec::new(),
                    namespaces: Vec::new(),
                });
            }
            "MOD" if parts.len() >= 4 => {
                if let Some(c) = &mut cur {
                    c.has_module = true;
                    c.mod_entries = split_csv(parts[1]);
                    c.mod_init_fn = if parts[2] == "-" {
                        None
                    } else {
                        Some(parts[2].to_owned())
                    };
                    c.mod_exports = split_csv(parts[3])
                        .into_iter()
                        .filter_map(|p| {
                            let (k, v) = p.split_once('=')?;
                            Some((k.to_owned(), v.to_owned()))
                        })
                        .collect();
                }
            }
            "NS" if parts.len() >= 6 => {
                if let Some(c) = &mut cur {
                    c.namespaces.push(NsSpec {
                        name: parts[1].to_owned(),
                        source: decode_hex(parts[5]),
                    });
                }
            }
            "END" => {
                if let Some(c) = cur.take() {
                    cases.push(c);
                }
            }
            _ => {}
        }
    }
    cases
}

fn write_case_dir(case: &ChunkCaseSpec, idx: usize) -> PathBuf {
    let dir = env::temp_dir().join(format!(
        "light-cljs-s6a-{}-{}",
        std::process::id(),
        idx
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    for ns in &case.namespaces {
        let mut path = dir.clone();
        let segs: Vec<&str> = ns.name.split('.').collect();
        for seg in &segs[..segs.len() - 1] {
            path.push(seg.replace('-', "_"));
        }
        fs::create_dir_all(&path).expect("create ns parent");
        path.push(format!("{}.cljs", segs[segs.len() - 1].replace('-', "_")));
        fs::write(&path, &ns.source).expect("write ns");
    }
    dir
}

fn run_chunks(stdin: &str) -> String {
    let cases = parse_chunk_cases(stdin);
    let mut out = String::new();
    for (idx, case) in cases.iter().enumerate() {
        let dir = write_case_dir(case, idx);
        let mut host = MacroHost::new();
        let mut warnings = Vec::new();
        let aopts = AnalysisOptions::default();
        let prog = generated_names::with_namespace_scope(7, || {
            if case.has_module {
                let m = Module {
                    entries: case.mod_entries.clone(),
                    init_fn: case.mod_init_fn.clone(),
                    exports: case.mod_exports.clone(),
                };
                analyze_module(&m, std::slice::from_ref(&dir), &mut host, aopts, &mut warnings)
                    .expect("analyze_module")
            } else {
                analyze_namespace_entry_with_sources(
                    &case.entry,
                    std::slice::from_ref(&dir),
                    &mut host,
                    aopts,
                    &mut warnings,
                )
                .expect("analyze_namespace_entry_with_sources")
                .0
            }
        });
        let _ = fs::remove_dir_all(&dir);
        let (level, pseudo_names) = opt_for_mode(&case.mode);
        let opts = ApplicationOptions {
            optimize: level,
            exports: Vec::new(),
            defines: Vec::new(),
            no_inlining: false,
            no_folding: false,
            pseudo_names,
            runtime_key: case.runtime_key.clone(),
        };
        let prepared = prepare_owned_application(prog, opts);
        let (output, report) = prepared.emit_chunks_reported();
        let _ = writeln!(out, "=== CASE {} ===", case.name);
        let _ = write!(out, "STATS|");
        push_stats(&mut out, prepared.stats());
        out.push('\n');
        for f in &output.files {
            let _ = writeln!(out, "FILE|{}|{}|{}", f.name, f.source.len(), sha_hex(&f.source));
        }
        let man = output.manifest();
        let _ = writeln!(out, "MANIFEST|{}|{}", man.len(), sha_hex(&man));
        if let Some(rep) = report {
            let rs = rep.to_string();
            let _ = writeln!(out, "RETENTION|{}|{}", rs.len(), sha_hex(&rs));
        } else {
            let _ = writeln!(out, "RETENTION|NONE");
        }
    }
    out
}

fn run_corpus(stdin: &str) -> String {
    let mut out = String::new();
    let modes = ["none", "prep", "adv_r", "adv_t"];
    for raw in stdin.lines() {
        let path = raw.trim();
        if path.is_empty() {
            continue;
        }
        let Ok(src) = fs::read_to_string(path) else {
            continue;
        };
        let Ok(tree) = parse(&src) else {
            continue;
        };
        let Ok(prog) = generated_names::with_namespace_scope(7, || analyze(&src, &tree)) else {
            continue;
        };
        let _ = writeln!(out, "=== FILE {path} ===");
        for mode in modes {
            let (level, pseudo_names) = opt_for_mode(mode);
            let opts = ApplicationOptions {
                optimize: level,
                exports: Vec::new(),
                defines: Vec::new(),
                no_inlining: false,
                no_folding: false,
                pseudo_names,
                runtime_key: None,
            };
            let prepared = prepare_application(&prog, opts);
            dump_prepared(&mut out, mode, &src, &prepared);
        }
    }
    out
}

fn run_bench(iters: usize, stdin: &str) -> String {
    let mut sources = Vec::new();
    let mut trees = Vec::new();
    let mut progs = Vec::new();
    for raw in stdin.lines() {
        let path = raw.trim();
        if path.is_empty() {
            continue;
        }
        let Ok(src) = fs::read_to_string(path) else {
            continue;
        };
        let Ok(tree) = parse(&src) else {
            continue;
        };
        let Ok(prog) = generated_names::with_namespace_scope(7, || analyze(&src, &tree)) else {
            continue;
        };
        sources.push(src);
        trees.push(tree);
        progs.push(prog);
    }
    let run_prep_only = || -> u64 {
        let mut sum = 0u64;
        for prog in &progs {
            let pp = prepare_application(prog, ApplicationOptions::new(OptimizationLevel::Prepare));
            sum = sum.wrapping_add(pp.emit_js().len() as u64);
            let pa = prepare_application(prog, ApplicationOptions::new(OptimizationLevel::Advanced));
            sum = sum.wrapping_add(pa.emit_js().len() as u64);
        }
        std::hint::black_box(sum)
    };
    let run_full = || -> u64 {
        let mut sum = 0u64;
        for (src, tree) in sources.iter().zip(trees.iter()) {
            let p1 = generated_names::with_namespace_scope(7, || analyze(src, tree)).unwrap();
            let pp = prepare_owned_application(p1, ApplicationOptions::new(OptimizationLevel::Prepare));
            sum = sum.wrapping_add(pp.emit_js().len() as u64);
            let p2 = generated_names::with_namespace_scope(7, || analyze(src, tree)).unwrap();
            let pa = prepare_owned_application(p2, ApplicationOptions::new(OptimizationLevel::Advanced));
            sum = sum.wrapping_add(pa.emit_js().len() as u64);
        }
        std::hint::black_box(sum)
    };
    let _ = run_prep_only();
    let mut times_p = Vec::with_capacity(iters);
    let mut checksum = 0u64;
    for _ in 0..iters {
        let t0 = Instant::now();
        checksum = run_prep_only();
        times_p.push(t0.elapsed().as_nanos() as u64);
    }
    times_p.sort_unstable();
    let med_p = times_p[times_p.len() / 2];

    let _ = run_full();
    let mut times_f = Vec::with_capacity(iters);
    let mut checksum_f = 0u64;
    for _ in 0..iters {
        let t0 = Instant::now();
        checksum_f = run_full();
        times_f.push(t0.elapsed().as_nanos() as u64);
    }
    times_f.sort_unstable();
    let med_f = times_f[times_f.len() / 2];

    format!(
        "rust stage6a (prep+emit) files={} iters={} median_ms={}.{:03} checksum={}\nrust stage6a (incl analyze) files={} iters={} median_ms={}.{:03} checksum={}\n",
        progs.len(),
        iters,
        med_p / 1_000_000,
        (med_p / 1_000) % 1_000,
        checksum,
        progs.len(),
        iters,
        med_f / 1_000_000,
        (med_f / 1_000) % 1_000,
        checksum_f
    )
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("");
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin).unwrap();
    let out = match cmd {
        "suite" => run_suite(&stdin),
        "chunks" => run_chunks(&stdin),
        "corpus" => run_corpus(&stdin),
        "bench" => {
            let iters = args
                .get(2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(5);
            run_bench(iters, &stdin)
        }
        _ => {
            eprintln!("usage: blood_stage6a_oracle <suite|chunks|corpus|bench [iters]>");
            std::process::exit(2);
        }
    };
    let mut stdout = io::stdout().lock();
    stdout.write_all(out.as_bytes()).unwrap();
}
