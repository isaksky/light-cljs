//! End-to-end tests for `examples/portable`: two-file namespace (`app.format`),
//! `:lcljs` reader-conditional branches, and `.lcljs` override in a second
//! source root (`overrides/vendor/clock.lcljs` beating `vendor/vendor/clock.cljs`).

use crate::chunked_execution::{run_directory, run_modules};
use crate::optimization::execute;
use crate::temp_dir::TempDir;
use light_cljs::OptimizationLevel;
use std::fs;
use std::path::Path;
use std::process::Command;

const PORTABLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/portable");
const EXPECTED_LINE: &str = "[light-cljs] meeting: 09:05";
const EXPECTED_RECORD: &str = r#"{"id":"app.main.js","outcome":{"status":"returned","value":"[light-cljs] meeting: 09:05"},"trace":[],"stdout":"[light-cljs] meeting: 09:05\n"}"#;

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let src = entry.path();
        let dst = to.join(entry.file_name());
        if src.is_dir() {
            copy_dir(&src, &dst);
        } else {
            fs::copy(&src, &dst).unwrap();
        }
    }
}

#[test]
fn portable_example_builds_with_config_compile_and_release() {
    let dir = TempDir::new("portable-example");
    let project = dir.join("portable");
    copy_dir(Path::new(PORTABLE), &project);

    let dev = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(&project)
        .args(["compile", "portable"])
        .output()
        .unwrap();
    assert!(
        dev.status.success(),
        "compile portable failed: {}",
        String::from_utf8_lossy(&dev.stderr)
    );
    let dev_index = project.join("out/dev/index.js");
    let dev_run = Command::new("node").arg(&dev_index).output().unwrap();
    assert!(
        dev_run.status.success(),
        "node out/dev/index.js failed: {}",
        String::from_utf8_lossy(&dev_run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&dev_run.stdout).trim(),
        EXPECTED_LINE
    );

    let release = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(&project)
        .args(["release", "portable"])
        .output()
        .unwrap();
    assert!(
        release.status.success(),
        "release portable failed: {}",
        String::from_utf8_lossy(&release.stderr)
    );
    assert_eq!(
        run_directory(&project.join("out/release"), "app.main.js").unwrap(),
        EXPECTED_RECORD
    );

    // Also run the exact `node -e` command documented in `docs/porting.md`.
    let release_node = Command::new("node")
        .current_dir(&project)
        .args([
            "-e",
            "import(\"./out/release/app.main.js\").then(m => console.log(\"default:\", m.default))",
        ])
        .output()
        .unwrap();
    assert!(
        release_node.status.success(),
        "node release import failed: {}",
        String::from_utf8_lossy(&release_node.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&release_node.stdout),
        format!("{EXPECTED_LINE}\ndefault: {EXPECTED_LINE}\n")
    );
}

#[test]
fn portable_example_compiles_at_every_level_with_no_warnings_and_accurate_source_map() {
    let src = Path::new(PORTABLE).join("src");
    let overrides = Path::new(PORTABLE).join("overrides");
    let vendor = Path::new(PORTABLE).join("vendor");

    for level in OptimizationLevel::ALL {
        let script = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args([
                "compile",
                "--no-cache",
                "--warnings",
                "--optimize",
                level.name(),
            ])
            .args(["--entry", "app.main"])
            .arg("--source-paths")
            .arg(&src)
            .arg("--source-paths")
            .arg(&overrides)
            .arg("--source-paths")
            .arg(&vendor)
            .output()
            .unwrap();
        assert!(
            script.status.success() && script.stderr.is_empty(),
            "{level}: {}",
            String::from_utf8_lossy(&script.stderr)
        );
        let js = String::from_utf8(script.stdout).unwrap();
        assert_eq!(execute(&js).trim(), EXPECTED_LINE, "{level}");

        let esm = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args([
                "compile",
                "--no-cache",
                "--warnings",
                "--esm",
                "--optimize",
                level.name(),
            ])
            .args(["--entry", "app.main"])
            .arg("--source-paths")
            .arg(&src)
            .arg("--source-paths")
            .arg(&overrides)
            .arg("--source-paths")
            .arg(&vendor)
            .output()
            .unwrap();
        assert!(
            esm.status.success() && esm.stderr.is_empty(),
            "{level} esm: {}",
            String::from_utf8_lossy(&esm.stderr)
        );
        let module = String::from_utf8(esm.stdout).unwrap();
        assert_eq!(
            run_modules(&[("app.main.js", &module)], "app.main.js").unwrap(),
            EXPECTED_RECORD,
            "{level}"
        );
    }

    // Source map at `--optimize none` names both halves of `app.format` and the
    // `.lcljs` override of `vendor.clock`, never `vendor/vendor/clock.cljs`.
    let map_dir = TempDir::new("portable-example-map");
    let map_path = map_dir.join("out.js.map");
    let mapped = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["compile", "--no-cache", "--optimize", "none"])
        .args(["--entry", "app.main"])
        .arg("--source-paths")
        .arg(&src)
        .arg("--source-paths")
        .arg(&overrides)
        .arg("--source-paths")
        .arg(&vendor)
        .arg("--source-map")
        .arg(&map_path)
        .output()
        .unwrap();
    assert!(
        mapped.status.success(),
        "source-map compile failed: {}",
        String::from_utf8_lossy(&mapped.stderr)
    );
    let map_text = fs::read_to_string(&map_path).unwrap();
    assert!(map_text.contains("src/app/format.cljc"), "{map_text}");
    assert!(map_text.contains("src/app/format.cljs"), "{map_text}");
    assert!(
        map_text.contains("overrides/vendor/clock.lcljs"),
        "{map_text}"
    );
    assert!(!map_text.contains("vendor/clock.cljs"), "{map_text}");
}
