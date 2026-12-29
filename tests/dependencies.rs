//! What applications get by depending on this crate.

use std::process::Command;

#[test]
fn owo_colors_is_not_a_dependency() {
    let output = Command::new(env!("CARGO"))
        .args([
            "tree",
            "--edges",
            "normal",
            "--all-features",
            "--prefix",
            "none",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = String::from_utf8(output.stdout).unwrap();
    // Guards against an empty or reformatted tree, which would pass silently.
    assert!(tree.contains("console v"), "{tree}");
    assert!(!tree.contains("owo-colors"), "{tree}");
}
