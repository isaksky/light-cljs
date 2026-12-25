use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::time::Instant;

use light_cljs::analyzer::{analyze, ExprId, ExprKind, Program};
use light_cljs::assoc_in_fusion;
use light_cljs::call_shapes::{self, closed_functions};
use light_cljs::cond_edit_fusion;
use light_cljs::edit_analysis;
use light_cljs::emitter::{
    emit_application, emit_application_parallel, emit_js_unit, emit_namespace_registration,
    emit_unit_mode, Application, EmittedCode,
};
use light_cljs::folding;
use light_cljs::generated_names;
use light_cljs::inference::{Inference, ProgramFacts};
use light_cljs::mixed_edit_fusion::{self, RepeatedUpdates};
use light_cljs::rta;
use light_cljs::runtime_slice::{EmittedRuntime, RuntimeEmbedding};
use light_cljs::scheduler::Slots;
use light_cljs::sha256;
use light_cljs::source_map::{SourceFile, SourceMapping};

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

fn flatten_top(p: &Program, id: ExprId, out: &mut Vec<ExprId>) {
    if let ExprKind::Do(items) = &p.exprs[id.0].kind {
        for &item in items {
            flatten_top(p, item, out);
        }
    } else {
        out.push(id);
    }
}

fn build_candidates(p: &Program, top: &[ExprId]) -> Vec<bool> {
    let mut candidates = vec![false; p.exprs.len()];
    for &id in top {
        if matches!(p.exprs[id.0].kind, ExprKind::Def { .. }) {
            candidates[id.0] = true;
        }
    }
    candidates
}

fn emb_name(e: RuntimeEmbedding) -> &'static str {
    match e {
        RuntimeEmbedding::None => "None",
        RuntimeEmbedding::Whole => "Whole",
        RuntimeEmbedding::Slice => "Slice",
    }
}

fn push_rt_summary(out: &mut String, rt: &EmittedRuntime) {
    let c = rt.constants;
    let ub_len = rt.unit_bytes.as_ref().map_or(0, |v| v.len());
    let ub_sum: usize = rt
        .unit_bytes
        .as_ref()
        .map_or(0, |v| v.iter().copied().sum());
    let _ = write!(
        out,
        "emb={} rtb={} ubl={} ubs={} ce={} cc={} cf={} cl={} cb={}",
        emb_name(rt.embedding),
        rt.bytes,
        ub_len,
        ub_sum,
        c.entries,
        c.composites,
        c.functions,
        c.lazy,
        c.bytes
    );
}

fn join_code(code: &EmittedCode) -> String {
    match code {
        EmittedCode::Single(s) => s.clone(),
        EmittedCode::Pieces { pieces, total_len, .. } => {
            let mut s = String::with_capacity(*total_len);
            for p in pieces {
                s.push_str(p);
            }
            s
        }
    }
}

fn map_json(mp: &Option<SourceMapping>, src: &str) -> String {
    match mp {
        Some(m) => m.to_json(
            Some("out.js"),
            &[SourceFile {
                url: "in.cljs",
                text: src,
            }],
            false,
        ),
        None => String::new(),
    }
}

fn none_app<'a>(retained: &'a [bool], calls: &'a HashMap<ExprId, usize>) -> Application<'a> {
    Application {
        globals: retained,
        calls,
        direct: None,
        inference: None,
        methods: None,
        entries: None,
        repeated_updates: None,
        keyword_assocs: None,
        cond_edits: None,
        basis: true,
        type_static: None,
        member_units: &[],
        record_methods: &[],
        protocol_declarations: &[],
        loadable_members: &[],
        multi_tables: None,
        lean_multi: false,
        vary_meta_mutable_locals: None,
        keeps_full_filter: true,
        keeps_full_remove: true,
        pooled_var_symbols: None,
        const_vars: None,
        shapes: None,
        terse: false,
    }
}

