// Differential oracle for Stage 7F: bbp-vm numeric-loop JIT backend (jit_plan, jit_arm64, jit_x64) + live MAP_JIT execution.
// Zero edits to Rust src/ or crates/.
use bbp_host::arena::IsolateArena;
use bbp_host::bbp_rt::{ArenaVec, InlineVec};
use bbp_host::bbp_vm::jit;
use bbp_host::bbp_vm::jit_arm64;
use bbp_host::bbp_vm::jit_plan::{self, Body, WordInput};
use bbp_host::bbp_vm::jit_x64;
use bbp_host::bbp_vm::numeric_loop::{LoopIns, LoopMember, LoopOp, LoopWrite, NumericTrace};
use std::time::Instant;

fn fnv_bytes(bs: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bs {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

fn push_hex(out: &mut String, bs: &[u8]) {
    const HEX: &[u8] = b"0123456789abcdef";
    for &b in bs {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 15) as usize] as char);
    }
}

fn li(op: LoopOp, a: i64, b: i64, out: i64, bound: i64) -> LoopIns {
    LoopIns { op, a, b, out, bound }
}
fn lw(slot: i64, reg: i64) -> LoopWrite {
    LoopWrite { slot, reg }
}
fn lm(owner: i64, slot: i64, initial: i64, reg: i64) -> LoopMember {
    LoopMember { owner, slot, initial, reg }
}

fn make_trace(
    steps: i64,
    regs: &[f64],
    code: &[LoopIns],
    cycles: &[LoopWrite],
    writes: &[LoopWrite],
    members: &[LoopMember],
) -> NumericTrace {
    let mut t = NumericTrace::default();
    t.steps = steps;
    for &r in regs {
        t.regs.push(r);
    }
    for &c in code {
        t.code.push(c);
    }
    for &c in cycles {
        t.cycles.push(c);
    }
    for &w in writes {
        t.writes.push(w);
    }
    for &m in members {
        t.members.push(m);
    }
    t
}

fn case_sum_cycle() -> NumericTrace {
    make_trace(
        10,
        &[0.0, 0.0, 0.0, 0.0, 1000.0, 0.0],
        &[
            li(LoopOp::Add, 0, 1, 2, 0),
            li(LoopOp::Inc, 1, 0, 3, 0),
            li(LoopOp::Lt, 3, 4, 5, 0),
            li(LoopOp::GuardTrue, 5, 0, 0, 0),
        ],
        &[lw(0, 0), lw(1, 1)],
        &[lw(0, 2), lw(1, 3)],
        &[],
    )
}

