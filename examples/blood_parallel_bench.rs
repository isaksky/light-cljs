use std::env;
use std::fs;
use std::thread;
use std::time::Instant;

use light_cljs::{CollectionKind, NodeKind, parse};

#[derive(Clone, Copy, Default, Debug)]
struct FileSummary {
    ok: bool,
    nodes: u64,
    roots: u64,
    defs: u64,
    symbols: u64,
    keywords: u64,
    requires: u64,
    checksum: u64,
}

fn is_def_head(text: &str) -> bool {
    matches!(
        text,
        "def"
            | "defn"
            | "defn-"
            | "defmacro"
            | "defonce"
            | "defprotocol"
            | "deftype"
            | "defrecord"
            | "defmulti"
    )
}

fn analyze_file(source: &str) -> FileSummary {
    match parse(source) {
        Err(err) => FileSummary {
            ok: false,
            checksum: (err.span.start as u64) ^ (err.span.end as u64).wrapping_mul(31),
            ..Default::default()
        },
        Ok(tree) => {
            let mut symbols = 0u64;
            let mut keywords = 0u64;
            let mut checksum = 0u64;
            for node in &tree.nodes {
                checksum = checksum
                    .wrapping_mul(31)
                    .wrapping_add((node.span.start as u64).wrapping_mul(7))
                    .wrapping_add(node.span.end as u64);
                match &node.kind {
                    NodeKind::Symbol => symbols += 1,
                    NodeKind::Keyword { .. } => keywords += 1,
                    _ => {}
                }
            }
            let mut defs = 0u64;
            let mut requires = 0u64;
            for &root in &tree.roots {
                if let NodeKind::Collection {
                    kind: CollectionKind::List,
                    children,
                } = &tree.nodes[root.0].kind
                {
                    if let Some(&head) = children.first() {
                        if matches!(tree.nodes[head.0].kind, NodeKind::Symbol) {
                            let htext = &source[tree.nodes[head.0].span.clone()];
                            if is_def_head(htext) {
                                defs += 1;
                            } else if htext == "ns" {
                                for &cid in &children[1..] {
                                    if let NodeKind::Collection {
                                        kind: CollectionKind::List,
                                        children: clause,
                                    } = &tree.nodes[cid.0].kind
                                    {
                                        if let Some(&k) = clause.first() {
                                            if matches!(tree.nodes[k.0].kind, NodeKind::Keyword { .. })
                                            {
                                                let ktext = &source[tree.nodes[k.0].span.clone()];
                                                if ktext == ":require"
                                                    || ktext == ":require-macros"
                                                {
                                                    requires += (clause.len() - 1) as u64;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            FileSummary {
                ok: true,
                nodes: tree.nodes.len() as u64,
                roots: tree.roots.len() as u64,
                defs,
                symbols,
                keywords,
                requires,
                checksum,
            }
        }
    }
}

fn run_parallel(sources: &[String], threads: usize, chunk_len: usize) -> FileSummary {
    let n = sources.len();
    let mut results = vec![FileSummary::default(); n];
    if threads <= 1 {
        for (slot, src) in results.iter_mut().zip(sources.iter()) {
            *slot = analyze_file(src);
        }
    } else {
        let chunk_slices: Vec<&mut [FileSummary]> = results.chunks_mut(chunk_len).collect();
        // Use a Mutex over indexed chunk slices to avoid any unsafe code
        let queue = std::sync::Mutex::new(
            chunk_slices
                .into_iter()
                .enumerate()
                .collect::<std::collections::VecDeque<_>>(),
        );
        thread::scope(|s| {
            for _ in 0..threads {
                let q = &queue;
                s.spawn(move || loop {
                    let item = q.lock().unwrap().pop_front();
                    let Some((ci, out_slice)) = item else { break };
                    let start = ci * chunk_len;
                    for (j, slot) in out_slice.iter_mut().enumerate() {
                        *slot = analyze_file(&sources[start + j]);
                    }
                });
            }
        });
    }
    let mut agg = FileSummary::default();
    let mut ok_count = 0u64;
    for r in &results {
        if r.ok {
            ok_count += 1;
        }
        agg.nodes += r.nodes;
        agg.roots += r.roots;
        agg.defs += r.defs;
        agg.symbols += r.symbols;
        agg.keywords += r.keywords;
        agg.requires += r.requires;
        agg.checksum = agg.checksum.wrapping_mul(31).wrapping_add(r.checksum);
    }
    agg.ok = ok_count == results.len() as u64;
    agg
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut threads = 1usize;
    let mut repeats = 10usize;
    let mut rounds = 7usize;
    let mut chunk_len = 16usize;
    let mut list_file = String::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--threads" => {
                threads = args[i + 1].parse().unwrap();
                i += 2;
            }
            "--repeats" => {
                repeats = args[i + 1].parse().unwrap();
                i += 2;
            }
            "--rounds" => {
                rounds = args[i + 1].parse().unwrap();
                i += 2;
            }
            "--chunk" => {
                chunk_len = args[i + 1].parse().unwrap();
                i += 2;
            }
            path => {
                list_file = path.to_string();
                i += 1;
            }
        }
    }
    let list_text = fs::read_to_string(&list_file).expect("read list file");
    let base_sources: Vec<String> = list_text
        .lines()
        .filter(|l| !l.is_empty())
        .map(|p| fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}")))
        .collect();
    let mut sources = Vec::with_capacity(base_sources.len() * repeats);
    for _ in 0..repeats {
        for s in &base_sources {
            sources.push(s.clone());
        }
    }
    let total_bytes: usize = sources.iter().map(|s| s.len()).sum();

    // Warmup
    let expected = run_parallel(&sources, threads, chunk_len);
    let mut times_ms = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t0 = Instant::now();
        let got = run_parallel(&sources, threads, chunk_len);
        let dt = t0.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(got.checksum, expected.checksum);
        assert_eq!(got.nodes, expected.nodes);
        times_ms.push(dt);
    }
    times_ms.sort_by(f64::total_cmp);
    let med_ms = times_ms[times_ms.len() / 2];
    let mb_s = (total_bytes as f64 / 1e6) / (med_ms / 1000.0);
    println!(
        "rust threads={} files={} bytes={} nodes={} defs={} syms={} kws={} reqs={} checksum={} median_ms={:.2} mb_s={:.1}",
        threads,
        sources.len(),
        total_bytes,
        expected.nodes,
        expected.defs,
        expected.symbols,
        expected.keywords,
        expected.requires,
        expected.checksum,
        med_ms,
        mb_s
    );
}
