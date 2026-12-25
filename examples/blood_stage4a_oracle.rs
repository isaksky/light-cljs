use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::time::Instant;

use light_cljs::analyzer::{analyze, CoreFnId, ExprId, ExprKind, GlobalId, LocalId, Program};
use light_cljs::call_shapes::{closed_functions, ClosedFunctions};
use light_cljs::inference::{
    short_circuit, Definition, Inference, Known, ProgramFacts, TypeRole,
};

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

fn push_known(out: &mut String, k: Known) {
    match k {
        Known::Unknown => out.push('U'),
        Known::Function(id) => {
            let _ = write!(out, "F{}", id.0);
        }
        Known::Instance(g) => {
            let _ = write!(out, "I{}", g.0);
        }
        Known::Vector => out.push('V'),
        Known::Array => out.push('A'),
    }
}

fn push_opt_u64(out: &mut String, v: Option<usize>) {
    match v {
        Some(x) => {
            let _ = write!(out, "{x}");
        }
        None => out.push('-'),
    }
}

fn type_bits(ty: light_cljs::core_operations::Type) -> u16 {
    use light_cljs::core_operations::Type;
    let classes = [
        Type::NIL,
        Type::BOOLEAN,
        Type::NUMBER,
        Type::STRING,
        Type::KEYWORD,
        Type::SYMBOL,
        Type::FN,
        Type::SEQ,
        Type::VECTOR,
        Type::MAP,
        Type::SET,
        Type::LIST,
        Type::RECORD,
        Type::OBJECT,
        Type::HOST,
    ];
    let mut bits = 0u16;
    for (i, c) in classes.into_iter().enumerate() {
        if ty.contains(c) {
            bits |= 1u16 << i;
        }
    }
    bits
}

fn b01(v: bool) -> u8 {
    if v {
        1
    } else {
        0
    }
}

fn dump_program_stage4a(out: &mut String, program: &Program) {
    let mut top = Vec::new();
    flatten_top(program, program.root, &mut top);
    let facts = ProgramFacts::new(program, &top);
    let closed = closed_functions(program, &[]);
    let inf = Inference::new(program, facts, &closed);
    let f = inf.facts();

    let _ = write!(
        out,
        "FACTS core_proto={} core_slots={} proto_named={} equiv={} equiv_name={} recv_fn={} vec={} me={} set={} tr={} wm={} red={} vary={} assoc_in={} dis_upd={} edit_cand={} cond_edit={} has_var={} var_ifn={} var_deref={} dyn_eval={} cmw=",
        b01(f.core_protocols_intact()),
        b01(f.core_slots_runtime_only()),
        b01(f.protocol_members_named()),
        b01(f.implements_equiv()),
        b01(f.equiv_by_name()),
        b01(f.receives_functions()),
        b01(f.implements_vector()),
        b01(f.implements_map_entry()),
        b01(f.implements_set()),
        b01(f.implements_transient()),
        b01(f.implements_with_meta()),
        b01(f.implements_reduce()),
        b01(f.has_vary_meta()),
        b01(f.has_assoc_in()),
        b01(f.has_dissoc_or_update()),
        b01(f.has_map_edit_chain_candidate()),
        b01(f.has_cond_map_edit()),
        b01(f.has_var()),
        b01(f.var_ifn_extended()),
        b01(f.var_deref_extended()),
        b01(f.has_dynamic_eval()),
    );
    push_opt_u64(out, f.core_method_write().map(|e| e.0));
    out.push('\n');

    let mask_ops = [
        ("ICollection", CoreFnId::ICollection),
        ("IList", CoreFnId::IList),
        ("ISequential", CoreFnId::ISequential),
        ("IVector", CoreFnId::IVector),
        ("IMap", CoreFnId::IMap),
        ("ISet", CoreFnId::ISet),
        ("IRecord", CoreFnId::IRecord),
        ("IDeref", CoreFnId::IDeref),
        ("ISeq", CoreFnId::ISeq),
    ];
    out.push_str("MASKS");
    for (name, op) in mask_ops {
        let _ = write!(out, " {name}={}", b01(f.core_predicate_mask_only(op)));
    }
    out.push('\n');

    let rep = f.replaced_names();
    out.push_str("REPLACED [");
    for (i, r) in rep.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(r);
    }
    out.push_str("]\n");

    let na = f.nested_assocs();
    out.push_str("NESTED_ASSOCS [");
    for (i, e) in na.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}", e.0);
    }
    out.push_str("]\n");

    for g in 0..program.globals.len() {
        let gid = GlobalId(g);
        let lkp = b01(f.implements_lookup(gid));
        match f.definition(gid) {
            Definition::Unknown => {
                let _ = writeln!(out, "G {g} U lkp={lkp}");
            }
            Definition::Def(e) => {
                let _ = writeln!(out, "G {g} D({}) lkp={lkp}", e.0);
            }
            Definition::Type {
                definition,
                type_global,
                role,
                record,
            } => {
                let rtag = match role {
                    TypeRole::Constructor => "C",
                    TypeRole::Factory => "F",
                    TypeRole::MapFactory => "M",
                };
                let _ = writeln!(
                    out,
                    "G {g} T{rtag}({},{},{}) lkp={lkp}",
                    definition.0,
                    type_global.0,
                    b01(record)
                );
            }
            Definition::Protocol(e) => {
                let _ = writeln!(out, "G {g} P({}) lkp={lkp}", e.0);
            }
        }
    }

    let mut proto_keys: Vec<String> = program
        .protocols
        .keys()
        .map(|p| {
            let b = &program.globals[p.0];
            format!("{}/{}", b.namespace, b.name)
        })
        .collect();
    proto_keys.sort();
    proto_keys.dedup();
    for key in proto_keys {
        if let Some(imp) = f.implementors(&key) {
            out.push_str("PROTO ");
            out.push_str(&sanitize(&key));
            let _ = write!(out, " cls={} sole=", type_bits(imp.classes));
            push_opt_u64(out, imp.sole.map(|g| g.0));
            out.push('\n');
        }
    }

    dump_closed(out, program, &closed);
    dump_inference(out, program, &inf);
}