struct AdvState {
    prog: Program,
    retained: Vec<bool>,
    empty_calls: HashMap<ExprId, usize>,
    inf: Inference,
    ta: rta::TypeAnalysis,
    lookups: HashMap<ExprId, usize>,
    repeats: RepeatedUpdates,
    kw: edit_analysis::KeywordAssocs,
    ce: cond_edit_fusion::EditCalls,
    shapes: call_shapes::CallShapes,
}

impl AdvState {
    fn build(mut prog: Program) -> Self {
        let mut top = Vec::new();
        flatten_top(&prog, prog.root, &mut top);
        let mut facts = ProgramFacts::new(&prog, &top);
        let ag = assoc_in_fusion::share_assoc_in_ancestors(&mut prog, &facts);
        if ag > 0 {
            facts.extend_exprs_keeping_vary_meta(prog.exprs.len());
        }
        let mut repeats: RepeatedUpdates = HashMap::new();
        let mr = mixed_edit_fusion::fuse_mixed_map_edits(&mut prog, &facts, &mut repeats);
        if mr > 0 {
            facts.extend_exprs_keeping_vary_meta(prog.exprs.len());
        }
        let closed = closed_functions(&prog, &[]);
        let inf = Inference::new(&prog, facts, &closed);
        let candidates = build_candidates(&prog, &top);
        let ta = rta::analyze_with_slots(&prog, &inf, &candidates, &[], Slots::ONE);
        let mut retained = vec![true; prog.globals.len()];
        ta.apply(&mut prog, &mut retained, &candidates);
        let lookups = folding::entry_lookups(&prog, inf.facts());
        let kw = edit_analysis::keyword_assocs(&prog, &inf);
        let ce = cond_edit_fusion::analyze(&prog, inf.facts());
        let shapes = call_shapes::analyze(&prog, Some(&inf), &[]);
        AdvState {
            prog,
            retained,
            empty_calls: HashMap::new(),
            inf,
            ta,
            lookups,
            repeats,
            kw,
            ce,
            shapes,
        }
    }

    fn app(&self, terse: bool) -> Application<'_> {
        Application {
            globals: &self.retained,
            calls: &self.empty_calls,
            direct: Some(&[]),
            inference: Some(&self.inf),
            methods: Some(self.ta.direct_calls()),
            entries: Some(&self.lookups),
            repeated_updates: Some(&self.repeats),
            keyword_assocs: Some(&self.kw),
            cond_edits: Some(&self.ce),
            basis: self.ta.names_basis(),
            type_static: self.ta.names_type_static(),
            member_units: self.ta.named_member_units(),
            record_methods: self.ta.named_record_methods(),
            protocol_declarations: self.ta.named_protocol_declarations(),
            loadable_members: self.ta.named_loadable_members(),
            multi_tables: self.ta.needs_multi_tables(),
            lean_multi: self.ta.lean_multimethods(),
            vary_meta_mutable_locals: None,
            keeps_full_filter: self.ta.keeps_full_filter(),
            keeps_full_remove: self.ta.keeps_full_remove(),
            pooled_var_symbols: None,
            const_vars: None,
            shapes: Some(&self.shapes),
            terse,
        }
    }
}

fn push_mode_line(out: &mut String, mode: &str, js: &str, rt: Option<&EmittedRuntime>, mp: &Option<SourceMapping>, src: &str) {
    let _ = write!(out, "  {mode}|{}|{}", js.len(), sha_hex(js));
    if let Some(r) = rt {
        out.push('|');
        push_rt_summary(out, r);
    }
    if mp.is_some() {
        let mj = map_json(mp, src);
        let _ = write!(out, "|sm={}:{}", mj.len(), sha_hex(&mj));
    }
    out.push('\n');
}

