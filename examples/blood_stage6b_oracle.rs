use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::time::Instant;

use light_cljs::analyzer::{AnalysisOptions, AnalysisWarning};
use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded_with_provider};
use light_cljs::module::Module;
use light_cljs::scheduler::Slots;
use light_cljs::source_provider::MemorySourceProvider;
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, prepare_owned_application,
};
use light_cljs::sha256;

fn sha_hex(s: &str) -> String {
    sha256::hex(&sha256::digest(s.as_bytes()))
}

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
    String::from_utf8(out).unwrap_or_default()
}

fn parse_level(mode: &str) -> OptimizationLevel {
    match mode {
        "none" => OptimizationLevel::None,
        "prepare" => OptimizationLevel::Prepare,
        "advanced" => OptimizationLevel::Advanced,
        _ => panic!("unknown mode {mode}"),
    }
}

fn sanitize(s: &str) -> String {
    s.replace('\t', " ").replace('\n', "\\n").replace('\r', "")
}

fn format_warnings(warnings: &[AnalysisWarning]) -> String {
    if warnings.is_empty() {
        return "-".into();
    }
    let parts: Vec<String> = warnings
        .iter()
        .map(|w| {
            let file = w.file.as_deref().unwrap_or("-");
            let (ln, col) = w.line_column.unwrap_or((0, 0));
            format!(
                "{}:{}:{}:{}:{}..{}",
                w.kind,
                file,
                ln,
                col,
                w.span.start,
                w.span.end
            )
        })
        .collect();
    sanitize(&parts.join("|"))
}

struct SuiteCase {
    name: String,
    mode: String,
    entry: String,
    warning_mode: bool,
    is_module: bool,
    files: Vec<(String, String)>,
}

