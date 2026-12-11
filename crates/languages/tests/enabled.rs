//! `Project::enablement`: `languages:` over each language's `enabled_by_default`; a dialect
//! follows its base unless the project names it.

use core_config::Enablement::{OffByDefault, OffByProject, On};

fn of(config: &str, language: &str) -> core_config::Enablement {
    let t = tempfile::tempdir().unwrap();
    std::fs::write(t.path().join("sudsy.yaml"), config).unwrap();
    let providers = languages::providers();
    let mut project = languages::Project::load(t.path(), &providers).unwrap();
    project.enable_all = false; // the test run sets SUDSY_ENABLE_ALL_LANGUAGES
    let provider = providers.iter().find(|p| p.language() == language).unwrap();
    project.enablement(provider.as_ref()).1
}

#[test]
fn defaults_come_from_lang_yaml() {
    assert_eq!(of("", "json"), On);
    assert_eq!(of("", "php"), OffByDefault);
}

#[test]
fn a_dialect_follows_its_base_unless_named() {
    assert_eq!(of("", "c"), OffByDefault, "c on cpp");
    assert_eq!(of("languages: { cpp: on }", "c"), On);
    assert_eq!(of("languages: { cpp: on, c: off }", "c"), OffByProject);
    assert_eq!(of("languages: { css: off }", "scss"), OffByProject);
    assert_eq!(of("languages: { css: off, scss: on }", "scss"), On);
}