fn process_source(out: &mut String, src: &str) {
    match light_cljs::parse(src) {
        Err(e) => {
            let _ = writeln!(out, "PARSE_ERR {:?}", e.kind);
        }
        Ok(tree) => {
            generated_names::with_namespace_scope(7, || match analyze(src, &tree) {
                Err(e) => {
                    let _ = writeln!(out, "ERR {}", e);
                }
                Ok(prog) => {
                    let retained = vec![true; prog.globals.len()];
                    let empty_calls = HashMap::new();
                    let napp = none_app(&retained, &empty_calls);

                    let (js_nu, rt_nu, mp_nu) = emit_application(&prog, napp, false, false);
                    push_mode_line(out, "none_u", &js_nu, Some(&rt_nu), &mp_nu, src);

                    let (js_nm, rt_nm, mp_nm) = emit_application(&prog, napp, true, true);
                    push_mode_line(out, "none_m", &js_nm, Some(&rt_nm), &mp_nm, src);

                    let u0 = emit_js_unit(&prog);
                    push_mode_line(out, "unit", &u0, None, &None, src);

                    let ud = emit_unit_mode(&prog, true);
                    push_mode_line(out, "unit_d", &ud, None, &None, src);

                    let nr = emit_namespace_registration(&prog, None, None);
                    push_mode_line(out, "nsreg", &nr, None, &None, src);

                    let adv = AdvState::build(prog);
                    let app_r = adv.app(false);
                    let (js_ru, rt_ru, mp_ru) = emit_application(&adv.prog, app_r, false, false);
                    push_mode_line(out, "adv_r_u", &js_ru, Some(&rt_ru), &mp_ru, src);

                    let (js_rm, rt_rm, mp_rm) = emit_application(&adv.prog, app_r, true, true);
                    push_mode_line(out, "adv_r_m", &js_rm, Some(&rt_rm), &mp_rm, src);

                    let app_t = adv.app(true);
                    let (js_tu, rt_tu, mp_tu) = emit_application(&adv.prog, app_t, false, false);
                    push_mode_line(out, "adv_t_u", &js_tu, Some(&rt_tu), &mp_tu, src);

                    let (js_tm, rt_tm, mp_tm) = emit_application(&adv.prog, app_t, true, true);
                    push_mode_line(out, "adv_t_m", &js_tm, Some(&rt_tm), &mp_tm, src);

                    let (c_pu, rt_pu, mp_pu) =
                        emit_application_parallel(&adv.prog, app_t, false, false, true, Slots::ONE, true);
                    let js_pu = join_code(&c_pu);
                    push_mode_line(out, "adv_p_u", &js_pu, Some(&rt_pu), &mp_pu, src);

                    let (c_pm, rt_pm, mp_pm) =
                        emit_application_parallel(&adv.prog, app_t, true, true, false, Slots::ONE, true);
                    let js_pm = join_code(&c_pm);
                    push_mode_line(out, "adv_p_m", &js_pm, Some(&rt_pm), &mp_pm, src);
                }
            });
        }
    }
}

fn dump_one(src: &str, mode: &str) -> String {
    let tree = light_cljs::parse(src).expect("parse");
    generated_names::with_namespace_scope(7, || {
        let prog = analyze(src, &tree).expect("analyze");
        let retained = vec![true; prog.globals.len()];
        let empty_calls = HashMap::new();
        let napp = none_app(&retained, &empty_calls);
        match mode {
            "none_u" => emit_application(&prog, napp, false, false).0,
            "none_m" => {
                let (js, _, mp) = emit_application(&prog, napp, true, true);
                format!("{js}\n===SOURCEMAP===\n{}", map_json(&mp, src))
            }
            "unit" => emit_js_unit(&prog),
            "unit_d" => emit_unit_mode(&prog, true),
            "nsreg" => emit_namespace_registration(&prog, None, None),
            _ => {
                let adv = AdvState::build(prog);
                match mode {
                    "adv_r_u" => emit_application(&adv.prog, adv.app(false), false, false).0,
                    "adv_r_m" => {
                        let (js, _, mp) = emit_application(&adv.prog, adv.app(false), true, true);
                        format!("{js}\n===SOURCEMAP===\n{}", map_json(&mp, src))
                    }
                    "adv_t_u" => emit_application(&adv.prog, adv.app(true), false, false).0,
                    "adv_t_m" => {
                        let (js, _, mp) = emit_application(&adv.prog, adv.app(true), true, true);
                        format!("{js}\n===SOURCEMAP===\n{}", map_json(&mp, src))
                    }
                    "adv_p_u" => {
                        join_code(&emit_application_parallel(&adv.prog, adv.app(true), false, false, true, Slots::ONE, true).0)
                    }
                    "adv_p_m" => {
                        let (c, _, mp) = emit_application_parallel(&adv.prog, adv.app(true), true, true, false, Slots::ONE, true);
                        format!("{}\n===SOURCEMAP===\n{}", join_code(&c), map_json(&mp, src))
                    }
                    other => panic!("unknown mode: {other}"),
                }
            }
        }
    })
}