fn parse_suite_cases(stdin: &str) -> Vec<SuiteCase> {
    let mut cases = Vec::new();
    let mut cur: Option<SuiteCase> = None;
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[0] {
            "CASE" if parts.len() >= 6 => {
                cur = Some(SuiteCase {
                    name: parts[1].to_owned(),
                    mode: parts[2].to_owned(),
                    entry: parts[3].to_owned(),
                    warning_mode: parts[4] == "1",
                    is_module: parts[5] == "1",
                    files: Vec::new(),
                });
            }
            "FILE" if parts.len() >= 3 => {
                if let Some(c) = cur.as_mut() {
                    c.files.push((parts[1].to_owned(), decode_hex(parts[2])));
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

fn run_suite(out: &mut impl Write) -> io::Result<()> {
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin)?;
    for c in parse_suite_cases(&stdin) {
        let provider = MemorySourceProvider::new(c.files);
        let mut host = MacroHost::new();
        host.opaque_packages = true;
        let opts = AnalysisOptions {
            warning_mode: c.warning_mode,
            ..Default::default()
        };
        let mut warnings = Vec::new();
        let module = Module {
            entries: vec![c.entry.clone()],
            ..Default::default()
        };
        let res = analyze_namespace_entry_recorded_with_provider(
            &c.entry,
            &provider,
            &mut host,
            opts,
            &mut warnings,
            EntryRecorders {
                module: c.is_module.then_some(&module),
                ..Default::default()
            },
        );
        match res {
            Ok((program, _)) => {
                let ns_list = program.namespaces.to_vec().join(",");
                let prep = prepare_owned_application(
                    program,
                    ApplicationOptions::new(parse_level(&c.mode)),
                );
                let js = prep.emit_js();
                let esm = prep.emit_esm();
                writeln!(
                    out,
                    "OK\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    c.name,
                    c.mode,
                    ns_list,
                    format_warnings(&warnings),
                    js.len(),
                    sha_hex(&js),
                    esm.len(),
                    sha_hex(&esm)
                )?;
            }
            Err(err) => {
                writeln!(
                    out,
                    "ERR\t{}\t{}\t{}\t{}",
                    c.name,
                    c.mode,
                    sanitize(&err.to_string()),
                    format_warnings(&warnings)
                )?;
            }
        }
    }
    Ok(())
}

struct ProjectCase {
    name: String,
    entry: String,
    root: PathBuf,
    mode: String,
    chunks: bool,
}

fn parse_project_cases(stdin: &str) -> Vec<ProjectCase> {
    let mut out = Vec::new();
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts[0] == "PROJ" && parts.len() >= 6 {
            out.push(ProjectCase {
                name: parts[1].to_owned(),
                entry: parts[2].to_owned(),
                root: PathBuf::from(parts[3]),
                mode: parts[4].to_owned(),
                chunks: parts[5] == "1",
            });
        }
    }
    out
}

fn run_projects(out: &mut impl Write) -> io::Result<()> {
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin)?;
    for p in parse_project_cases(&stdin) {
        let module = Module {
            entries: vec![p.entry.clone()],
            ..Default::default()
        };
        let mut host = MacroHost::new();
        host.opaque_packages = true;
        let mut warnings = Vec::new();
        let res = light_cljs::compiler::analyze_module(
            &module,
            &[p.root.clone()],
            &mut host,
            AnalysisOptions::default(),
            &mut warnings,
        );
        match res {
            Ok(program) => {
                let ns_list = program.namespaces.to_vec().join(",");
                let prep = prepare_owned_application(
                    program,
                    ApplicationOptions::new(parse_level(&p.mode)),
                );
                if p.chunks {
                    let (chunks, rep) = prep.emit_chunks_reported();
                    let manifest = chunks.manifest();
                    let file_sigs: Vec<String> = chunks
                        .files
                        .iter()
                        .map(|f| format!("{}:{}:{}", f.name, f.source.len(), sha_hex(&f.source)))
                        .collect();
                    let rep_sig = rep
                        .map(|r| format!("{}:{}", r.to_string().len(), sha_hex(&r.to_string())))
                        .unwrap_or_else(|| "-".into());
                    writeln!(
                        out,
                        "OK_CHUNK\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        p.name,
                        p.mode,
                        ns_list,
                        manifest.len(),
                        sha_hex(&manifest),
                        file_sigs.join(","),
                        rep_sig
                    )?;
                } else {
                    let js = prep.emit_js();
                    let esm = prep.emit_esm();
                    writeln!(
                        out,
                        "OK\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        p.name,
                        p.mode,
                        ns_list,
                        js.len(),
                        sha_hex(&js),
                        esm.len(),
                        sha_hex(&esm)
                    )?;
                }
            }
            Err(err) => {
                writeln!(
                    out,
                    "ERR\t{}\t{}\t{}",
                    p.name,
                    p.mode,
                    sanitize(&err.to_string())
                )?;
            }
        }
    }
    Ok(())
}

fn run_bench(jobs: usize, out: &mut impl Write) -> io::Result<()> {
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin)?;
    let cases = parse_project_cases(&stdin);
    let slots = Slots::new(jobs).unwrap_or(Slots::ONE);
    let run_once = || -> u64 {
        let mut checksum: u64 = 0;
        for p in &cases {
            let module = Module {
                entries: vec![p.entry.clone()],
                ..Default::default()
            };
            let mut host = MacroHost::new();
            host.opaque_packages = true;
            let mut warnings = Vec::new();
            let (program, _) = light_cljs::compiler::analyze_namespace_entry_recorded(
                &p.entry,
                &[p.root.clone()],
                &mut host,
                AnalysisOptions::default(),
                &mut warnings,
                EntryRecorders {
                    module: Some(&module),
                    slots,
                    ..Default::default()
                },
            )
            .expect("bench project compiles");
            let prep = prepare_owned_application(
                program,
                ApplicationOptions::new(parse_level(&p.mode)),
            );
            let js = prep.emit_esm();
            checksum = checksum.wrapping_add(js.len() as u64);
        }
        checksum
    };
    let _ = run_once();
    let t0 = Instant::now();
    let mut checksum = 0;
    for _ in 0..5 {
        checksum = run_once();
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    writeln!(
        out,
        "BENCH\tjobs={jobs}\tprojects={}\titers=5\ttotal_ms={ms:.3}\tchecksum={checksum}",
        cases.len()
    )
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    match args.first().map(String::as_str) {
        Some("suite") => run_suite(&mut out)?,
        Some("projects") => run_projects(&mut out)?,
        Some("bench") => {
            let jobs = args
                .get(1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            run_bench(jobs, &mut out)?;
        }
        _ => panic!("usage: blood_stage6b_oracle suite|projects|bench [jobs]"),
    }
    out.flush()
}
