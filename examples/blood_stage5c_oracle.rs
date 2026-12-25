use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::time::Instant;

use light_cljs::analyzer::{AnalysisOptions, ExprKind, Program};
use light_cljs::application::{prepare_application, ApplicationOptions, OptimizationLevel};
use light_cljs::chunks::{self, ChunkPlan};
use light_cljs::compiler::{analyze_module, analyze_namespace_entry_with_sources};
use light_cljs::generated_names;
use light_cljs::module::Module;
use light_cljs::sha256;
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

struct NsSpec {
    name: String,
    source: String,
}

struct CaseSpec {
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

fn parse_cases(stdin: &str) -> Vec<CaseSpec> {
    let mut cases = Vec::new();
    let mut cur: Option<CaseSpec> = None;
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[0] {
            "CASE" if parts.len() >= 5 => {
                cur = Some(CaseSpec {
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
            "MOVABLE" => {}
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

fn ns_rel_path(ns: &str) -> PathBuf {
    let mut parts: Vec<&str> = ns.split('.').collect();
    let last = parts.pop().expect("ns part");
    let mut p = PathBuf::new();
    for part in parts {
        p.push(part.replace('-', "_"));
    }
    p.push(format!("{}.cljs", last.replace('-', "_")));
    p
}

fn write_case_dir(case: &CaseSpec, idx: usize) -> PathBuf {
    let dir = env::temp_dir().join(format!(
        "light-cljs-s5c-oracle-{}-{}",
        std::process::id(),
        idx
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for ns in &case.namespaces {
        if ns.name == "light.lazy" {
            continue;
        }
        let path = dir.join(ns_rel_path(&ns.name));
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, &ns.source).unwrap();
    }
    dir
}

fn analyze_case(case: &CaseSpec, idx: usize) -> (Program, PathBuf) {
    let dir = write_case_dir(case, idx);
    let mut host = MacroHost::new();
    let mut warnings = Vec::new();
    let opts = AnalysisOptions::default();
    let prog = generated_names::with_namespace_scope(7, || {
        if case.has_module {
            let m = Module {
                entries: case.mod_entries.clone(),
                init_fn: case.mod_init_fn.clone(),
                exports: case.mod_exports.clone(),
            };
            analyze_module(&m, std::slice::from_ref(&dir), &mut host, opts, &mut warnings)
                .expect("analyze_module")
        } else {
            analyze_namespace_entry_with_sources(
                &case.entry,
                std::slice::from_ref(&dir),
                &mut host,
                opts,
                &mut warnings,
            )
            .expect("analyze_namespace_entry_with_sources")
            .0
        }
    });
    (prog, dir)
}

fn format_plan(plan: &ChunkPlan, prog: &Program) -> String {
    let mut out = String::new();
    let _ = write!(out, "ROOTS {}", plan.roots.len());
    for r in &plan.roots {
        let _ = write!(out, " {}:c{}", prog.namespaces[r.namespace], r.chunk.0);
    }
    out.push('\n');
    for (ci, ch) in plan.chunks.iter().enumerate() {
        let mut sig_rs = Vec::new();
        for r in 0..plan.roots.len() {
            if ch.signature.contains(r) {
                sig_rs.push(r.to_string());
            }
        }
        let nss: Vec<String> = ch.namespaces.iter().map(|i| i.to_string()).collect();
        let imps: Vec<String> = ch.imports.iter().map(|c| c.0.to_string()).collect();
        let sets: Vec<String> = ch.setters.iter().map(|g| g.0.to_string()).collect();
        let moved = plan.moved_items(chunks::ChunkId(ci));
        let _ = writeln!(
            out,
            "CHUNK {}|{}|sig={}|ns={}|imp={}|set={}|sites={}|moved={}",
            ci,
            ch.name,
            sig_rs.join(","),
            nss.join(","),
            imps.join(","),
            sets.join(","),
            ch.sites.len(),
            moved.count()
        );
    }
    out
}

fn opt_for_mode(mode: &str) -> (OptimizationLevel, bool) {
    match mode {
        "none" => (OptimizationLevel::None, false),
        "adv_r" => (OptimizationLevel::Advanced, true),
        "adv_t" => (OptimizationLevel::Advanced, false),
        other => panic!("unknown mode {other}"),
    }
}

fn dump_case(case: &CaseSpec, idx: usize, dump_full: bool, meta_only: bool) -> String {
    let (prog, dir) = analyze_case(case, idx);
    let _ = fs::remove_dir_all(&dir);
    let (level, pseudo_names) = opt_for_mode(&case.mode);
    let opts = ApplicationOptions {
        optimize: level,
        exports: Vec::new(),
        defines: Vec::new(),
        no_inlining: true,
        no_folding: true,
        pseudo_names,
        runtime_key: case.runtime_key.clone(),
    };
    let prepared = prepare_application(&prog, opts);
    if meta_only {
        let mut out = String::new();
        let _ = writeln!(out, "=== CASE {} ===", case.name);
        let ns_order: Vec<&str> = prog.namespaces.iter().map(String::as_str).collect();
        let _ = writeln!(out, "NS_ORDER {}", ns_order.join(","));
        let reqs: Vec<String> = prog
            .namespace_requires
            .iter()
            .map(|rs| rs.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","))
            .collect();
        let _ = writeln!(out, "NS_REQS {}", reqs.join(";"));
        let lazy_only: Vec<&str> = prog
            .namespace_lazy_only
            .iter()
            .map(|&b| if b { "1" } else { "0" })
            .collect();
        let _ = writeln!(out, "NS_LAZY {}", lazy_only.join(","));
        let mov: Vec<String> = prepared
            .program()
            .exprs
            .iter()
            .enumerate()
            .filter_map(|(i, _)| {
                prepared
                    .movable(light_cljs::analyzer::ExprId(i))
                    .then(|| i.to_string())
            })
            .collect();
        let _ = writeln!(out, "MOVABLE {}", if mov.is_empty() { "-".into() } else { mov.join(",") });
        let dropped = prepared.program().exprs.len() as isize - prog.exprs.len() as isize;
        let _ = writeln!(out, "EXPR_DELTA {}", dropped);
        let _ = writeln!(out, "PROG_EXPRS {} PREP_EXPRS {}", prog.exprs.len(), prepared.program().exprs.len());
        let defs_dropped: usize = prepared
            .program()
            .exprs
            .iter()
            .filter(|e| matches!(e.kind, ExprKind::Nil))
            .count();
        let _ = writeln!(out, "NIL_COUNT {}", defs_dropped);
        return out;
    }
    let plan = chunks::plan(&prog, &prepared);
    let (output, report) = prepared.emit_chunks_reported();
    let mut out = String::new();
    let _ = writeln!(out, "=== CASE {} ===", case.name);
    out.push_str(&format_plan(&plan, prepared.program()));
    for f in &output.files {
        let _ = writeln!(out, "FILE|{}|{}|{}", f.name, f.source.len(), sha_hex(&f.source));
        if dump_full {
            out.push_str("---SOURCE ");
            out.push_str(&f.name);
            out.push_str("---\n");
            out.push_str(&f.source);
            if !f.source.ends_with('\n') {
                out.push('\n');
            }
        }
    }
    let man = output.manifest();
    let _ = writeln!(out, "MANIFEST|{}|{}", man.len(), sha_hex(&man));
    if dump_full {
        out.push_str("---MANIFEST---\n");
        out.push_str(&man);
        if !man.ends_with('\n') {
            out.push('\n');
        }
    }
    if let Some(rep) = report {
        let rs = rep.to_string();
        let _ = writeln!(out, "RETENTION|{}|{}", rs.len(), sha_hex(&rs));
        if dump_full {
            out.push_str("---RETENTION---\n");
            out.push_str(&rs);
            if !rs.ends_with('\n') {
                out.push('\n');
            }
        }
    }
    out
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("summary");
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin).unwrap();
    let cases = parse_cases(&stdin);
    let stdout = io::stdout();
    let mut w = io::BufWriter::new(stdout.lock());
    match cmd {
        "summary" => {
            for (i, c) in cases.iter().enumerate() {
                w.write_all(dump_case(c, i, false, false).as_bytes()).unwrap();
            }
        }
        "dump" => {
            let target = args.get(2).map(String::as_str).unwrap_or("");
            for (i, c) in cases.iter().enumerate() {
                if target.is_empty() || c.name == target {
                    w.write_all(dump_case(c, i, true, false).as_bytes()).unwrap();
                }
            }
        }
        "meta" => {
            for (i, c) in cases.iter().enumerate() {
                w.write_all(dump_case(c, i, false, true).as_bytes()).unwrap();
            }
        }
        "bench" => {
            // Pre-analyze once; benchmark prepare_application + emit_chunks_reported.
            let pre: Vec<(Program, OptimizationLevel, bool, Option<String>)> = cases
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let (prog, dir) = analyze_case(c, i);
                    let _ = fs::remove_dir_all(&dir);
                    let (level, pseudo) = opt_for_mode(&c.mode);
                    (prog, level, pseudo, c.runtime_key.clone())
                })
                .collect();
            let run_once = || -> u64 {
                let mut sum = 0u64;
                for (prog, level, pseudo, rkey) in &pre {
                    let opts = ApplicationOptions {
                        optimize: *level,
                        exports: Vec::new(),
                        defines: Vec::new(),
                        no_inlining: true,
                        no_folding: true,
                        pseudo_names: *pseudo,
                        runtime_key: rkey.clone(),
                    };
                    let prep = prepare_application(prog, opts);
                    let (out, rep) = prep.emit_chunks_reported();
                    let man = out.manifest();
                    sum = sum.wrapping_add(man.len() as u64);
                    for f in &out.files {
                        sum = sum.wrapping_add(f.source.len() as u64);
                    }
                    if let Some(r) = rep {
                        sum = sum.wrapping_add(r.to_string().len() as u64);
                    }
                }
                std::hint::black_box(sum)
            };
            let _ = run_once();
            let mut times = Vec::with_capacity(5);
            let mut checksum = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                checksum = run_once();
                times.push(t0.elapsed().as_nanos() as u64);
            }
            times.sort_unstable();
            let med = times[2];
            let _ = writeln!(
                w,
                "rust stage5c median_ms={}.{:03} checksum={} cases={}",
                med / 1_000_000,
                (med % 1_000_000) / 1_000,
                checksum,
                pre.len()
            );
        }
        other => panic!("unknown command {other}"),
    }
    w.flush().unwrap();
}
