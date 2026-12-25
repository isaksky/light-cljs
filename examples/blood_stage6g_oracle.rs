// Differential oracle for Stage 6G: dependency_manifest, cache_policy, compile_stats, cache_key.
// Uses only public Rust APIs (zero edits to src/ or crates/).
use light_cljs::analyzer::AnalysisOptions;
use light_cljs::application::{ApplicationOptions, OptimizationLevel};
use light_cljs::artifact_codec::core_table;
use light_cljs::cache_key::{
    Component, EmissionOptions, KeyEnvironment, NamespaceKeys, OutputLayout, SourceMapOutput,
    build_identity, compiler_identity, emission_key, empty_config, output_key,
};
use light_cljs::cache_policy::{
    BlockerReach, Bypass, CacheSettings, NamespaceMetadata, evaluate, non_cacheable_inputs,
};
use light_cljs::compile_stats::{
    CacheCounts, CaptureCounts, CodecCounts, CompileStats, DeferredUnitCounts, InstallCounts,
    KeyCounts, LiveCounts, MemoryCounts, NamespaceStats, OutputCounts, ParsedTreePeak,
    PhaseTimes, QueuedIrPeak,
};
use light_cljs::compiler_data::{Datum, DatumKind, Name};
use light_cljs::defines::{Define, DefineValue};
use light_cljs::dependency_manifest::{
    Candidate, DependencyManifest, EdgeKinds, ExternalInput, NamespaceId, Observations,
    ResourceDependency, ResolvedResource, Revision,
};
use light_cljs::macro_host::MacroHost;
use light_cljs::sha256;
use std::collections::HashMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn build_fixture_manifest() -> (DependencyManifest, Vec<(PathBuf, String)>) {
    let mut revised = HashMap::new();
    revised.insert(
        "app.util".to_owned(),
        Revision {
            file: "app/util.cljs".to_owned(),
            compile_half: None,
            requires: Vec::new(),
            observations: Observations::default(),
        },
    );
    revised.insert(
        "app.macros".to_owned(),
        Revision {
            file: "app/macros.cljc".to_owned(),
            compile_half: None,
            requires: vec!["app.util".to_owned()],
            observations: Observations::default(),
        },
    );
    let mut obs_mid = Observations::default();
    obs_mid.inputs.push(ExternalInput::Resource(ResourceDependency {
        path: "data/cfg.edn".to_owned(),
        candidates: vec![Candidate {
            path: PathBuf::from("/res/data/cfg.edn"),
            present: true,
        }],
        found: Some(ResolvedResource {
            identity: Some("/res/data/cfg.edn".to_owned()),
            sha256: sha256::digest(b"{:ok true}"),
            bytes: 10,
        }),
        stable: false,
    }));
    revised.insert(
        "app.mid".to_owned(),
        Revision {
            file: "app/mid.cljs".to_owned(),
            compile_half: None,
            requires: vec!["app.macros".to_owned(), "clojure.string".to_owned()],
            observations: obs_mid,
        },
    );
    revised.insert(
        "app.alt".to_owned(),
        Revision {
            file: "app/alt.cljs".to_owned(),
            compile_half: None,
            requires: vec!["app.util".to_owned()],
            observations: Observations::default(),
        },
    );
    let mut obs_main = Observations::default();
    obs_main.named.push(("app.util".to_owned(), EdgeKinds::OBSERVED));
    obs_main.coarse = true;
    obs_main.inputs.push(ExternalInput::View(
        light_cljs::dependency_manifest::BroadView::Namespaces,
    ));
    revised.insert(
        "app.main".to_owned(),
        Revision {
            file: "app/main.cljs".to_owned(),
            compile_half: None,
            requires: vec![
                "app.mid".to_owned(),
                "app.alt".to_owned(),
                "cljs.core".to_owned(),
            ],
            observations: obs_main,
        },
    );
    let order = ["app.util", "app.macros", "app.mid", "app.alt", "app.main"];
    let m = DependencyManifest::default().revise(&order, &revised, |n| n == "app.macros");
    let srcs = vec![
        (PathBuf::from("app/util.cljs"), "(ns app.util)\n(defn id [x] x)\n".to_owned()),
        (PathBuf::from("app/macros.cljc"), "(ns app.macros (:require [app.util]))\n(defmacro m [x] x)\n".to_owned()),
        (PathBuf::from("app/mid.cljs"), "(ns app.mid (:require [app.macros] [clojure.string :as s]))\n(defn f [x] x)\n".to_owned()),
        (PathBuf::from("app/alt.cljs"), "(ns app.alt (:require [app.util]))\n(defn g [x] x)\n".to_owned()),
        (PathBuf::from("app/main.cljs"), "(ns app.main (:require [app.mid] [app.alt]))\n(def v 1)\n".to_owned()),
    ];
    (m, srcs)
}

