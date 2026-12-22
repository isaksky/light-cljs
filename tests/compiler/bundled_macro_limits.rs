//! Compiler-owned bundled libraries stay subject to the expansion depth limit.
use crate::temp_dir::TempDir;
use light_cljs::{
    MacroHost,
    analyzer::AnalysisOptions,
    compiler::{EntryRecorders, analyze_namespace_entry_recorded},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn write(root: &Path, path: &str, source: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, source).unwrap();
}

#[test]
fn bundled_libraries_stay_subject_to_depth_limit() {
    let dir = TempDir::new("bundled-limits-depth");
    let root = dir.join("src");
    // app.main performs zero macro calls of its own, so a depth-limit failure
    // can only originate inside the bundled libraries it requires.
    write(
        &root,
        "app/main.cljs",
        "(ns app.main (:require [cljs.test]))\n1\n",
    );
    let roots = vec![PathBuf::from(&root)];
    let mut host = MacroHost::new();
    host.limits.expansion_depth = 1;
    let err = analyze_namespace_entry_recorded(
        "app.main",
        &roots,
        &mut host,
        AnalysisOptions::default(),
        &mut Vec::new(),
        EntryRecorders::default(),
    )
    .unwrap_err();
    let text = err.to_string();
    assert!(
        text.contains("depth"),
        "expected depth limit error, got: {text}"
    );
    assert!(
        text.contains("<first-party>/"),
        "expected depth failure inside bundled library, got: {text}"
    );
    assert!(
        !text.contains("app/main.cljs"),
        "depth failure should not be in user namespace: {text}"
    );
}
