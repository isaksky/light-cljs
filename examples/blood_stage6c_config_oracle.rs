use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Instant;

use light_cljs::BuildConfiguration;
use light_cljs::config_file::{BuildMode, ConfigFile, ConfigMerge};
use light_cljs::sha256;

fn sha_hex(s: &str) -> String {
    sha256::hex(&sha256::digest(s.as_bytes()))
}

fn encode_hex(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        let hi = b >> 4;
        let lo = b & 0x0f;
        out.push(if hi < 10 {
            (b'0' + hi) as char
        } else {
            (b'a' + (hi - 10)) as char
        });
        out.push(if lo < 10 {
            (b'0' + lo) as char
        } else {
            (b'a' + (lo - 10)) as char
        });
    }
    out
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

fn run_build_config(stdin: &str) {
    let mut out = String::new();
    let mut cfg = BuildConfiguration::new();
    let mut name = String::new();
    let mut has_case = false;
    let mut failed = false;
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[0] {
            "CASE" if parts.len() >= 2 => {
                name = parts[1].to_owned();
                cfg = BuildConfiguration::new();
                has_case = true;
                failed = false;
            }
            "INSERT" if parts.len() >= 3 && has_case && !failed => {
                if let Err(err) = cfg.insert(parts[1], &decode_hex(parts[2])) {
                    out.push_str(&format!("ERR\t{name}\t{}\n", sanitize(&err)));
                    failed = true;
                }
            }
            "SET" if parts.len() >= 3 && has_case && !failed => {
                if let Err(err) = cfg.set(parts[1], &decode_hex(parts[2])) {
                    out.push_str(&format!("ERR\t{name}\t{}\n", sanitize(&err)));
                    failed = true;
                }
            }
            "END" if has_case => {
                if !failed {
                    let txt = cfg.text();
                    let fp = sha256::hex(&cfg.fingerprint());
                    out.push_str(&format!("OK\t{name}\t{}\t{fp}\n", encode_hex(&txt)));
                }
                has_case = false;
            }
            _ => {}
        }
    }
    let _ = io::stdout().write_all(out.as_bytes());
}

struct ConfigTestCase {
    name: String,
    path: String,
    source: String,
    envs: Vec<(String, String)>,
    merges: Vec<String>,
    build: String,
    mode: String,
    watch: bool,
}

fn parse_config_cases(stdin: &str) -> Vec<ConfigTestCase> {
    let mut cases = Vec::new();
    let mut cur: Option<ConfigTestCase> = None;
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[0] {
            "CASE" if parts.len() >= 2 => {
                cur = Some(ConfigTestCase {
                    name: parts[1].to_owned(),
                    path: "light-cljs.edn".to_owned(),
                    source: String::new(),
                    envs: Vec::new(),
                    merges: Vec::new(),
                    build: "app".to_owned(),
                    mode: "dev".to_owned(),
                    watch: false,
                });
            }
            "FILE" if parts.len() >= 3 => {
                if let Some(c) = cur.as_mut() {
                    c.path = parts[1].to_owned();
                    c.source = decode_hex(parts[2]);
                }
            }
            "ENV" if parts.len() >= 3 => {
                if let Some(c) = cur.as_mut() {
                    c.envs.push((parts[1].to_owned(), decode_hex(parts[2])));
                }
            }
            "MERGE" if parts.len() >= 2 => {
                if let Some(c) = cur.as_mut() {
                    c.merges.push(decode_hex(parts[1]));
                }
            }
            "RUN" if parts.len() >= 4 => {
                if let Some(c) = cur.as_mut() {
                    c.build = parts[1].to_owned();
                    c.mode = parts[2].to_owned();
                    c.watch = parts[3] == "1";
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

fn eval_config_case(c: &ConfigTestCase) -> Result<String, String> {
    let env = |k: &str| {
        c.envs
            .iter()
            .find(|(ek, _)| ek == k)
            .map(|(_, ev)| ev.clone())
    };
    let cf = ConfigFile::from_source(Path::new(&c.path), c.source.clone(), &env)
        .map_err(|e| e.to_string())?;
    let mut merges = Vec::with_capacity(c.merges.len());
    for (idx, mtext) in c.merges.iter().enumerate() {
        let m = ConfigMerge::parse(idx + 1, mtext, cf.project_dir(), &env)
            .map_err(|e| e.to_string())?;
        merges.push(m);
    }
    let Some(bid) = cf.find_build(&c.build) else {
        return Err(format!("missing build :{}", c.build));
    };
    let mode = if c.mode == "release" {
        BuildMode::Release
    } else {
        BuildMode::Dev
    };
    let bs = cf.settings(bid, mode, &merges).map_err(|e| e.to_string())?;
    Ok(cf.print_config(&bs, &merges, c.watch))
}

fn run_config_file(stdin: &str) {
    let cases = parse_config_cases(stdin);
    let mut out = String::new();
    for c in &cases {
        match eval_config_case(c) {
            Ok(printed) => {
                out.push_str(&format!(
                    "OK\t{}\t{}\t{}\n",
                    c.name,
                    sha_hex(&printed),
                    encode_hex(&printed)
                ));
            }
            Err(msg) => {
                out.push_str(&format!("ERR\t{}\t{}\n", c.name, sanitize(&msg)));
            }
        }
    }
    let _ = io::stdout().write_all(out.as_bytes());
}

fn run_config_bench(stdin: &str) {
    let cases = parse_config_cases(stdin);
    let iters = 50usize;
    let mut checksum = 0usize;
    for round in 0..(iters + 1) {
        let mut cs = 0usize;
        for c in &cases {
            match eval_config_case(c) {
                Ok(printed) => cs += printed.len(),
                Err(msg) => cs += msg.len(),
            }
        }
        if round >= 1 {
            checksum = cs;
        }
    }
    let t0 = Instant::now();
    for _ in 0..iters {
        let mut cs = 0usize;
        for c in &cases {
            match eval_config_case(c) {
                Ok(printed) => cs += printed.len(),
                Err(msg) => cs += msg.len(),
            }
        }
        checksum = cs;
    }
    let elapsed_ns = t0.elapsed().as_nanos();
    let whole_ms = elapsed_ns / 1_000_000;
    let frac_ms = (elapsed_ns % 1_000_000) / 1_000;
    println!(
        "BENCH\tcases={}\titers={iters}\ttotal_ms={whole_ms}.{frac_ms:03}\tchecksum={checksum}",
        cases.len()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("");
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin).unwrap();
    match mode {
        "build-config" => run_build_config(&stdin),
        "config-file" => run_config_file(&stdin),
        "bench" => run_config_bench(&stdin),
        _ => {
            eprintln!("usage: blood_stage6c_config_oracle <build-config|config-file|bench>");
            std::process::exit(2);
        }
    }
}
