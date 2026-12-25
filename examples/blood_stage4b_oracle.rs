use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::time::Instant;

use light_cljs::analyzer::{analyze, ExprId, ExprKind, GlobalId, LocalId, Program};
use light_cljs::call_shapes::{
    self, analyze_for_inlining_with_slots, closed_functions, CallShapes, Entry, FunctionShape,
    Placement,
};
use light_cljs::inference::{Inference, ProgramFacts};
use light_cljs::rta;
use light_cljs::scheduler::Slots;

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

fn sanitize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\\' => out.push_str("\\\\"),
            _ => out.push(ch),
        }
    }
    out
}

fn flatten_top(program: &Program, id: ExprId, out: &mut Vec<ExprId>) {
    if let ExprKind::Do(items) = &program.exprs[id.0].kind {
        for &child in items {
            flatten_top(program, child, out);
        }
    } else {
        out.push(id);
    }
}

fn b01(v: bool) -> u8 {
    if v {
        1
    } else {
        0
    }
}

fn opt_u64(out: &mut String, v: Option<usize>) {
    match v {
        Some(x) => {
            let _ = write!(out, "{x}");
        }
        None => out.push('-'),
    }
}

fn push_unit_sites(out: &mut String, label: &str, items: &[(&str, ExprId)]) {
    out.push_str(label);
    out.push_str(" [");
    for (i, (u, e)) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{u}:{}", e.0);
    }
    out.push_str("]\n");
}

fn dump_shapes(out: &mut String, prefix: &str, program: &Program, shapes: &CallShapes) {
    let _ = writeln!(
        out,
        "{prefix} direct={} hoisted={}",
        shapes.direct_calls(),
        shapes.hoisted_methods()
    );
    for g in 0..program.globals.len() {
        let gid = GlobalId(g);
        let once = b01(shapes.defined_once(gid));
        let cl = b01(shapes.closed(gid));
        match shapes.function(gid) {
            FunctionShape::Generic => {
                let _ = writeln!(out, "{prefix}G {g} Gen o={once} c={cl}");
            }
            FunctionShape::Single { function, closed } => {
                let _ = writeln!(
                    out,
                    "{prefix}G {g} S({},{}) o={once} c={cl}",
                    function.0,
                    b01(closed)
                );
            }
            FunctionShape::Entries {
                function,
                dispatcher,
                rerun,
            } => {
                let used = match &program.exprs[function.0].kind {
                    ExprKind::Fn { methods, .. } => {
                        let mut s = String::new();
                        for m in 0..methods.len() {
                            s.push(if shapes.entry_used(gid, m) { '1' } else { '0' });
                        }
                        s
                    }
                    _ => String::new(),
                };
                let _ = writeln!(
                    out,
                    "{prefix}G {g} E({},{},{}) u={used} o={once} c={cl}",
                    function.0,
                    b01(dispatcher),
                    b01(rerun)
                );
            }
        }
    }
    for i in 0..program.exprs.len() {
        if let Some(d) = shapes.call(ExprId(i)) {
            let _ = write!(out, "{prefix}C {i} f={} m={} e=", d.function.0, d.method);
            match d.entry {
                None => out.push('-'),
                Some(Entry::Global { global, method }) => {
                    let _ = write!(out, "G:{}:{method}", global.0);
                }
                Some(Entry::Scoped { local, method }) => {
                    let _ = write!(out, "S:{}:{method}", local.0);
                }
                Some(Entry::Hoisted { function, method }) => {
                    let _ = write!(out, "H:{}:{method}", function.0);
                }
            }
            out.push_str(" r=");
            opt_u64(out, d.rest);
            let _ = writeln!(out, " recv={}", b01(d.receiver));
        }
    }
    for lf in shapes.local_functions() {
        let _ = write!(out, "{prefix}LF l={} f={} p=", lf.local.0, lf.function.0);
        for p in lf.placements.iter() {
            out.push(match p {
                Placement::Hoisted => 'H',
                Placement::Scoped => 'S',
                Placement::Unused => 'U',
            });
        }
        out.push('\n');
    }
    // Check local_function lookup consistency
    for l in 0..program.locals.len() {
        if let Some(lf) = shapes.local_function(LocalId(l)) {
            let _ = writeln!(out, "{prefix}LFL {l}={}", lf.function.0);
        }
    }
}