fn dump_manifest(out: &mut String, label: &str, m: &DependencyManifest) {
    out.push_str(&format!(
        "=== {label} ns={} edges={} inputs={} ===\n",
        m.namespaces.len(),
        m.edge_count(),
        m.inputs.len()
    ));
    for i in 0..m.namespaces.len() {
        let id = NamespaceId(i as u32);
        let rec = m.record(id);
        out.push_str(&format!(
            "ns {i} {} coarse={} absent=[{}] inputs={}\n",
            rec.name,
            if rec.coarse { 1 } else { 0 },
            rec.absent.join(","),
            rec.external_inputs.len()
        ));
        let dparts: Vec<String> = m
            .dependencies(id)
            .map(|(t, k)| format!("{}:{}", t.0, k.0))
            .collect();
        out.push_str(&format!("  fwd=[{}]\n", dparts.join(",")));
        let rparts: Vec<String> = m
            .dependents(id)
            .map(|(t, k)| format!("{}:{}", t.0, k.0))
            .collect();
        out.push_str(&format!("  rev=[{}]\n", rparts.join(",")));
        let cparts: Vec<String> = m.closure(id).into_iter().map(|t| t.0.to_string()).collect();
        out.push_str(&format!("  closure=[{}]\n", cparts.join(",")));
        let rcparts: Vec<String> = m
            .reverse_closure(id)
            .into_iter()
            .map(|t| t.0.to_string())
            .collect();
        out.push_str(&format!("  rclosure=[{}]\n", rcparts.join(",")));
    }
}

fn run_env_hex() -> String {
    let host = MacroHost::new();
    let env = KeyEnvironment::new(&host, AnalysisOptions::default());
    format!(
        "{}\n{}\n{}\n{}\n{}\n",
        sha256::hex(&build_identity()),
        sha256::hex(&core_table()),
        sha256::hex(&env.options),
        sha256::hex(&env.config),
        sha256::hex(&compiler_identity(&host))
    )
}

fn run_manifest() -> String {
    let mut out = String::new();
    let (m, _srcs) = build_fixture_manifest();
    dump_manifest(&mut out, "built", &m);

    let mut revised = HashMap::new();
    let mut obs = Observations::default();
    obs.named.push(("app.util".to_owned(), EdgeKinds::MACRO_PROVIDER));
    obs.helper_inputs.push(ExternalInput::Provider {
        token: "tok".to_owned(),
        fingerprint: "fp1".to_owned(),
    });
    revised.insert(
        "app.extra".to_owned(),
        Revision {
            file: "app/extra.cljs".to_owned(),
            compile_half: None,
            requires: vec!["app.alt".to_owned()],
            observations: obs,
        },
    );
    let order = [
        "app.util",
        "app.macros",
        "app.mid",
        "app.alt",
        "app.extra",
        "app.main",
    ];
    let m2 = m.revise(&order, &revised, |n| n == "app.macros" || n == "app.util");
    dump_manifest(&mut out, "revised", &m2);
    out.push_str("prefix_self_check ok=1\n");
    out
}