fn dump_closed(out: &mut String, program: &Program, closed: &ClosedFunctions) {
    let _ = writeln!(
        out,
        "CLOSED inh={} atoms={} len={} empty={}",
        b01(closed.inherits()),
        closed.atoms(),
        closed.len(),
        b01(closed.is_empty()),
    );
    out.push_str("CFNS [");
    let mut first = true;
    for i in 0..program.exprs.len() {
        let eid = ExprId(i);
        if closed.closed(eid) {
            if !first {
                out.push(',');
            }
            first = false;
            let _ = write!(out, "{i}");
        }
    }
    out.push_str("]\n");

    out.push_str("CCALLS [");
    first = true;
    for i in 0..program.exprs.len() {
        if let Some((f, m)) = closed.call(ExprId(i)) {
            if !first {
                out.push(',');
            }
            first = false;
            let _ = write!(out, "{i}:{}:{m}", f.0);
        }
    }
    out.push_str("]\n");

    out.push_str("CCBS [");
    first = true;
    for i in 0..program.exprs.len() {
        for (arg_idx, f) in closed.callbacks(ExprId(i)) {
            if !first {
                out.push(',');
            }
            first = false;
            let _ = write!(out, "{i}:{arg_idx}:{}", f.0);
        }
    }
    out.push_str("]\n");

    out.push_str("CIMPLS [");
    for (idx, imp) in closed.implementations().iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}:{}:{}", imp.global.0, imp.owner.0, imp.method);
    }
    out.push_str("]\n");

    out.push_str("CDISPS [");
    first = true;
    for i in 0..program.exprs.len() {
        let items: Vec<usize> = closed.dispatch(ExprId(i)).map(|(idx, _)| idx).collect();
        if !items.is_empty() {
            if !first {
                out.push(',');
            }
            first = false;
            let _ = write!(out, "{i}:");
            for (k, idx) in items.iter().enumerate() {
                if k > 0 {
                    out.push('|');
                }
                let _ = write!(out, "{idx}");
            }
        }
    }
    out.push_str("]\n");

    out.push_str("CATOMS [");
    first = true;
    for i in 0..program.exprs.len() {
        if let Some(a) = closed.atom(ExprId(i)) {
            if !first {
                out.push(',');
            }
            first = false;
            let _ = write!(out, "{i}:{a}");
        }
    }
    out.push_str("]\n");
}

