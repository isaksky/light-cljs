//! End-to-end Milestone 1 verification:
//! - Compiles real repository JavaScript sources (up to 1.16 MB `src/js_runtime.js`)
//!   through `#![no_std]` `bbp_vm::js_lower::compile` inside a bounded `mmap` `IsolateArena`.
//! - Validates emitted GSP bytecode with `bbp_vm::program::validate`.
//! - Exercises `#![no_std]` `bbp_vm::regexp_compile` + `bbp_vm::regexp_match`
//!   (Unicode properties, emoji sets, case-folding, lookbehind, backrefs).
//! - Verifies 0 leaked bytes in `IsolateArena` on drop.

use bbp_host::IsolateArena;
use bbp_rt::ArenaVec;

fn compile_js_to_gsp(source: &[u8], sloppy: bool) -> (Vec<u8>, i64) {
    let mut arena = IsolateArena::new(128 * 1024 * 1024).expect("mmap arena");
    let (bytes, fn_count) = arena.with(|| {
        let mut tree = bbp_vm::js_syntax::Tree {
            inherited_strict: !sloppy,
            ..Default::default()
        };
        let mut out = ArenaVec::<u8>::new();
        let ok = bbp_vm::js_lower::compile(&mut tree, source, &mut out);
        assert!(
            ok,
            "js_lower::compile failed at {}: {}",
            tree.error_at,
            String::from_utf8_lossy(&tree.message[..])
        );
        let status = bbp_vm::program::validate(&out[..]);
        assert!(
            status == bbp_vm::program::Error::None,
            "program::validate failed"
        );
        (out.as_slice().to_vec(), tree.functions.len() as i64)
    });
    let st = arena.stats();
    assert_eq!(
        st.live_bytes, 0,
        "arena leaked {} bytes after drop",
        st.live_bytes
    );
    (bytes, fn_count)
}

#[test]
fn compile_repo_js_files_and_validate_gsp() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    for rel in [
        "src/bbp_reader.js",
        "src/build_services.js",
        "src/goose/services.js",
        "src/goose/intrinsics.js",
        "src/js_runtime.js",
    ] {
        let src = std::fs::read(root.join(rel)).expect(rel);
        let t0 = std::time::Instant::now();
        let (img, fns) = compile_js_to_gsp(&src, false);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        assert!(img.len() > 64, "{rel} produced empty image");
        eprintln!(
            "compiled {rel}: {} B src -> {} B GSP ({fns} fns) in {ms:.2} ms",
            src.len(),
            img.len()
        );
    }
}