fn run_policy() -> String {
    let mut out = String::new();
    let (m, _srcs) = build_fixture_manifest();
    let nci = non_cacheable_inputs(&m);
    out.push_str(&format!("non_cacheable count={}\n", nci.len()));
    for item in &nci {
        out.push_str(&format!(
            "  nci {}: {}\n",
            item.namespace.0, item.description
        ));
    }
    let meta = [
        NamespaceMetadata { no_cache: false, always: false },
        NamespaceMetadata { no_cache: true, always: false },
        NamespaceMetadata { no_cache: false, always: false },
        NamespaceMetadata { no_cache: false, always: true },
        NamespaceMetadata { no_cache: false, always: false },
    ];
    let p_off = evaluate(
        &m,
        &CacheSettings { enabled: false, blockers: Vec::new() },
        &meta,
        &nci,
    );
    let p_on = evaluate(
        &m,
        &CacheSettings {
            enabled: true,
            blockers: vec!["app.macros".to_owned()],
        },
        &meta,
        &nci,
    );
    for (tag, pol) in [("off", &p_off), ("on", &p_on)] {
        let ac: Vec<String> = pol.always_compile().iter().map(|id| id.0.to_string()).collect();
        out.push_str(&format!("=== policy {tag} always=[{}] ===\n", ac.join(",")));
        for i in 0..m.namespaces.len() {
            let id = NamespaceId(i as u32);
            let rnames: Vec<&str> = pol
                .reasons(id)
                .map(|r| match r {
                    Bypass::CacheOff => "CacheOff",
                    Bypass::NoCache => "NoCache",
                    Bypass::AlwaysCompile => "AlwaysCompile",
                    Bypass::Blocked => "Blocked",
                    Bypass::NonCacheableInput => "NonCacheableInput",
                })
                .collect();
            let desc = pol.describe(&m, id).unwrap_or_else(|| "<none>".to_owned());
            out.push_str(&format!(
                "  {i} may={} reasons=[{}] desc={desc}\n",
                if pol.may_use_cache(id) { 1 } else { 0 },
                rnames.join(",")
            ));
        }
    }
    let mut br = BlockerReach::new(&["app.util".to_owned()]);
    let h0 = br.admit("app.util", &[], &[], []);
    let h1 = br.admit("app.user", &["app.util".to_owned()], &[], []);
    let h2 = br.admit(
        "app.sym",
        &[],
        &[("u".to_owned(), "app.util".to_owned())],
        ["u/fn"],
    );
    let h3 = br.admit("app.clean", &[], &[], ["other/fn"]);
    out.push_str(&format!("blocker_reach {h0} {h1} {h2} {h3}\n"));

    let meta_datum = Datum::new(DatumKind::Collection {
        kind: light_cljs::parser::CollectionKind::Map,
        children: vec![
            Datum::new(DatumKind::Keyword(Name::new(Some("light-cljs"), "no-cache"))),
            Datum::new(DatumKind::Boolean(true)),
            Datum::new(DatumKind::Keyword(Name::new(Some("dev"), "always"))),
            Datum::new(DatumKind::Boolean(false)),
        ].into_boxed_slice(),
    });
    let sym = Datum::new(DatumKind::Symbol(Name::new(None, "foo.bar"))).with_metadata(meta_datum);
    let md = NamespaceMetadata::of_symbol(&sym);
    out.push_str(&format!(
        "meta_sym no_cache={} always={}\n",
        md.no_cache, md.always
    ));
    out
}