fn expr_tag_summary(out: &mut String, program: &Program, idx: usize) {
    match &program.exprs[idx].kind {
        ExprKind::Nil => out.push_str("Nil"),
        ExprKind::DefType {
            record,
            global,
            layout,
            methods,
        } => {
            let _ = write!(
                out,
                "DefType(r={},g={},c={},mc={},m={})",
                b01(*record),
                global.0,
                layout.constructor.map_or(-1i64, |g| g.0 as i64),
                layout.map_constructor.map_or(-1i64, |g| g.0 as i64),
                methods.len()
            );
        }
        ExprKind::Reify { methods, .. } => {
            let _ = write!(out, "Reify(m={})", methods.len());
        }
        ExprKind::ExtendType { methods, .. } => {
            let _ = write!(out, "ExtendType(m={})", methods.len());
        }
        ExprKind::DefProtocol {
            global, methods, ..
        } => {
            let _ = write!(out, "DefProtocol(g={},m={})", global.0, methods.len());
        }
        ExprKind::String(sid) => {
            let s = String::from_utf16_lossy(&program.strings[sid.0]);
            let _ = write!(out, "Str({})", sanitize(&s));
        }
        _ => out.push('_'),
    }
}

fn build_candidates(program: &Program, top: &[ExprId]) -> Vec<bool> {
    let mut candidates = vec![false; program.exprs.len()];
    for &id in top {
        if matches!(program.exprs[id.0].kind, ExprKind::Def { .. }) {
            candidates[id.0] = true;
        }
    }
    candidates
}

fn dump_program_stage4b(out: &mut String, mut program: Program) {
    let mut top = Vec::new();
    flatten_top(&program, program.root, &mut top);
    let facts = ProgramFacts::new(&program, &top);
    let closed = closed_functions(&program, &[]);
    let inf = Inference::new(&program, facts, &closed);
    let candidates = build_candidates(&program, &top);
    let mut retained = vec![true; program.globals.len()];

    let inl_shapes = analyze_for_inlining_with_slots(&program, &[], Slots::ONE);
    dump_shapes(out, "INL_", &program, &inl_shapes);

    let no_inf_shapes = call_shapes::analyze(&program, None, &[]);
    dump_shapes(out, "NOINF_", &program, &no_inf_shapes);

    let analysis = rta::analyze_with_slots(&program, &inf, &candidates, &[], Slots::ONE);
    let _ = write!(
        out,
        "RTA basis={} lean_multi={} full_filter={} full_remove={} statics=",
        b01(analysis.names_basis()),
        b01(analysis.lean_multimethods()),
        b01(analysis.keeps_full_filter()),
        b01(analysis.keeps_full_remove()),
    );
    opt_u64(out, analysis.names_type_static().map(|e| e.0));
    out.push_str(" tables=");
    opt_u64(out, analysis.needs_multi_tables().map(|e| e.0));
    out.push('\n');

    let mut direct: Vec<(usize, &str)> = analysis
        .direct_calls()
        .iter()
        .map(|(e, s)| (e.0, s.as_str()))
        .collect();
    direct.sort_unstable_by_key(|&(id, _)| id);
    out.push_str("RTA_DIRECT [");
    for (i, (id, slot)) in direct.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{id}:{slot}");
    }
    out.push_str("]\n");

    push_unit_sites(out, "RTA_MEMBERS", analysis.named_member_units());
    push_unit_sites(out, "RTA_RECMETH", analysis.named_record_methods());
    push_unit_sites(out, "RTA_DECLS", analysis.named_protocol_declarations());
    push_unit_sites(out, "RTA_LOADABLE", analysis.named_loadable_members());

    let orig_strings = program.strings.len();
    let rewrite = analysis.apply(&mut program, &mut retained, &candidates);
    let _ = writeln!(
        out,
        "REWRITE rem={} uninst={} drop_m={} devirt={}",
        rewrite.removed_definitions,
        rewrite.uninstantiated_types,
        rewrite.dropped_methods,
        rewrite.devirtualized_calls
    );
    out.push_str("RETAINED ");
    for &b in &retained {
        out.push(if b { '1' } else { '0' });
    }
    out.push('\n');

    for i in 0..program.exprs.len() {
        let mut s = String::new();
        expr_tag_summary(&mut s, &program, i);
        if s != "_" {
            let _ = writeln!(out, "POST {i} {s}");
        }
    }
    let _ = writeln!(out, "NEW_STRS {}", program.strings.len() - orig_strings);

    let full_shapes = call_shapes::analyze(&program, Some(&inf), &[]);
    dump_shapes(out, "FULL_", &program, &full_shapes);
}