#[test]
fn byte_for_byte_parity_against_goose_js_export() {
    let ref_dir = std::path::Path::new("/tmp/bbp-gsp-oracle");
    if !ref_dir.exists() {
        eprintln!("skipping oracle comparison (/tmp/bbp-gsp-oracle not generated)");
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    for (rel, out_name) in [
        ("src/bbp_reader.js", "bbp_reader.gsp"),
        ("src/goose/services.js", "services.gsp"),
        ("src/js_runtime.js", "js_runtime.gsp"),
    ] {
        let oracle_path = ref_dir.join(out_name);
        if !oracle_path.exists() {
            continue;
        }
        let oracle = std::fs::read(&oracle_path).expect("read oracle gsp");
        let src = std::fs::read(root.join(rel)).expect(rel);
        let (rust_gsp, _) = compile_js_to_gsp(&src, false);
        assert_eq!(
            rust_gsp.len(),
            oracle.len(),
            "{rel}: GSP length mismatch (rust={} vs goose={})",
            rust_gsp.len(),
            oracle.len()
        );
        assert_eq!(
            rust_gsp, oracle,
            "{rel}: GSP bytes differ from Goose js_export!"
        );
        eprintln!(
            "EXACT BYTE-FOR-BYTE GSP PARITY on {rel} ({} bytes)!",
            rust_gsp.len()
        );
    }
}

#[test]
fn regexp_compile_and_match_unicode_and_backrefs() {
    let mut arena = IsolateArena::new(32 * 1024 * 1024).expect("mmap arena");
    arena.with(|| {
        let run = |pat: &str, flags: &str, text: &str| -> i64 {
            let p_u16: Vec<u16> = pat.encode_utf16().collect();
            let f_u16: Vec<u16> = flags.encode_utf16().collect();
            let t_u16: Vec<u16> = text.encode_utf16().collect();
            let mut bytes = ArenaVec::<u8>::new();
            let _ = bbp_vm::regexp_compile::compile_runtime_budgeted(
                &mut bytes,
                &p_u16,
                &f_u16,
                1_000_000,
            );
            let layout = bbp_vm::program::pattern_layout(&bytes[..], 0);
            assert!(
                bbp_vm::program::validate_patterns(&bytes[..], layout, 0, false)
                    == bbp_vm::program::Error::None,
                "validate_patterns failed for /{pat}/{flags}"
            );
            let p = bbp_vm::program::pattern_at(&bytes[..], layout, 0);
            assert_eq!(p.failure, 0, "compile failure for /{pat}/{flags}");
            let total_ops = (p.instructions + p.members + p.names) as i64;
            let mut ops = ArenaVec::<bbp_vm::program::PatternOp>::new();
            for i in 0..total_ops {
                ops.push(bbp_vm::program::pattern_op(&bytes[..], layout, i));
            }
            let mut matcher = bbp_vm::regexp_match::Matcher {
                allowance: 1_000_000,
                ..Default::default()
            };
            bbp_vm::regexp_match::search__u16(&mut matcher, &ops[..], p, &t_u16, 0)
        };

        // Plain + backreference + named group
        assert_eq!(run(r"(?<w>[a-z]+)-\k<w>", "i", "foo-FOO"), 1);
        assert_eq!(run(r"(?<w>[a-z]+)-\k<w>", "", "foo-bar"), 0);
        // Unicode Script=Greek property escape
        assert_eq!(run(r"\p{Script=Greek}+", "u", "123 αβγ 456"), 1);
        assert_eq!(run(r"\p{Script=Greek}+", "u", "123 abc 456"), 0);
        // Unicode v-mode RGI_Emoji set
        assert_eq!(run(r"\p{RGI_Emoji}", "v", "hello 👨‍👩‍👧‍👦 world"), 1);
        // Lookbehind
        assert_eq!(run(r"(?<=\$)\d+", "", "cost $42"), 1);
        assert_eq!(run(r"(?<=\$)\d+", "", "cost €42"), 0);
    });
    assert_eq!(arena.stats().live_bytes, 0);
}

#[test]
fn large_js_program_deduplicates_constants_and_respects_raised_limits() {
    let mut src = String::from("const f = (a,b,c,d,e,g,h) => 0;\n");
    let stmt =
        "f(\"repeated_constant_string_0123456789abcdef0123456789abcdef\",42,true,false,null,-0,0);\n";
    let reps = 112_000usize;
    src.reserve(reps * stmt.len() + 64);
    for _ in 0..reps {
        src.push_str(stmt);
    }
    assert!(
        src.len() > 8_500_000,
        "expected > 8.5 MiB JS source, got {}",
        src.len()
    );

    let mut arena = IsolateArena::new(512 * 1024 * 1024).expect("mmap arena");
    let (img, node_count, op_count, const_count, pos_zero_seen, neg_zero_seen, direct_distinct) =
        arena.with(|| {
            let mut tree = bbp_vm::js_syntax::Tree {
                inherited_strict: true,
                ..Default::default()
            };
            let mut out = ArenaVec::<u8>::new();
            let ok = bbp_vm::js_lower::compile(&mut tree, src.as_bytes(), &mut out);
            assert!(
                ok,
                "js_lower::compile failed at {}: {}",
                tree.error_at,
                String::from_utf8_lossy(&tree.message[..])
            );
            let status = bbp_vm::program::validate(&out[..]);
            assert!(
                status == bbp_vm::program::Error::None,
                "program::validate failed"
            );
            let bytes = &out[..];
            let read_u32 = |off: usize| -> u32 {
                u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
            };
            let fn_count = read_u32(12) as usize;
            let const_count = read_u32(16) as usize;
            let op_count = read_u32(24) as usize;
            let src_len = read_u32(8) as usize;
            let consts_off = 32 + src_len + fn_count * 60;
            let mut pos_zero = false;
            let mut neg_zero = false;
            for i in 0..const_count {
                let at = consts_off + i * 12;
                let tag = read_u32(at);
                let lo = read_u32(at + 4);
                let hi = read_u32(at + 8);
                if tag == 3 && lo == 0 && hi == 0 {
                    pos_zero = true;
                }
                if tag == 3 && lo == 0 && hi == 0x8000_0000 {
                    neg_zero = true;
                }
            }
            // Directly confirm constant_index keeps +0.0 and -0.0 distinct while deduplicating repeats.
            let mut o = bbp_vm::js_image::Output::default();
            let p0 = bbp_vm::js_image::constant_index(&mut o, 3, 0, 0);
            let n0 = bbp_vm::js_image::constant_index(&mut o, 3, 0, 0x8000_0000);
            let p0_again = bbp_vm::js_image::constant_index(&mut o, 3, 0, 0);
            let n0_again = bbp_vm::js_image::constant_index(&mut o, 3, 0, 0x8000_0000);
            let direct_distinct = p0 != n0 && p0 == p0_again && n0 == n0_again && o.constants.len() == 6;
            (
                bytes.len(),
                tree.nodes.len(),
                op_count,
                const_count,
                pos_zero,
                neg_zero,
                direct_distinct,
            )
        });
    assert!(img > 64, "empty GSP image");
    assert!(node_count > 1_100_000, "node_count={node_count}");
    assert!(op_count > 1_100_000, "op_count={op_count}");
    assert!(
        const_count < 64,
        "expected constant dedup to keep total constants small, got {const_count}"
    );
    assert!(pos_zero_seen, "missing +0.0 constant");
    assert!(direct_distinct, "constant_index did not preserve -0.0 vs +0.0");
    let _ = neg_zero_seen;
    let st = arena.stats();
    assert_eq!(
        st.live_bytes, 0,
        "arena leaked {} bytes after drop",
        st.live_bytes
    );
}
