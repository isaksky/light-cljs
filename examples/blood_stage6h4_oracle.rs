// Differential oracle for Stage 6H-4: arena & compile_trace.
// Zero edits to Rust src/ or crates/.
use light_cljs::arena::Arena;
use light_cljs::compile_trace::{
    Demander, Execution, NamespaceTrace, Read, RegistrationCounts, Stage, StageTotals, Trace,
    UnitTrace,
};
use std::time::{Duration, Instant};

fn cmd_arena() {
    let mut a = Arena::<u64>::new();
    for i in 0..200u64 {
        a.push(i * 3 + 1);
    }
    a.freeze();
    for i in 200..520u64 {
        a.push(i * 3 + 1);
    }
    let snap = a.clone();
    a[5] = 777;
    a[199] = 888;
    a[350] = 999;
    let ch = a.changed_entries(&snap, a.len());
    a.freeze();
    let ch_s: Vec<String> = ch.iter().map(|x| x.to_string()).collect();
    println!("len={} frozen={} changed={}", a.len(), a.frozen(), ch_s.join(","));
    println!("snap5={} a5={} a199={} a350={}", snap[5], a[5], a[199], a[350]);
    a.truncate(130);
    println!("trunc len={} last={} first={}", a.len(), a[129], a[0]);
    let v = a.to_vec();
    let sum: u64 = v.iter().sum();
    println!("vec len={} sum={sum}", v.len());
}

fn build_rich_trace() -> Trace {
    let mut stages = [StageTotals::default(); Stage::ALL.len()];
    for i in 0..Stage::ALL.len() {
        stages[i] = StageTotals {
            time: Duration::from_nanos(((i as u64) + 1) * 1_250_000),
            engine: Duration::from_nanos((i as u64) * 100_000),
            engine_calls: (i as u64) * 2,
        };
    }
    Trace {
        stages,
        engine_outer: Duration::from_nanos(3_400_000),
        engine_entries: 19,
        registrations: RegistrationCounts {
            registrations: 12,
            empty: 3,
            restarts: 1,
            full: 2,
            added: 6,
        },
        namespaces: vec![
            NamespaceTrace {
                name: "app.core\tmain".into(),
                bytes: 420,
                requires: vec!["app.util".into(), "clojure.string".into()],
                load: Duration::from_nanos(110_000),
                prepare_source: Duration::from_nanos(220_000),
                top_level: Duration::from_nanos(330_000),
                top_level_engine: Duration::from_nanos(44_000),
                top_level_wait: Duration::from_nanos(55_000),
                drain: Duration::from_nanos(66_000),
                drain_engine: Duration::from_nanos(7_000),
                warnings: Duration::from_nanos(8_000),
                top_level_expansions: 4,
                installed: false,
            },
            NamespaceTrace {
                name: "app.util\nhelper".into(),
                bytes: 180,
                requires: vec![],
                load: Duration::from_nanos(15_000),
                prepare_source: Duration::ZERO,
                top_level: Duration::ZERO,
                top_level_engine: Duration::ZERO,
                top_level_wait: Duration::ZERO,
                drain: Duration::ZERO,
                drain_engine: Duration::ZERO,
                warnings: Duration::ZERO,
                top_level_expansions: 0,
                installed: true,
            },
        ],
        units: vec![
            UnitTrace {
                id: 0,
                source: 0,
                name: "app.core/f\r1".into(),
                line: 10,
                column: 2,
                time: Duration::from_nanos(50_000),
                engine: Duration::from_nanos(10_000),
                engine_calls: 1,
                wait: Duration::from_nanos(20_000),
                expansions: 2,
                nodes: 14,
                host: true,
                demander: Demander::Drain(0),
                depth: 0,
                thread: 0,
            },
            UnitTrace {
                id: 1,
                source: 0,
                name: "app.core/g".into(),
                line: 20,
                column: 1,
                time: Duration::from_nanos(30_000),
                engine: Duration::ZERO,
                engine_calls: 0,
                wait: Duration::ZERO,
                expansions: 0,
                nodes: 0,
                host: false,
                demander: Demander::TopLevel(0),
                depth: 0,
                thread: 1,
            },
            UnitTrace {
                id: 2,
                source: 1,
                name: "app.util/h".into(),
                line: 5,
                column: 1,
                time: Duration::from_nanos(40_000),
                engine: Duration::ZERO,
                engine_calls: 0,
                wait: Duration::from_nanos(5_000),
                expansions: 1,
                nodes: 6,
                host: false,
                demander: Demander::Unit(0),
                depth: 1,
                thread: 2,
            },
        ],
        executions: vec![
            Execution { unit: 0, demander: Demander::Drain(0), prepared: false },
            Execution { unit: 2, demander: Demander::Other(Stage::Finish), prepared: true },
        ],
        reads: vec![
            Read { unit: 0, demander: Demander::TopLevel(0) },
            Read { unit: 2, demander: Demander::Unit(0) },
            Read { unit: 2, demander: Demander::Other(Stage::Wait) },
        ],
        wall: Duration::from_nanos(97_500_000),
    }
}

fn cmd_trace_tsv() {
    let t = build_rich_trace();
    print!("{}", t.tsv(&[("emit", Duration::from_nanos(2_500_000))]));
    let ws: Vec<String> = t.drain_widths().iter().map(|(f, h)| format!("{f}:{h}")).collect();
    println!(
        "summary excl={} cross={} widths={}",
        t.exclusive_total().as_nanos(),
        t.cross_namespace_reads(),
        ws.join(",")
    );
}

fn cmd_bench() {
    let run_arena = || -> u64 {
        let mut a = Arena::<u64>::new();
        for i in 0..2000u64 {
            a.push(i);
        }
        a.freeze();
        for i in 2000..4000u64 {
            a.push(i);
        }
        let mut s = 0u64;
        for i in 0..4000u64 {
            s = s.wrapping_add(*a.get(i as usize).unwrap_or(&0));
        }
        a[100] = s;
        a[100]
    };
    let _ = run_arena();
    let mut best_a = u128::MAX;
    let mut chk_a = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for _ in 0..20u64 {
            acc = acc.wrapping_add(run_arena());
        }
        let dt = t0.elapsed().as_nanos();
        chk_a = acc;
        best_a = best_a.min(dt);
    }

    let t = build_rich_trace();
    let extra = [("emit", Duration::from_nanos(2_500_000))];
    let _ = t.tsv(&extra);
    let mut best_t = u128::MAX;
    let mut chk_t = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for _ in 0..200u64 {
            let s = t.tsv(&extra);
            acc = acc.wrapping_add(s.len() as u64);
        }
        let dt = t0.elapsed().as_nanos();
        chk_t = acc;
        best_t = best_t.min(dt);
    }
    println!("bench arena-ops ms={:.3} checksum={chk_a}", best_a as f64 / 1_000_000.0);
    println!("bench trace-tsv ms={:.3} checksum={chk_t}", best_t as f64 / 1_000_000.0);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("arena") => cmd_arena(),
        Some("trace-tsv") => cmd_trace_tsv(),
        Some("bench") => cmd_bench(),
        _ => {
            eprintln!("usage: blood_stage6h4_oracle <arena|trace-tsv|bench>");
            std::process::exit(2);
        }
    }
}
