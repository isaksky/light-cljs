//! Normalize source locations without changing backslashes elsewhere in test output.
use std::path::Path;

pub(super) fn relative(text: String, root: &Path) -> String {
    replace_root(&text, root, "SRC")
}

pub(super) fn replace_root(text: &str, root: &Path, label: &str) -> String {
    let canonical = light_cljs::canonical_path::canonicalize(root).unwrap();
    let mut out = replace_path(text, canonical.to_str().unwrap(), label);
    if canonical.as_os_str() != root.as_os_str() {
        out = replace_path(&out, root.to_str().unwrap(), label);
    }
    out
}

fn replace_path(text: &str, root: &str, label: &str) -> String {
    if !root.contains('\\') {
        return text.replace(root, label);
    }
    // pr-str escapes both the root and every separator in the relative path.
    let quoted = replace_windows_path(text, &root.replace('\\', "\\\\"), label, "\\\\");
    replace_windows_path(&quoted, root, label, "\\")
}

fn replace_windows_path(text: &str, root: &str, label: &str, separator: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(root) {
        out.push_str(before);
        out.push_str(label);
        rest = after;
        if after.starts_with(separator) {
            let end = after
                .find([':', ')', '"', '\n', ' '])
                .unwrap_or(after.len());
            out.push_str(&after[..end].replace(separator, "/"));
            rest = &after[end..];
        }
    }
    out.push_str(rest);
    out
}

#[test]
fn plain_and_quoted_locations_preserve_other_escapes() {
    assert_eq!(
        replace_path(
            r#"C:\src\a\b.cljs:1 "C:\\src\\x\\y.cljs:2" "\\n""#,
            r"C:\src",
            "SRC"
        ),
        r#"SRC/a/b.cljs:1 "SRC/x/y.cljs:2" "\\n""#
    );
}
