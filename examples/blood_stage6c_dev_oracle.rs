use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::time::Instant;

use light_cljs::analyzer::AnalysisOptions;
use light_cljs::compiler::{
    EntryRecorders, analyze_namespace_entry_recorded,
    analyze_namespace_entry_recorded_with_provider,
};
use light_cljs::dev_build::emit_dev_build_on;
use light_cljs::module::Module;
use light_cljs::scheduler::Slots;
use light_cljs::sha256;
use light_cljs::source_map::SourceFile;
use light_cljs::source_provider::MemorySourceProvider;
use light_cljs::MacroHost;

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

fn sanitize(s: &str) -> String {
    s.replace('\t', " ").replace('\n', "\\n").replace('\r', "")
}

fn files_signature(files: &[light_cljs::dev_build::DevFile]) -> String {
    files
        .iter()
        .map(|f| format!("{}:{}:{}", f.name, f.text.len(), sha_hex(&f.text)))
        .collect::<Vec<_>>()
        .join("|")
}

struct SuiteCase {
    name: String,
    entry: String,
    build: Option<String>,
    init_fn: Option<String>,
    exports: Vec<(String, String)>,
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
            "CASE" if parts.len() >= 4 => {
                let build = if parts[3] == "-" {
                    None
                } else {
                    Some(parts[3].to_owned())
                };
                cur = Some(SuiteCase {
                    name: parts[1].to_owned(),
                    entry: parts[2].to_owned(),
                    build,
                    init_fn: None,
                    exports: Vec::new(),
                    files: Vec::new(),
                });
            }
            "INIT" if parts.len() >= 2 => {
                if let Some(c) = cur.as_mut() {
                    c.init_fn = Some(parts[1].to_owned());
                }
            }
            "EXPORT" if parts.len() >= 3 => {
                if let Some(c) = cur.as_mut() {
                    c.exports.push((parts[1].to_owned(), parts[2].to_owned()));
                }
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
            warning_mode: true,
            ..Default::default()
        };
        let mut warnings = Vec::new();
        let has_module = c.init_fn.is_some() || !c.exports.is_empty();
        let module = Module {
            entries: vec![c.entry.clone()],
            init_fn: c.init_fn.clone(),
            exports: c.exports.clone(),
        };
        let res = analyze_namespace_entry_recorded_with_provider(
            &c.entry,
            &provider,
            &mut host,
            opts,
            &mut warnings,
            EntryRecorders {
                module: has_module.then_some(&module),
                ..Default::default()
            },
        );
        match res {
            Ok((program, sources)) => {
                let urls: Vec<String> = sources
                    .iter()
                    .map(|(p, _)| p.to_string_lossy().into_owned())
                    .collect();
                let sm_files: Vec<SourceFile<'_>> = urls
                    .iter()
                    .zip(&sources)
                    .map(|(url, (_, text))| SourceFile {
                        url: url.as_str(),
                        text: text.as_str(),
                    })
                    .collect();
                let dev_files = emit_dev_build_on(
                    &program,
                    &sm_files,
                    c.build.as_deref(),
                    Slots::ONE,
                );
                writeln!(out, "OK\t{}\t{}\t{}", c.name, dev_files.len(), files_signature(&dev_files))?;
            }
            Err(err) => {
                writeln!(out, "ERR\t{}\t{}", c.name, sanitize(&err.to_string()))?;
            }
        }
    }
    Ok(())
}

struct ProjectCase {
    name: String,
    entry: String,
    root: PathBuf,
}

fn parse_project_cases(stdin: &str) -> Vec<ProjectCase> {
    let mut out = Vec::new();
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts[0] == "PROJ" && parts.len() >= 4 {
            out.push(ProjectCase {
                name: parts[1].to_owned(),
                entry: parts[2].to_owned(),
                root: PathBuf::from(parts[3]),
            });
        }
    }
    out
}

fn run_projects(out: &mut impl Write) -> io::Result<()> {
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin)?;
    for p in parse_project_cases(&stdin) {
        let mut host = MacroHost::new();
        host.opaque_packages = true;
        let opts = AnalysisOptions {
            warning_mode: true,
            ..Default::default()
        };
        let mut warnings = Vec::new();
        let res = analyze_namespace_entry_recorded(
            &p.entry,
            &[p.root.clone()],
            &mut host,
            opts,
            &mut warnings,
            EntryRecorders::default(),
        );
        match res {
            Ok((program, sources)) => {
                let urls: Vec<String> = sources
                    .iter()
                    .map(|(path, _)| path.to_string_lossy().into_owned())
                    .collect();
                let sm_files: Vec<SourceFile<'_>> = urls
                    .iter()
                    .zip(&sources)
                    .map(|(url, (_, text))| SourceFile {
                        url: url.as_str(),
                        text: text.as_str(),
                    })
                    .collect();
                let dev_files = emit_dev_build_on(&program, &sm_files, None, Slots::ONE);
                writeln!(out, "OK\t{}\t{}\t{}", p.name, dev_files.len(), files_signature(&dev_files))?;
            }
            Err(err) => {
                writeln!(out, "ERR\t{}\t{}", p.name, sanitize(&err.to_string()))?;
            }
        }
    }
    Ok(())
}

fn run_bench(jobs: u64, out: &mut impl Write) -> io::Result<()> {
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin)?;
    let cases = parse_project_cases(&stdin);
    let slots = Slots::new(jobs as usize).unwrap_or(Slots::ONE);
    let iters = 5usize;
    let mut checksum: u64 = 0;

    let run_once = |cases: &[ProjectCase], cs: &mut u64| {
        for p in cases {
            let mut host = MacroHost::new();
            host.opaque_packages = true;
            let opts = AnalysisOptions {
                warning_mode: true,
                ..Default::default()
            };
            let mut warnings = Vec::new();
            let (program, sources) = analyze_namespace_entry_recorded(
                &p.entry,
                &[p.root.clone()],
                &mut host,
                opts,
                &mut warnings,
                EntryRecorders::default(),
            )
            .expect("bench project compiles");
            let urls: Vec<String> = sources
                .iter()
                .map(|(path, _)| path.to_string_lossy().into_owned())
                .collect();
            let sm_files: Vec<SourceFile<'_>> = urls
                .iter()
                .zip(&sources)
                .map(|(url, (_, text))| SourceFile {
                    url: url.as_str(),
                    text: text.as_str(),
                })
                .collect();
            let dev_files = emit_dev_build_on(&program, &sm_files, None, slots);
            for f in &dev_files {
                *cs = cs.wrapping_add(f.text.len() as u64);
            }
        }
    };

    // Warmup
    let mut dummy = 0u64;
    run_once(&cases, &mut dummy);

    let t0 = Instant::now();
    for _ in 0..iters {
        let mut cs = 0u64;
        run_once(&cases, &mut cs);
        checksum = cs;
    }
    let total_ms = t0.elapsed().as_secs_f64() * 1000.0;
    writeln!(
        out,
        "BENCH\tjobs={}\tprojects={}\titers={}\ttotal_ms={:.3}\tchecksum={}",
        jobs,
        cases.len(),
        iters,
        total_ms,
        checksum
    )?;
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    match mode {
        "suite" => run_suite(&mut stdout)?,
        "projects" => run_projects(&mut stdout)?,
        "bench" => {
            let jobs = args
                .get(2)
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(1);
            run_bench(jobs, &mut stdout)?;
        }
        _ => {
            eprintln!("usage: blood_stage6c_dev_oracle suite|projects|bench [jobs]");
            std::process::exit(2);
        }
    }
    stdout.flush()?;
    Ok(())
}