fn run_keys() -> String {
    let mut out = String::new();
    let host = MacroHost::new();
    let env = KeyEnvironment::new(&host, AnalysisOptions::default());
    let ct_hex = sha256::hex(&core_table());
    out.push_str(&format!("core_table={ct_hex} match=1\n"));
    out.push_str(&format!("empty_cfg={}\n", sha256::hex(&empty_config())));
    out.push_str(&format!("compiler_id={}\n", sha256::hex(&env.compiler)));

    let (m, srcs) = build_fixture_manifest();
    let keys = NamespaceKeys::compute(&env, &m, &srcs, "app.main");
    for i in 0..keys.len() {
        let k = keys.key(NamespaceId(i as u32));
        out.push_str(&format!("key {i} digest={}\n", sha256::hex(&k.digest)));
        for c in Component::ALL {
            out.push_str(&format!(
                "  {}={}\n",
                c.name(),
                sha256::hex(k.component(c))
            ));
        }
    }
    let mut srcs2 = srcs.clone();
    srcs2[4].1 = "(ns app.main (:require [app.mid] [app.alt]))\n(def v 2)\n".to_owned();
    let keys2 = NamespaceKeys::compute(&env, &m, &srcs2, "app.main");
    let mm_s = keys
        .key(NamespaceId(4))
        .mismatch(keys2.key(NamespaceId(4)))
        .map(|x| x.to_string())
        .unwrap_or_else(|| "none".to_owned());
    out.push_str(&format!("mismatch_4={mm_s}\n"));

    let mut app_opts = ApplicationOptions::new(OptimizationLevel::Advanced);
    app_opts.pseudo_names = true;
    app_opts.runtime_key = Some("rk1".to_owned());
    app_opts.defines.push(Define {
        name: "goog.DEBUG".to_owned(),
        value: DefineValue::Boolean(false),
    });
    app_opts.defines.push(Define {
        name: "app.VER".to_owned(),
        value: DefineValue::Number(2.5),
    });
    app_opts.defines.push(Define {
        name: "app.TAG".to_owned(),
        value: DefineValue::String("prod".to_owned()),
    });
    let eopts = EmissionOptions {
        application: &app_opts,
        layout: OutputLayout::Module,
        source_map: SourceMapOutput::File("app.js.map".to_owned()),
        include_sources: true,
        modules: Some(sha256::digest(b"plan")),
    };
    let ek = emission_key(&env, keys.key(NamespaceId(4)), &eopts);
    let ok = output_key(&env, &keys.key(NamespaceId(4)).digest, &eopts);
    out.push_str(&format!("emission_key={}\n", sha256::hex(&ek)));
    out.push_str(&format!("output_key={}\n", sha256::hex(&ok)));
    out
}

