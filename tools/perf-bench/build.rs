//! The bench builds this harness against the baseline's crates too (scripts/bench.sh): `file_cells`
//! and `file_language` are set when `core_rules::FileContext` has its `cells` and `language` fields,
//! so the harness builds on both sides. Delete once the baseline has the fields.
fn main() {
    let rule = "../../crates/core-rules/src/rule.rs";
    println!("cargo::rerun-if-changed={rule}");
    println!("cargo::rustc-check-cfg=cfg(file_cells)");
    println!("cargo::rustc-check-cfg=cfg(file_language)");
    let source = std::fs::read_to_string(rule).unwrap_or_default();
    if source.contains("pub cells: &'a [TextRange]") {
        println!("cargo::rustc-cfg=file_cells");
    }
    if source.contains("pub language: &'a str") {
        println!("cargo::rustc-cfg=file_language");
    }
}
