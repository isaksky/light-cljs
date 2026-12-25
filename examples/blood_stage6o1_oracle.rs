// Differential oracle for Stage 6O-1: artifact_capture & artifact_install.
// Zero edits to Rust src/ or crates/.
use light_cljs::artifact_codec::{self, DecodeLimits};
use light_cljs::namespace_artifact::NamespaceArtifact;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write};
use std::time::Instant;

fn describe_summary(a: &NamespaceArtifact) -> String {
    let mut out = String::new();
    let h = &a.header;
    let ac_s = match h.policy.array_checks {
        light_cljs::namespace_artifact::ArrayChecks::Off => "Off",
        light_cljs::namespace_artifact::ArrayChecks::Warn => "Warn",
        light_cljs::namespace_artifact::ArrayChecks::Error => "Error",
    };
    let _ = write!(
        out,
        "ns={} path={} len={} ext={:?} rc={} entry={} root={} pol={},{},{ac_s}",
        h.namespace,
        h.path,
        h.source_length,
        h.extension,
        if h.reader_conditionals { 1 } else { 0 },
        if h.entry { 1 } else { 0 },
        h.root.0,
        if h.policy.warning_mode { 1 } else { 0 },
        if h.policy.checked_arrays { 1 } else { 0 }
    );
    if let Some(hf) = &h.compile_half {
        let _ = write!(out, " half={}:{}:{:?}", hf.path, hf.source_length, hf.extension);
    }
    if let Some(sn) = &h.source_name {
        let _ = write!(out, " sname={sn}");
    }
    out.push('\n');
    let d = &a.declarations;
    let _ = writeln!(
        out,
        "decl globals={} protos={} recc={} fields={} tm={} mfn={} macros={} aliases={} reqs={} refers={} excl={} jsref={} imp={} ren={} nsimp={} lazy={}",
        d.globals.len(),
        d.protocols.len(),
        d.record_constructors.len(),
        d.field_bindings.len(),
        d.type_methods.len(),
        d.macro_functions.len(),
        d.macros.len(),
        d.aliases.len(),
        d.requires.len(),
        d.refers.len(),
        d.excludes.len(),
        d.js_refers.len(),
        d.imports.len(),
        d.renames.len(),
        d.namespace_imports.len(),
        d.lazy_targets.len()
    );
    let _ = writeln!(
        out,
        "ir exprs={} locals={} recurs={} strings={} names={} jsg={}",
        a.ir.exprs.len(),
        a.ir.locals.len(),
        a.ir.recur_targets.len(),
        a.ir.strings.len(),
        a.ir.named_literals.len(),
        a.ir.js_globals.len()
    );
    let _ = writeln!(
        out,
        "patches={} units={} regs={} warns={} exps={} refns={} refg={} reg={}",
        a.patches.len(),
        a.units.units.len(),
        a.units.registrations.len(),
        a.diagnostics.warnings.len(),
        a.diagnostics.expansions.len(),
        a.references.namespaces.len(),
        a.references.globals.len(),
        a.registry.len()
    );
    if let Some(b) = &a.bodies {
        let _ = writeln!(
            out,
            "bodies exprs={} declg={} patches={} ph={} charges={}",
            b.ir.exprs.len(),
            b.declarations.globals.len(),
            b.patches.len(),
            b.placeholders.len(),
            b.charges.len()
        );
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let lim = DecodeLimits::default();
    match mode {
        "inspect" => {
            let path = &args[2];
            let bs = fs::read(path).expect("read artifact");
            let (_, art) = artifact_codec::decode(&bs, &lim, &|| false).expect("decode artifact");
            let s = describe_summary(&art);
            io::stdout().write_all(s.as_bytes()).expect("write");
        }
        "bench" => {
            let b0 = fs::read(&args[2]).expect("read a0");
            let b1 = fs::read(&args[3]).expect("read a1");
            // Warmup
            let (_, d0) = artifact_codec::decode(&b0, &lim, &|| false).expect("dec0");
            let (_, d1) = artifact_codec::decode(&b1, &lim, &|| false).expect("dec1");
            let _ = d0.ir.exprs.len() + d1.ir.exprs.len();
            let mut best = u64::MAX;
            let mut chk = 0usize;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut acc = 0usize;
                for _ in 0..20 {
                    let (_, a0) = artifact_codec::decode(&b0, &lim, &|| false).expect("dec0");
                    let (_, a1) = artifact_codec::decode(&b1, &lim, &|| false).expect("dec1");
                    acc += a0.ir.exprs.len() + a1.ir.exprs.len();
                }
                let dt = t0.elapsed().as_nanos() as u64;
                chk = acc;
                if dt < best {
                    best = dt;
                }
            }
            println!(
                "bench artifact-decode-install ms={:.3} checksum={chk}",
                best as f64 / 1_000_000.0
            );
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
}
