//! Structural enforcement that `crates/bbp-rt`, `crates/bbp-tables`, and
//! `crates/bbp-vm` remain strictly `#![no_std]` with zero `alloc` and zero
//! ambient `malloc`.
//!
//! Runs on every `cargo test -p bbp-host` / `cargo test --workspace`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CORE_CRATES: [(&str, &[&str]); 3] = [
    ("bbp-rt", &[]),
    ("bbp-tables", &["bbp-rt"]),
    ("bbp-vm", &["bbp-rt", "bbp-tables"]),
];

fn workspace_root() -> PathBuf {
    // CARGO_MANIFEST_DIR = <repo>/crates/bbp-host
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crates/bbp-host must sit two levels below workspace root")
        .to_path_buf()
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Strip Rust line comments, nested block comments, string literals (normal,
/// byte, c, and raw), and char/byte literals while preserving newlines so line
/// numbers stay accurate in error diagnostics.
fn strip_comments_and_literals(src: &str) -> String {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n);
    let mut i = 0usize;

    while i < n {
        // Line comment: // ... \n
        if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            i += 2;
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Nested block comment: /* ... */
        if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            let mut depth = 1usize;
            while i < n && depth > 0 {
                if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if i + 1 < n && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    if bytes[i] == b'\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            out.push(' ');
            continue;
        }
        // Raw string literal: r#"..."#, br#"..."#, cr#"..."#
        let raw_prefix = if bytes[i] == b'r' {
            Some(i + 1)
        } else if i + 1 < n && (bytes[i] == b'b' || bytes[i] == b'c') && bytes[i + 1] == b'r' {
            Some(i + 2)
        } else {
            None
        };
        if let Some(after_r) = raw_prefix {
            let prev_is_ident = i > 0 && is_ident_continue(bytes[i - 1]);
            if !prev_is_ident {
                let mut j = after_r;
                while j < n && bytes[j] == b'#' {
                    j += 1;
                }
                if j < n && bytes[j] == b'"' {
                    let hashes = j - after_r;
                    i = j + 1;
                    out.push(' ');
                    while i < n {
                        if bytes[i] == b'\n' {
                            out.push('\n');
                            i += 1;
                        } else if bytes[i] == b'"'
                            && i + hashes < n
                            && bytes[i + 1..=i + hashes].iter().all(|&b| b == b'#')
                        {
                            i += 1 + hashes;
                            break;
                        } else {
                            i += 1;
                        }
                    }
                    continue;
                }
            }
        }
        // Normal / byte / c string literal
        if bytes[i] == b'"' {
            i += 1;
            out.push(' ');
            while i < n {
                if bytes[i] == b'\\' && i + 1 < n {
                    if bytes[i + 1] == b'\n' {
                        out.push('\n');
                    }
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    if bytes[i] == b'\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        // Char / byte literal (distinguish from lifetime `'a` or `'static`)
        if bytes[i] == b'\'' {
            let mut j = i + 1;
            if j < n && bytes[j] == b'\\' {
                j += 1;
                while j < n && bytes[j] != b'\'' && bytes[j] != b'\n' {
                    j += 1;
                }
                if j < n && bytes[j] == b'\'' {
                    i = j + 1;
                    out.push(' ');
                    continue;
                }
            } else if j + 1 < n && bytes[j] != b'\n' {
                // Single UTF-8 scalar followed by closing quote
                let ch_len = src[j..].chars().next().map_or(1, char::len_utf8);
                if j + ch_len < n && bytes[j + ch_len] == b'\'' {
                    i = j + ch_len + 1;
                    out.push(' ');
                    continue;
                }
            }
        }

        let ch = src[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[inline]
fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn contains_token_seq(haystack: &str, needle: &str) -> bool {
    let hb = haystack.as_bytes();
    let nb = needle.as_bytes();
    let start_ident = nb.first().copied().is_some_and(is_ident_continue);
    let end_ident = nb.last().copied().is_some_and(is_ident_continue);
    let mut offset = 0usize;
    while let Some(pos) = haystack[offset..].find(needle) {
        let abs = offset + pos;
        let left_ok = !start_ident || abs == 0 || !is_ident_continue(hb[abs - 1]);
        let right_idx = abs + nb.len();
        let right_ok = !end_ident || right_idx >= hb.len() || !is_ident_continue(hb[right_idx]);
        if left_ok && right_ok {
            return true;
        }
        offset = abs + 1;
    }
    false
}

#[test]
fn bbp_core_crates_declare_unconditional_no_std() {
    let root = workspace_root();
    for (crate_name, _) in CORE_CRATES {
        let lib_rs = root.join("crates").join(crate_name).join("src/lib.rs");
        let raw = fs::read_to_string(&lib_rs)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", lib_rs.display()));
        let stripped = strip_comments_and_literals(&raw);
        let has_no_std = stripped
            .lines()
            .map(str::trim)
            .any(|line| line == "#![no_std]");
        assert!(
            has_no_std,
            "{} must declare an unconditional `#![no_std]` crate attribute",
            lib_rs.display()
        );
    }
}

#[test]
fn bbp_core_crates_have_no_external_or_std_dependencies() {
    let root = workspace_root();
    for (crate_name, allowed_deps) in CORE_CRATES {
        let manifest = root.join("crates").join(crate_name).join("Cargo.toml");
        let raw = fs::read_to_string(&manifest)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", manifest.display()));
        let allowed: BTreeSet<&str> = allowed_deps.iter().copied().collect();

        let mut section = String::new();
        for (idx, line) in raw.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_owned();
                assert!(
                    !section.contains("dev-dependencies")
                        && !section.contains("build-dependencies"),
                    "{}:{}: unexpected section [{}] in no_std crate",
                    manifest.display(),
                    idx + 1,
                    section
                );
                continue;
            }
            let Some((key, _)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            if section == "dependencies" || section.ends_with(".dependencies") {
                assert!(
                    allowed.contains(key),
                    "{}:{}: forbidden dependency `{key}` in `#![no_std]` crate `{crate_name}` (allowed: {allowed:?})",
                    manifest.display(),
                    idx + 1
                );
            } else if section == "features" {
                assert!(
                    key != "std" && key != "alloc",
                    "{}:{}: forbidden feature `{key}` in `#![no_std]` crate `{crate_name}`",
                    manifest.display(),
                    idx + 1
                );
            }
        }
    }
}

#[test]
fn bbp_core_sources_forbid_std_alloc_and_malloc() {
    let root = workspace_root();
    let forbidden = [
        ("extern crate alloc", "heap allocator crate"),
        ("extern crate std", "Rust std crate"),
        ("std::", "Rust std path"),
        ("alloc::", "Rust alloc path"),
        ("global_allocator", "global allocator attribute"),
        ("fn malloc", "raw libc malloc"),
        ("fn calloc", "raw libc calloc"),
        ("fn realloc", "raw libc realloc"),
        ("fn free", "raw libc free"),
        ("__rust_alloc", "raw Rust allocator shim"),
        ("__rust_alloc_zeroed", "raw Rust allocator shim"),
        ("__rust_realloc", "raw Rust allocator shim"),
        ("__rust_dealloc", "raw Rust allocator shim"),
    ];

    let mut violations = Vec::new();
    for (crate_name, _) in CORE_CRATES {
        let src_dir = root.join("crates").join(crate_name).join("src");
        let mut files = Vec::new();
        collect_rs_files(&src_dir, &mut files);
        assert!(
            !files.is_empty(),
            "no .rs files found under {}",
            src_dir.display()
        );

        for file in files {
            let raw = fs::read_to_string(&file)
                .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
            let stripped = strip_comments_and_literals(&raw);
            for (line_idx, line) in stripped.lines().enumerate() {
                for &(pattern, reason) in &forbidden {
                    if contains_token_seq(line, pattern) {
                        violations.push(format!(
                            "{}:{}: forbidden `{pattern}` ({reason}) — use `bbp_rt::ArenaVec`/`InlineVec` instead",
                            file.display(),
                            line_idx + 1
                        ));
                    }
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Found `#![no_std]` / zero-`alloc` violations in BBP core crates:\n{}",
        violations.join("\n")
    );
}

struct TempCleanup(Vec<PathBuf>);
impl Drop for TempCleanup {
    fn drop(&mut self) {
        for p in &self.0 {
            let _ = fs::remove_file(p);
        }
    }
}

fn newest_rlib_in(dir: &Path, prefix: &str) -> Option<(std::time::SystemTime, PathBuf)> {
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with(prefix) && name.ends_with(".rlib") {
            let mtime = fs::metadata(&path)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            if best.as_ref().is_none_or(|(t, _)| mtime > *t) {
                best = Some((mtime, path));
            }
        }
    }
    best
}

/// Locate `libbbp_vm-*.rlib` and its dependency search directories across both
/// classic Cargo (`target/<profile>/deps/`) and Cargo 1.100+ per-package build
/// directories (`target/<profile>/build/<pkg>/<hash>/out/`).
fn locate_bbp_rlibs(exe: &Path) -> (PathBuf, Vec<PathBuf>) {
    let exe_dir = exe.parent().expect("test binary must have a parent dir");
    if let Some((_, rlib)) = newest_rlib_in(exe_dir, "libbbp_vm-") {
        return (rlib, vec![exe_dir.to_path_buf()]);
    }
    // Cargo 1.100+ places test binaries at `<profile>/build/bbp-host/<hash>/out/<exe>`.
    for ancestor in exe_dir.ancestors() {
        if ancestor.file_name().and_then(|n| n.to_str()) == Some("build") {
            let mut dep_dirs = Vec::new();
            let mut bbp_vm_rlib = None;
            for (pkg, prefix) in [
                ("bbp-vm", "libbbp_vm-"),
                ("bbp-tables", "libbbp_tables-"),
                ("bbp-rt", "libbbp_rt-"),
            ] {
                let mut pkg_best: Option<(std::time::SystemTime, PathBuf)> = None;
                if let Ok(hashes) = fs::read_dir(ancestor.join(pkg)) {
                    for h in hashes.flatten() {
                        let out = h.path().join("out");
                        if let Some(cand) = newest_rlib_in(&out, prefix) {
                            if pkg_best.as_ref().is_none_or(|(t, _)| cand.0 > *t) {
                                pkg_best = Some(cand);
                            }
                        }
                    }
                }
                if let Some((_, rlib)) = pkg_best {
                    if let Some(parent) = rlib.parent() {
                        dep_dirs.push(parent.to_path_buf());
                    }
                    if pkg == "bbp-vm" {
                        bbp_vm_rlib = Some(rlib);
                    }
                }
            }
            if let Some(rlib) = bbp_vm_rlib {
                return (rlib, dep_dirs);
            }
        }
    }
    panic!(
        "could not locate `libbbp_vm-*.rlib` near {}",
        exe_dir.display()
    );
}

/// Compiler-level proof: link `bbp_vm` (and transitively `bbp_tables` + `bbp_rt`)
/// into a `#![no_std]` staticlib with a custom `#[panic_handler]` and NO
/// `#[global_allocator]`.
///
/// - If anything in `bbp-{rt,tables,vm}` links `std`, rustc rejects this with
///   `E0152: found duplicate lang item 'panic_impl'`.
/// - If anything in `bbp-{rt,tables,vm}` links `alloc`, rustc rejects this with
///   `error: no global memory allocator found`.
#[test]
fn bbp_vm_links_as_no_std_staticlib_without_global_allocator() {
    let exe = std::env::current_exe().expect("current_exe");
    let (bbp_vm_rlib, dep_dirs) = locate_bbp_rlibs(&exe);

    let pid = std::process::id();
    let probe_rs = std::env::temp_dir().join(format!("bbp_no_std_probe_{pid}.rs"));
    let probe_ext = if cfg!(windows) { "lib" } else { "a" };
    let probe_out = std::env::temp_dir().join(format!("libbbp_no_std_probe_{pid}.{probe_ext}"));
    let _cleanup = TempCleanup(vec![probe_rs.clone(), probe_out.clone()]);

    fs::write(
        &probe_rs,
        concat!(
            "#![no_std]\n",
            "extern crate bbp_vm;\n",
            "#[panic_handler]\n",
            "fn panic(_: &core::panic::PanicInfo<'_>) -> ! { loop {} }\n",
            "#[unsafe(no_mangle)]\n",
            "pub extern \"C\" fn bbp_no_std_probe() -> u64 {\n",
            "    bbp_vm::value::js_null().word\n",
            "}\n",
        ),
    )
    .expect("write probe source");

    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let mut cmd = Command::new(&rustc);
    cmd.arg("--edition=2024")
        .arg("-C")
        .arg("panic=abort")
        .arg("--crate-type=staticlib")
        .arg(&probe_rs)
        .arg("--extern")
        .arg(format!("bbp_vm={}", bbp_vm_rlib.display()));
    for dir in &dep_dirs {
        cmd.arg("-L").arg(format!("dependency={}", dir.display()));
    }
    let output = cmd
        .arg("-o")
        .arg(&probe_out)
        .output()
        .unwrap_or_else(|e| panic!("failed to invoke {:?}: {e}", rustc));

    assert!(
        output.status.success(),
        "bbp-vm failed `#![no_std]` / zero-`alloc` staticlib link proof!\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