fn process_source(out: &mut String, source: &str) {
    let tree = match light_cljs::parse(source) {
        Ok(t) => t,
        Err(e) => {
            let _ = writeln!(out, "PARSE_ERR {}", sanitize(&format!("{:?}", e.kind)));
            return;
        }
    };
    let program = match analyze(source, &tree) {
        Ok(p) => p,
        Err(e) => {
            let _ = writeln!(out, "ERR {}", sanitize(&e.to_string()));
            return;
        }
    };
    dump_program_stage4b(out, program);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("");
    let mut stdin_buf = String::new();
    let mut out = String::new();

    if cmd == "dump-multi-table-ops" {
        let table = rta::multi_table_core_ops();
        for (row, &val) in table.iter().enumerate() {
            if val {
                let _ = writeln!(out, "{row}");
            }
        }
        let _ = io::stdout().write_all(out.as_bytes());
        return;
    }

    let _ = io::stdin().read_to_string(&mut stdin_buf);
    match cmd {
        "dump-hex" => {
            for line in stdin_buf.lines() {
                if line.is_empty() {
                    continue;
                }
                let Some((label, hex)) = line.split_once('\t') else {
                    continue;
                };
                let src = decode_hex(hex);
                let _ = writeln!(out, "=== CASE {label} ===");
                process_source(&mut out, &src);
            }
        }
        "dump-files" => {
            for path in stdin_buf.lines() {
                if path.is_empty() {
                    continue;
                }
                let src = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
                let _ = writeln!(out, "=== FILE {path} ===");
                process_source(&mut out, &src);
            }
        }
        "bench-stage4b" => {
            let mut items: Vec<(Program, Inference, Vec<bool>)> = Vec::new();
            for path in stdin_buf.lines() {
                if path.is_empty() {
                    continue;
                }
                let src = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
                let Ok(tree) = light_cljs::parse(&src) else {
                    continue;
                };
                let Ok(prog) = analyze(&src, &tree) else {
                    continue;
                };
                let mut top = Vec::new();
                flatten_top(&prog, prog.root, &mut top);
                let facts = ProgramFacts::new(&prog, &top);
                let closed = closed_functions(&prog, &[]);
                let inf = Inference::new(&prog, facts, &closed);
                let candidates = build_candidates(&prog, &top);
                items.push((prog, inf, candidates));
            }
            let run_once = || -> u64 {
                let mut sum = 0u64;
                for (prog, inf, candidates) in &items {
                    let ta = rta::analyze_with_slots(prog, inf, candidates, &[], Slots::ONE);
                    let fs = call_shapes::analyze(prog, Some(inf), &[]);
                    let ins = analyze_for_inlining_with_slots(prog, &[], Slots::ONE);
                    sum = sum.wrapping_add(
                        (ta.direct_calls().len() as u64).wrapping_mul(31)
                            ^ (fs.direct_calls() as u64).wrapping_mul(17)
                            ^ (fs.hoisted_methods() as u64).wrapping_mul(13)
                            ^ (ins.direct_calls() as u64).wrapping_mul(7)
                            ^ (b01(ta.names_basis()) as u64),
                    );
                }
                std::hint::black_box(sum)
            };
            let _ = run_once();
            let iters = 5;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                checksum = run_once();
            }
            let avg_ms = start.elapsed().as_secs_f64() * 1000.0 / (iters as f64);
            let _ = writeln!(
                out,
                "RUST_STAGE4B avg_ms={avg_ms:.3} checksum={checksum} files={}",
                items.len()
            );
        }
        _ => {
            let _ = writeln!(io::stderr(), "unknown command: {cmd}");
            std::process::exit(2);
        }
    }
    let _ = io::stdout().write_all(out.as_bytes());
}
