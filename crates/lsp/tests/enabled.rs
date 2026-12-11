//! A language the project turns off is not served by the editor server: no document is tracked.
//! (The default of a language is `Project::enablement`, tested in the `languages` crate; the test
//! run turns every language on.)

fn open(root: &std::path::Path, name: &str, text: &str) -> bool {
    let (mut workspace, _) = lsp::Workspace::new(root.to_path_buf(), languages::providers());
    workspace.open(root.join(name), 1, text.to_string())
}

#[test]
fn a_language_the_project_turns_off_is_not_opened() {
    let t = tempfile::tempdir().unwrap();
    assert!(open(t.path(), "a.json", "{}"));
    std::fs::write(t.path().join("sudsy.yaml"), "languages: { json: off }\n").unwrap();
    assert!(!open(t.path(), "a.json", "{}"), "turned off");
    assert!(
        open(t.path(), "a.php", "<?php\necho 1;\n"),
        "others stay on"
    );
}
