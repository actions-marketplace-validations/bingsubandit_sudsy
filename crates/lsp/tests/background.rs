//! Background files (the project's files that are not open) keep facts, not parse trees.

use core_incremental::Database;
use lsp::workspace::Workspace;
use salsa::EventKind;
use std::sync::{Arc, Mutex};

#[test]
fn background_files_are_linted_without_memoizing_their_tree() {
    let t = tempfile::tempdir().unwrap();
    std::fs::write(t.path().join("sudsy.yaml"), "analysis: deep\n").unwrap();
    std::fs::write(t.path().join("b.json"), "{}\n").unwrap();
    let log = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = log.clone();
    let db = Database::with_event_hook(
        vec![Box::new(lang_json::provider())],
        Box::new(move |event| {
            if let EventKind::WillExecute { database_key } = event.kind {
                sink.lock().unwrap().push(format!("{database_key:?}"));
            }
        }),
    );
    let (mut workspace, error) = Workspace::with_database(t.path().to_path_buf(), db);
    assert_eq!(error, None);
    workspace.load_project();
    let ran = log.lock().unwrap().join(" ");
    assert!(
        ran.contains("lint("),
        "the background file is linted: {ran}"
    );
    assert!(!ran.contains("parse_memo("), "its tree is not kept: {ran}");
}