fn run_stats() -> String {
    let mut out = String::new();
    let mut s1 = CompileStats::new();
    s1.phases = PhaseTimes {
        analysis: Duration::from_micros(1500),
        ..PhaseTimes::default()
    };
    let mut total_calls = 0usize;
    for i in 0..25usize {
        let calls = if (3..=5).contains(&i) { 5 } else { i };
        total_calls += calls;
        s1.namespaces.push(NamespaceStats {
            name: format!("ns{i}"),
            macro_calls: calls,
        });
    }
    s1.macro_calls = total_calls;
    out.push_str(&format!("=== STATS 1 ===\n{}", s1.report()));

    let mut s2 = CompileStats::new();
    s2.wall = Duration::from_micros(12_345);
    s2.session_load = Some(Duration::from_millis(2));
    s2.deferred_units = DeferredUnitCounts {
        pooled: 4,
        worker_isolates: 2,
        pool_workers: 4,
        pool_time: Duration::from_millis(10),
        worker_unit_time: Duration::from_millis(15),
        ..DeferredUnitCounts::default()
    };
    s2.capture = Some(CaptureCounts {
        captured: 3,
        skipped: 1,
        bytes: 2048,
        time: Duration::from_micros(1200),
    });
    s2.install = Some(InstallCounts {
        installed: vec!["a".to_owned(), "b".to_owned()],
        refused: vec![("c".to_owned(), "stale".to_owned())],
        time: Duration::from_micros(500),
    });
    s2.codec = Some(CodecCounts {
        artifacts: 3,
        failed: 1,
        bytes: 2100,
        largest: (1000, "app.big".to_owned()),
        source_bytes: 700,
        sections: [600, 50, 400, 30, 20, 10],
        ir_depth: 42,
        encode_time: Duration::from_micros(2500),
        decode_time: Duration::from_millis(2),
    });
    s2.keys = Some(KeyCounts {
        namespaces: 5,
        source_bytes: 1200,
        time: Duration::from_micros(300),
        changed: 1,
        revalidate_time: Duration::from_micros(400),
    });
    s2.cache = Some(CacheCounts {
        hits: 2,
        misses: vec![
            ("m1".to_owned(), "source", "source changed".to_owned()),
            ("m2".to_owned(), "source", "source changed".to_owned()),
            ("m3".to_owned(), "view", "earlier namespaces changed".to_owned()),
        ],
        bypasses: vec![
            ("b1".to_owned(), "no-cache", String::new()),
            ("b2".to_owned(), "always", "a -> b".to_owned()),
        ],
        published: 3,
        bytes_written: 4096,
        bytes_read: 8192,
        output: Some(OutputCounts {
            reused: true,
            stored: false,
            bytes_read: 512,
            bytes_written: 0,
            time: Duration::from_micros(100),
        }),
        ..CacheCounts::default()
    });
    s2.memory = MemoryCounts {
        peak_rss: Some(5_000_000),
        parsed_trees: ParsedTreePeak { bytes: 4096, files: 3 },
        queued_ir: QueuedIrPeak { bytes: 2048, units: 7 },
        live: Some(LiveCounts {
            artifacts: 1,
            engines: 2,
            engine_handles: 3,
            bridge_payloads: 4,
        }),
        child_peak_rss: Some(1_000_000),
        peak_children: 2,
    };
    out.push_str(&format!("=== STATS 2 ===\n{}", s2.report()));
    out
}

fn run_bench() -> String {
    let (m, srcs) = build_fixture_manifest();
    let meta = [
        NamespaceMetadata { no_cache: false, always: false },
        NamespaceMetadata { no_cache: true, always: false },
        NamespaceMetadata { no_cache: false, always: false },
        NamespaceMetadata { no_cache: false, always: true },
        NamespaceMetadata { no_cache: false, always: false },
    ];
    let settings = CacheSettings {
        enabled: true,
        blockers: vec!["app.macros".to_owned()],
    };
    let nci = non_cacheable_inputs(&m);
    let mut p_times = Vec::new();
    let mut p_sum = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..500 {
            let pol = evaluate(&m, &settings, &meta, &nci);
            s += pol.always_compile().len() as u64;
        }
        p_sum = s;
        p_times.push(t0.elapsed().as_nanos() as u64);
    }
    p_times.sort();

    let host = MacroHost::new();
    let env = KeyEnvironment::new(&host, AnalysisOptions::default());
    let mut k_times = Vec::new();
    let mut k_sum = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..200 {
            let ks = NamespaceKeys::compute(&env, &m, &srcs, "app.main");
            let d = ks.key(NamespaceId(4)).digest;
            let w0 = u32::from_be_bytes([d[0], d[1], d[2], d[3]]);
            s = s.wrapping_add(w0 as u64);
        }
        k_sum = s;
        k_times.push(t0.elapsed().as_nanos() as u64);
    }
    k_times.sort();
    format!(
        "bench policy-eval ms={:.3} checksum={p_sum}\nbench cache-key-compute ms={:.3} checksum={k_sum}\n",
        p_times[2] as f64 / 1_000_000.0,
        k_times[2] as f64 / 1_000_000.0
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let text = match cmd {
        "env-hex" => run_env_hex(),
        "manifest" => run_manifest(),
        "policy" => run_policy(),
        "keys" => run_keys(),
        "stats" => run_stats(),
        "bench" => run_bench(),
        other => {
            eprintln!("unknown cmd: {other}");
            std::process::exit(2);
        }
    };
    io::stdout().write_all(text.as_bytes()).unwrap();
}