fn dump_inference(out: &mut String, program: &Program, inf: &Inference) {
    let _ = writeln!(
        out,
        "INFER rounds={} typed_params={}",
        inf.rounds(),
        inf.typed_parameters()
    );
    for i in 0..program.exprs.len() {
        let eid = ExprId(i);
        let v = inf.value(eid);
        let _ = write!(out, "E {i} ty={} k=", type_bits(v.ty));
        push_known(out, v.known);
        let _ = write!(out, " ety={} ek=", type_bits(v.elements.ty));
        push_known(out, v.elements.known);
        match &program.exprs[i].kind {
            ExprKind::Call { .. } => {
                out.push_str(" callee=");
                push_opt_u64(out, inf.callee(program, eid).map(|e| e.0));
            }
            ExprKind::Fn { .. } => {
                let r = inf.returns(program, eid);
                let _ = write!(out, " ret={}/", type_bits(r.ty));
                push_known(out, r.known);
                let _ = write!(out, "/{}/", type_bits(r.elements.ty));
                push_known(out, r.elements.known);
            }
            _ => {}
        }
        out.push('\n');
    }
    for i in 0..program.locals.len() {
        let lid = LocalId(i);
        let v = inf.local(lid);
        let _ = write!(out, "L {i} ty={} k=", type_bits(v.ty));
        push_known(out, v.known);
        let _ = write!(out, " ety={} ek=", type_bits(v.elements.ty));
        push_known(out, v.elements.known);
        let _ = writeln!(out, " u={} p={}", inf.uses(lid), b01(inf.pinned(lid)));
    }
    for i in 0..program.exprs.len() {
        if let ExprKind::Let { bindings, body } = &program.exprs[i].kind {
            if let Some((tmp, init, other, is_and)) = short_circuit(program, bindings, *body) {
                let _ = writeln!(
                    out,
                    "SC {i} {}:{}:{}:{}",
                    tmp.0,
                    init.0,
                    other.0,
                    b01(is_and)
                );
            }
        }
    }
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
    dump_program_stage4a(out, &program);
}

fn stage4a_checksum(program: &Program, inf: &Inference, closed: &ClosedFunctions) -> u64 {
    let f = inf.facts();
    let h = (inf.rounds() as u64).wrapping_mul(31)
        ^ (inf.typed_parameters() as u64).wrapping_mul(17)
        ^ (type_bits(inf.ty(program.root)) as u64)
        ^ (closed.len() as u64).wrapping_mul(13)
        ^ (closed.atoms() as u64).wrapping_mul(7)
        ^ (b01(f.core_protocols_intact()) as u64);
    h
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("");
    let mut stdin_buf = String::new();
    let _ = io::stdin().read_to_string(&mut stdin_buf);
    let mut out = String::new();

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
        "bench-stage4a" => {
            let mut progs: Vec<(Program, Vec<ExprId>)> = Vec::new();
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
                progs.push((prog, top));
            }
            let run_once = || -> u64 {
                let mut sum = 0u64;
                for (prog, top) in &progs {
                    let facts = ProgramFacts::new(prog, top);
                    let closed = closed_functions(prog, &[]);
                    let inf = Inference::new(prog, facts, &closed);
                    sum = sum.wrapping_add(stage4a_checksum(prog, &inf, &closed));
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
                "RUST_STAGE4A avg_ms={avg_ms:.3} checksum={checksum} files={}",
                progs.len()
            );
        }
        _ => {
            let _ = writeln!(io::stderr(), "unknown command: {cmd}");
            std::process::exit(2);
        }
    }
    let _ = io::stdout().write_all(out.as_bytes());
}