fn bench_once(sources: &[String]) -> u64 {
    let mut sum: u64 = 0;
    for src in sources {
        let Ok(tree) = light_cljs::parse(src) else { continue };
        let res = generated_names::with_namespace_scope(7, || analyze(src, &tree));
        let Ok(prog) = res else { continue };
        let adv = AdvState::build(prog);
        let (js, rt, mp) = emit_application(&adv.prog, adv.app(true), true, true);
        let mj = map_json(&mp, src);
        sum = sum
            .wrapping_add(js.len() as u64)
            .wrapping_add(mj.len() as u64)
            .wrapping_add(rt.bytes as u64)
            .wrapping_add(rt.constants.entries as u64);
    }
    std::hint::black_box(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut out = String::new();

    match cmd {
        "dump-hex" => {
            let mut stdin = String::new();
            io::stdin().read_to_string(&mut stdin).unwrap();
            for line in stdin.lines() {
                if line.is_empty() { continue; }
                let Some((name, hex)) = line.split_once('\t') else { continue };
                let _ = writeln!(out, "=== CASE {name} ===");
                process_source(&mut out, &decode_hex(hex));
            }
        }
        "dump-files" => {
            let mut stdin = String::new();
            io::stdin().read_to_string(&mut stdin).unwrap();
            for line in stdin.lines() {
                let path = line.trim();
                if path.is_empty() { continue; }
                let _ = writeln!(out, "=== FILE {path} ===");
                match fs::read_to_string(path) {
                    Ok(src) => process_source(&mut out, &src),
                    Err(_) => out.push_str("READ_ERR\n"),
                }
            }
        }
        "dump-one" => {
            let src = if let Some(hex) = args.get(2) {
                if hex.starts_with('@') {
                    fs::read_to_string(&hex[1..]).expect("read file")
                } else {
                    decode_hex(hex)
                }
            } else {
                panic!("missing input");
            };
            let mode = args.get(3).map(|s| s.as_str()).unwrap_or("none_u");
            out = dump_one(&src, mode);
        }
        "bench-stage5b" => {
            let mut stdin = String::new();
            io::stdin().read_to_string(&mut stdin).unwrap();
            let mut sources = Vec::new();
            for line in stdin.lines() {
                let path = line.trim();
                if path.is_empty() { continue; }
                if let Ok(src) = fs::read_to_string(path) {
                    if let Ok(tree) = light_cljs::parse(&src) {
                        if generated_names::with_namespace_scope(7, || analyze(&src, &tree)).is_ok() {
                            sources.push(src);
                        }
                    }
                }
            }
            let _ = bench_once(&sources);
            let iters = 5usize;
            let mut times = Vec::with_capacity(iters);
            let mut checksum = 0u64;
            for _ in 0..iters {
                let t0 = Instant::now();
                checksum = bench_once(&sources);
                times.push(t0.elapsed().as_secs_f64() * 1000.0);
            }
            times.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let med_ms = times[times.len() / 2];
            let _ = writeln!(out, "rust stage5b median_ms={med_ms:.3} checksum={checksum} files={}", sources.len());
        }
        _ => {
            eprintln!("usage: blood_stage5b_oracle <dump-hex|dump-files|dump-one|bench-stage5b>");
            std::process::exit(2);
        }
    }

    let _ = io::stdout().write_all(out.as_bytes());
}
