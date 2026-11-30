//! Files of one language with equal settings share one allocation of options, rule settings and
//! activation: the memory of a run must not grow by these per file.

use crate::queries::options;
use crate::rules::{active_rules, lint_settings};
use crate::{Database, File};
use core_config::{ConfigChain, EditorConfig};
use std::sync::Arc;

#[test]
fn equal_per_file_values_are_stored_once() {
    let mut db = Database::new(vec![Box::new(lang_json::provider())]);
    db.set_config(ConfigChain::parse(
        "lint:\n  rules:\n    no-duplicate-keys: warn\n",
    ));
    let file = |name: &str| {
        File::new(
            &db,
            name.into(),
            1,
            "{}".into(),
            false,
            EditorConfig::default(),
        )
    };
    let (a, b) = (file("a.json"), file("sub/b.json"));
    let (oa, ob) = (
        options(&db, a).as_ref().unwrap(),
        options(&db, b).as_ref().unwrap(),
    );
    assert!(Arc::ptr_eq(oa, ob), "options");
    let (sa, sb) = (
        lint_settings(&db, a).as_ref().unwrap(),
        lint_settings(&db, b).as_ref().unwrap(),
    );
    assert!(Arc::ptr_eq(sa, sb), "lint settings");
    let (ra, rb) = (active_rules(&db, a).unwrap(), active_rules(&db, b).unwrap());
    assert!(std::ptr::eq(ra, rb), "active rules");
    assert!(!ra.0.is_empty());
}