fn case_bitwise_all() -> NumericTrace {
    make_trace(
        12,
        &[12345.0, 678.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        &[
            li(LoopOp::Bitwise, 0, 1, 3, 63),
            li(LoopOp::Bitwise, 3, 1, 4, 64),
            li(LoopOp::Bitwise, 4, 1, 5, 65),
            li(LoopOp::Bitwise, 5, 2, 6, 66),
            li(LoopOp::Bitwise, 6, 2, 7, 67),
            li(LoopOp::Bitwise, 7, 2, 8, 68),
        ],
        &[lw(0, 0)],
        &[lw(0, 8)],
        &[],
    )
}

fn case_arith_all() -> NumericTrace {
    make_trace(
        20,
        &[10.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        &[
            li(LoopOp::Add, 0, 1, 3, 0),
            li(LoopOp::Sub, 3, 2, 4, 0),
            li(LoopOp::Mul, 4, 1, 5, 0),
            li(LoopOp::Div, 5, 2, 6, 0),
            li(LoopOp::Rem, 6, 1, 7, 0),
            li(LoopOp::Neg, 7, 0, 8, 0),
            li(LoopOp::Inc, 8, 0, 9, 0),
            li(LoopOp::Dec, 9, 0, 10, 0),
            li(LoopOp::Eq, 10, 2, 11, 0),
            li(LoopOp::Not, 11, 0, 12, 0),
            li(LoopOp::Select, 4, 6, 13, 12),
        ],
        &[lw(0, 0)],
        &[lw(0, 13)],
        &[],
    )
}

fn case_cmp_guards() -> NumericTrace {
    make_trace(
        15,
        &[5.0, 7.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        &[
            li(LoopOp::Lt, 0, 1, 3, 0),
            li(LoopOp::GuardTrue, 3, 0, 0, 0),
            li(LoopOp::Le, 0, 1, 4, 0),
            li(LoopOp::Not, 4, 0, 5, 0),
            li(LoopOp::GuardFalse, 5, 0, 0, 0),
            li(LoopOp::Gt, 1, 0, 6, 0),
            li(LoopOp::Not, 6, 0, 7, 0),
            li(LoopOp::GuardTrue, 7, 0, 0, 0),
            li(LoopOp::Ge, 1, 0, 8, 0),
            li(LoopOp::GuardFalse, 8, 0, 0, 0),
            li(LoopOp::Eq, 0, 1, 9, 0),
            li(LoopOp::Eq, 0, 0, 10, 0),
            li(LoopOp::GuardTrue, 10, 0, 0, 0),
            li(LoopOp::Add, 0, 9, 11, 0),
        ],
        &[lw(0, 0)],
        &[lw(0, 11)],
        &[],
    )
}

fn case_table_masked() -> NumericTrace {
    make_trace(
        10,
        &[0.0, 0.0, 7.0, 0.0, 0.0, 0.0, 0.0],
        &[
            li(LoopOp::Bitwise, 1, 2, 3, 63),
            li(LoopOp::Element, 3, 4, 4, 8),
            li(LoopOp::Add, 0, 4, 5, 0),
            li(LoopOp::Inc, 1, 0, 6, 0),
        ],
        &[lw(0, 0), lw(1, 1)],
        &[lw(0, 5), lw(1, 6)],
        &[],
    )
}

fn case_table_view_desc() -> NumericTrace {
    make_trace(
        10,
        &[4.0, 0.0, 0.0, 0.0, 0.0],
        &[
            li(LoopOp::ViewRead, 0, 2, 2, 5),
            li(LoopOp::Add, 1, 2, 3, 0),
            li(LoopOp::Dec, 0, 0, 4, 0),
        ],
        &[lw(0, 0), lw(1, 1)],
        &[lw(0, 4), lw(1, 3)],
        &[],
    )
}

fn case_table_dup_dead() -> NumericTrace {
    make_trace(
        8,
        &[1.0, 0.0, 0.0, 0.0, 0.0],
        &[
            li(LoopOp::Index, 0, 3, 2, 6),
            li(LoopOp::Index, 0, 3, 3, 6),
            li(LoopOp::Add, 1, 3, 4, 0),
        ],
        &[lw(1, 1)],
        &[lw(1, 4)],
        &[],
    )
}

fn case_parallel_swap() -> NumericTrace {
    make_trace(
        8,
        &[1.0, 2.0, 0.0, 0.0],
        &[li(LoopOp::Add, 0, 1, 2, 0), li(LoopOp::Sub, 1, 0, 3, 0)],
        &[lw(0, 0), lw(1, 1)],
        &[lw(0, 1), lw(1, 0)],
        &[],
    )
}

fn case_members_separate() -> NumericTrace {
    make_trace(
        8,
        &[1.0, 2.0, 3.0, 0.0, 0.0, 0.0],
        &[
            li(LoopOp::Add, 0, 1, 3, 0),
            li(LoopOp::Inc, 2, 0, 4, 0),
            li(LoopOp::Sub, 3, 4, 5, 0),
        ],
        &[],
        &[lw(10, 5)],
        &[lm(7, 0, 0, 3), lm(7, 1, 2, 4)],
    )
}

fn case_delayed_reload() -> NumericTrace {
    let regs: Vec<f64> = (0..24).map(|i| i as f64).collect();
    make_trace(
        10,
        &regs,
        &[
            li(LoopOp::Add, 0, 1, 12, 0),
            li(LoopOp::Add, 12, 2, 13, 0),
            li(LoopOp::Add, 13, 3, 14, 0),
            li(LoopOp::Add, 14, 4, 15, 0),
            li(LoopOp::Add, 15, 5, 16, 0),
            li(LoopOp::Add, 16, 6, 17, 0),
            li(LoopOp::Add, 17, 7, 18, 0),
            li(LoopOp::Add, 18, 8, 19, 0),
            li(LoopOp::Add, 19, 9, 20, 0),
            li(LoopOp::Add, 20, 10, 21, 0),
            li(LoopOp::Add, 21, 11, 22, 0),
        ],
        &[lw(0, 0)],
        &[lw(0, 22)],
        &[],
    )
}

fn describe_body(
    out: &mut String,
    name: &str,
    mode: &str,
    ok: bool,
    body: &Body,
    arm_ok: bool,
    arm: &[u8],
    x64_ok: bool,
    x64: &[u8],
) {
    out.push_str(&format!("{name} [{mode}] ok={ok}"));
    if !ok {
        out.push('\n');
        return;
    }
    let desc = if body.descending { 1 } else { 0 };
    out.push_str(&format!(
        " ctr={} desc={desc} width={} tbl={} ld={} sv={} rl={} out={} ops={} mv={} arm_ok={arm_ok} arm_len={} x64_ok={x64_ok} x64_len={}\n  arm=",
        body.counter,
        body.width,
        body.tables.len(),
        body.loads.len(),
        body.saves.len(),
        body.reloads.len(),
        body.outputs.len(),
        body.ops.len(),
        body.moves.len(),
        arm.len(),
        x64.len()
    ));
    push_hex(out, arm);
    out.push_str("\n  x64=");
    push_hex(out, x64);
    out.push('\n');
}

fn run_case(out: &mut String, name: &str, t: &NumericTrace, arm_regs: i64, x64_regs: i64, spare_outputs: bool, try_words: bool) {
    let mut ba = Body::default();
    let pa = jit_plan::plan(t, arm_regs, &mut ba, false);
    let mut arm_bytes: ArenaVec<u8> = ArenaVec::new();
    let arm_ok = pa && jit_arm64::encode(&ba, &mut arm_bytes, false);

    let mut bx = Body::default();
    let px = jit_plan::plan(t, x64_regs, &mut bx, false);
    let mut x64_bytes: ArenaVec<u8> = ArenaVec::new();
    let x64_ok = px && jit_x64::encode(&bx, &mut x64_bytes, false);
    describe_body(out, name, "f64", pa && px, &ba, arm_ok, &arm_bytes[..], x64_ok, &x64_bytes[..]);

    if try_words {
        let mut bwa = Body::default();
        let mut inpa: InlineVec<WordInput, 128> = InlineVec::new();
        let pwa = jit_plan::word_plan(t, 12, &mut bwa, &mut inpa, false);
        let mut wa_bytes: ArenaVec<u8> = ArenaVec::new();
        let wa_ok = pwa && jit_arm64::encode(&bwa, &mut wa_bytes, true);

        let mut bwx = Body::default();
        let mut inpx: InlineVec<WordInput, 128> = InlineVec::new();
        let pwx = jit_plan::word_plan(t, 5, &mut bwx, &mut inpx, spare_outputs);
        let mut wx_bytes: ArenaVec<u8> = ArenaVec::new();
        let wx_ok = pwx && jit_x64::encode(&bwx, &mut wx_bytes, true);
        describe_body(out, name, "w64", pwa, &bwa, wa_ok, &wa_bytes[..], wx_ok, &wx_bytes[..]);
        if pwa {
            out.push_str(&format!("  word_inputs={} pwx={pwx} wx_out={}\n", inpa.len(), bwx.outputs.len()));
        }
    }
}

fn cmd_matrix() {
    let mut out = String::new();
    run_case(&mut out, "sum-cycle", &case_sum_cycle(), 21, 13, false, true);
    run_case(&mut out, "bitwise-all", &case_bitwise_all(), 21, 13, false, true);
    run_case(&mut out, "arith-all", &case_arith_all(), 21, 13, false, false);
    run_case(&mut out, "cmp-guards", &case_cmp_guards(), 21, 13, false, false);
    run_case(&mut out, "table-masked", &case_table_masked(), 21, 13, false, true);
    run_case(&mut out, "table-view-desc", &case_table_view_desc(), 21, 13, false, true);
    run_case(&mut out, "table-dup-dead", &case_table_dup_dead(), 21, 13, false, true);
    run_case(&mut out, "parallel-swap", &case_parallel_swap(), 21, 13, false, true);
    run_case(&mut out, "members-sep-false", &case_members_separate(), 21, 13, false, true);
    run_case(&mut out, "members-sep-true", &case_members_separate(), 21, 13, true, true);
    run_case(&mut out, "delayed-reload", &case_delayed_reload(), 6, 6, false, false);
    print!("{out}");
}

fn cmd_edges() {
    let f0 = jit_plan::fits_integer(0.0, 1);
    let fn0 = jit_plan::fits_integer(-0.0, 1);
    let ffrac = jit_plan::fits_integer(1.5, 10);
    let fhi = jit_plan::fits_integer(jit_plan::entry_bound as f64, jit_plan::entry_bound);
    let fov = jit_plan::fits_integer(jit_plan::entry_bound as f64 + 1.0, jit_plan::entry_bound);
    println!("fits p0={f0} n0={fn0} frac={ffrac} hi={fhi} ov={fov}");
    let te = NumericTrace::default();
    let mut be = Body::default();
    println!("empty_plan={}", jit_plan::plan(&te, 12, &mut be, false));
    let mut to = case_sum_cycle();
    to.output = 0;
    println!("output_set={}", jit_plan::plan(&to, 12, &mut be, false));
    println!(
        "bad_count={} {}",
        jit_plan::plan(&case_sum_cycle(), 0, &mut be, false),
        jit_plan::plan(&case_sum_cycle(), 22, &mut be, false)
    );
    let tw = make_trace(
        5,
        &[100000.0, 200000.0, 0.0],
        &[li(LoopOp::Add, 0, 1, 2, 0)],
        &[lw(0, 0)],
        &[lw(0, 2)],
        &[],
    );
    let mut w_in: InlineVec<WordInput, 128> = InlineVec::new();
    let w_ok = jit_plan::word_plan(&tw, 12, &mut be, &mut w_in, false);
    println!(
        "sum_feedback ok={w_ok} lim={}",
        if !w_in.is_empty() { w_in[0].limit } else { -1 }
    );
    println!("word_ranges_direct={}", jit_plan::word_ranges(&tw, &mut w_in));
}

fn run_live(name: &str, t: &NumericTrace, words: bool, table_vals: &[f64], limit: i64, save_slots: &[usize]) {
    let mut body = Body::default();
    let planned = if words {
        let mut inp: InlineVec<WordInput, 128> = InlineVec::new();
        jit_plan::word_plan(t, 12, &mut body, &mut inp, false)
    } else {
        jit_plan::plan(t, 21, &mut body, false)
    };
    let mut code: ArenaVec<u8> = ArenaVec::new();
    if !(planned && jit_arm64::encode(&body, &mut code, words)) {
        println!("{name} encode_failed");
        return;
    }
    let ps = bbp_host::bbp_rt::externs::bbp_jit_page_size().max(4096);
    let page = bbp_host::bbp_rt::externs::bbp_jit_publish(&code[0], code.len() as i64, ps);
    assert!(page != 0, "jit publish failed");
    let mut bank = vec![0.0f64; 512];
    for (i, &v) in t.regs[..].iter().enumerate() {
        bank[i] = v;
    }
    bank[272] = 1.0;
    bank[273] = -0.0;
    for tbl in &body.tables[..] {
        for (j, &v) in table_vals.iter().take(tbl.count as usize).enumerate() {
            bank[tbl.offset as usize + j] = v;
        }
    }
    let steps = jit::enter(page, &mut bank[0], limit);
    print!("{name} steps={steps}");
    for &s in save_slots {
        print!(" s{s}={}", bank[s].to_bits());
    }
    println!();
    bbp_host::bbp_rt::externs::bbp_jit_drop(page, ps);
}

fn cmd_jit_run() {
    #[cfg(not(target_os = "macos"))]
    {
        println!("skip non-macos");
        return;
    }
    #[cfg(target_os = "macos")]
    {
        run_live("sum-f64", &case_sum_cycle(), false, &[], 5000, &[128, 129]);
        run_live("sum-w64", &case_sum_cycle(), true, &[], 5000, &[128, 129]);
        let tbl = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];
        run_live("masked-f64", &case_table_masked(), false, &tbl, 100, &[128, 129]);
        run_live("masked-w64", &case_table_masked(), true, &tbl, 100, &[128, 129]);
    }
}

fn bench_once(cases: &[NumericTrace]) -> u64 {
    let mut acc = 0u64;
    for t in cases {
        let mut ba = Body::default();
        let mut arm: ArenaVec<u8> = ArenaVec::new();
        if jit_plan::plan(t, 21, &mut ba, false) && jit_arm64::encode(&ba, &mut arm, false) {
            acc = acc.wrapping_add(fnv_bytes(&arm[..]));
        }
        let mut bx = Body::default();
        let mut x64: ArenaVec<u8> = ArenaVec::new();
        if jit_plan::plan(t, 13, &mut bx, false) && jit_x64::encode(&bx, &mut x64, false) {
            acc = acc.wrapping_add(fnv_bytes(&x64[..]));
        }
    }
    acc
}

fn cmd_bench() {
    let cases = vec![
        case_sum_cycle(),
        case_bitwise_all(),
        case_arith_all(),
        case_cmp_guards(),
        case_table_masked(),
        case_table_view_desc(),
        case_table_dup_dead(),
        case_parallel_swap(),
        case_members_separate(),
    ];
    let _ = bench_once(&cases);
    let mut best = u128::MAX;
    let mut chk = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for _ in 0..200u64 {
            acc = acc.wrapping_add(bench_once(&cases));
        }
        let dt = t0.elapsed().as_nanos();
        chk = acc;
        best = best.min(dt);
    }
    println!("bench jit-plan-emit ms={:.3} checksum={chk}", best as f64 / 1_000_000.0);
}

fn main() {
    let mut arena = IsolateArena::new(64 * 1024 * 1024).expect("arena");
    arena.with(|| {
        let args: Vec<String> = std::env::args().collect();
        match args.get(1).map(|s| s.as_str()) {
            Some("matrix") => cmd_matrix(),
            Some("edges") => cmd_edges(),
            Some("jit-run") => cmd_jit_run(),
            Some("bench") => cmd_bench(),
            _ => {
                eprintln!("usage: blood_stage7f_oracle <matrix|edges|jit-run|bench>");
                std::process::exit(2);
            }
        }
    });
}
