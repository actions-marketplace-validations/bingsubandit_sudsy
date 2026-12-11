//! The rules that read the symbol index, on Protobuf: an import nothing uses and a type that two
//! rpcs name, through the projects a run opens (`open_projects`).

use core_config::{ConfigChain, EditorConfig};
use core_incremental::{Database, File, Projects, lint, open_projects, reads_index};
use provider_api::LanguageProvider;
use salsa::EventKind;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const ON: &str = "protobuf:\n  lint:\n    rules:\n      import-used: warn\n      rpc-request-response-unique: warn\n";

struct World {
    db: Database,
    dir: TempDir,
    log: Arc<Mutex<Vec<String>>>,
}

impl World {
    fn new(config: &str) -> World {
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let providers: Vec<Box<dyn LanguageProvider>> = vec![
            Box::new(lang_protobuf::provider()),
            Box::new(lang_php::provider()),
        ];
        let mut db = Database::with_event_hook(
            providers,
            Box::new(move |event| {
                if let EventKind::WillExecute { database_key } = event.kind {
                    sink.lock().unwrap().push(format!("{database_key:?}"));
                }
            }),
        );
        db.set_config(ConfigChain::parse(config));
        World {
            db,
            dir: tempfile::tempdir().unwrap(),
            log,
        }
    }

    /// A file on disk and as an input.
    fn file(&self, path: &str, text: &str) -> File {
        let p = self.dir.path().join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        File::new(
            &self.db,
            p,
            1,
            text.to_string(),
            false,
            EditorConfig::default(),
        )
    }

    /// `(line, message)` of the index rules' findings in the file.
    fn findings(&self, file: File) -> Vec<(usize, String)> {
        let linted = lint(&self.db, file).as_ref().unwrap();
        linted
            .diagnostics
            .iter()
            .filter(|d| {
                matches!(
                    &*d.rule,
                    "import-used" | "rpc-request-response-unique" | "class-not-found"
                )
            })
            .map(|d| {
                let line = file.text(&self.db)[..usize::from(d.range.start())]
                    .matches('\n')
                    .count()
                    + 1;
                (line, d.message.clone())
            })
            .collect()
    }

    fn runs(&self, query: &str) -> usize {
        let log = self.log.lock().unwrap();
        log.iter().filter(|k| k.contains(query)).count()
    }

    fn manifest(&self) {
        std::fs::write(self.dir.path().join("buf.yaml"), "version: v2\n").unwrap();
    }
}

fn open(w: &mut World, files: &[File]) {
    let roots = [w.dir.path().to_path_buf()];
    open_projects(&mut w.db, files, &roots);
}

const PHP_ON: &str = "php:\n  lint:\n    rules:\n      class-not-found: warn\n";
const HEAD: &str = "syntax = \"proto3\";\npackage p;\n";

#[test]
fn an_import_none_of_whose_names_is_used_is_reported() {
    let mut w = World::new(ON);
    w.manifest();
    let a = w.file(
        "a.proto",
        &format!(
            "{HEAD}import \"b.proto\";\nimport \"c.proto\";\nimport public \"d.proto\";\nimport \"gone.proto\";\nmessage A {{ B b = 1; }}\n"
        ),
    );
    let files = [
        a,
        w.file("b.proto", &format!("{HEAD}message B {{}}\n")),
        w.file("c.proto", &format!("{HEAD}message C {{}}\n")),
        w.file("d.proto", &format!("{HEAD}message D {{}}\n")),
    ];
    open(&mut w, &files);
    assert_eq!(
        w.findings(a),
        [(4, "import \"c.proto\" is unused".to_string())],
        "b is used, d is public, gone.proto is not readable"
    );
}

#[test]
fn an_import_used_through_an_option_or_a_public_import_is_used() {
    let mut w = World::new(ON);
    w.manifest();
    let a = w.file(
        "a.proto",
        &format!(
            "{HEAD}import \"opts.proto\";\nimport \"re.proto\";\nmessage A {{ int32 x = 1 [(p.flag) = true]; E e = 2; }}\n"
        ),
    );
    let files = [
        a,
        w.file(
            "opts.proto",
            &format!("{HEAD}import \"google/protobuf/descriptor.proto\";\nextend google.protobuf.FieldOptions {{ bool flag = 50000; }}\n"),
        ),
        w.file("re.proto", &format!("{HEAD}import public \"inner.proto\";\n")),
        w.file("inner.proto", &format!("{HEAD}enum E {{ Z = 0; }}\n")),
    ];
    open(&mut w, &files);
    assert_eq!(
        w.findings(a),
        [],
        "the extension and the re-exported enum are used"
    );
}

#[test]
fn a_type_that_two_rpcs_of_the_project_name_is_reported_on_each() {
    let mut w = World::new(ON);
    w.manifest();
    let x = w.file(
        "x.proto",
        &format!(
            "{HEAD}message Q1 {{}}\nmessage Q2 {{}}\nmessage Shared {{}}\nmessage Own {{}}\nservice S {{\n  rpc A(Q1) returns (Shared);\n  rpc B(Q2) returns (Shared);\n  rpc C(Own) returns (Own2);\n}}\nmessage Own2 {{}}\n"
        ),
    );
    let y = w.file(
        "y.proto",
        "syntax = \"proto3\";\npackage r;\nimport \"x.proto\";\nmessage Q3 {}\nservice T {\n  rpc D(Q3) returns (p.Shared);\n}\n",
    );
    open(&mut w, &[x, y]);
    let message = "\"p.Shared\" is used as the request or response type for multiple RPCs";
    assert_eq!(
        w.findings(x),
        [(8, message.to_string()), (9, message.to_string())]
    );
    assert_eq!(w.findings(y), [(6, message.to_string())]);
}

#[test]
fn an_rpc_that_names_one_type_twice_is_reported() {
    let mut w = World::new(ON);
    w.manifest();
    let a = w.file(
        "a.proto",
        &format!("{HEAD}message M {{}}\nmessage N {{}}\nservice S {{\n  rpc A(M) returns (M);\n  rpc B(N) returns (N);\n}}\n"),
    );
    open(&mut w, &[a]);
    let lines: Vec<usize> = w.findings(a).into_iter().map(|(line, _)| line).collect();
    assert_eq!(lines, [6, 7], "one report for each rpc");
}

#[test]
fn a_file_under_no_manifest_has_no_index_findings() {
    let mut w = World::new(ON);
    let a = w.file(
        "a.proto",
        &format!("{HEAD}import \"c.proto\";\nmessage A {{}}\n"),
    );
    let c = w.file("c.proto", &format!("{HEAD}message C {{}}\n"));
    open(&mut w, &[a, c]);
    assert_eq!(w.findings(a), []);
}

#[test]
fn with_the_rules_off_no_project_is_opened_and_no_symbol_is_read() {
    let mut w = World::new("");
    w.manifest();
    let a = w.file(
        "a.proto",
        &format!("{HEAD}import \"c.proto\";\nmessage A {{}}\n"),
    );
    let c = w.file("c.proto", &format!("{HEAD}message C {{}}\n"));
    assert!(!reads_index(&w.db, a));
    open(&mut w, &[a, c]);
    assert_eq!(w.findings(a), []);
    assert_eq!(w.runs("symbols"), 0);
}

#[test]
fn a_body_edit_of_another_file_leaves_the_findings_of_a_file_as_they_are() {
    let mut w = World::new(ON);
    w.manifest();
    let a = w.file(
        "a.proto",
        &format!("{HEAD}import \"c.proto\";\nmessage A {{}}\n"),
    );
    let c = w.file("c.proto", &format!("{HEAD}message C {{}}\n"));
    open(&mut w, &[a, c]);
    assert_eq!(w.findings(a).len(), 1);
    let before = w.runs("lint(");
    let text = format!("{HEAD}message C {{}}\n// a comment\n");
    w.db.set_file_text(c, 2, text);
    assert_eq!(w.findings(a).len(), 1);
    assert_eq!(
        w.runs("lint("),
        before,
        "no lint runs again: the symbols are equal"
    );
}

const COMPOSER: &str = r#"{"autoload": {"psr-4": {"App\\": "src/"}}}"#;

#[test]
fn a_class_that_nothing_declares_is_reported_where_an_autoload_prefix_owns_its_name() {
    let mut w = World::new(PHP_ON);
    std::fs::write(w.dir.path().join("composer.json"), COMPOSER).unwrap();
    let a = w.file(
        "src/A.php",
        "<?php\nnamespace App;\nuse Other\\Thing;\nclass A extends B {\n    public function f(B $b, string $s, ?int $i, ?Missing $m, Thing $t, \\Exception $e): Gone {\n        $x = new Absent();\n        Nowhere::run();\n        try {} catch (Lost $l) {}\n        return $b instanceof Nothing ? Fine::class : null;\n    }\n}\n",
    );
    let b = w.file("src/B.php", "<?php\nnamespace App;\nclass B {}\n");
    open(&mut w, &[a, b]);
    let lines: Vec<usize> = w.findings(a).into_iter().map(|(line, _)| line).collect();
    assert_eq!(
        lines,
        [5, 5, 6, 7, 8, 9],
        "Missing and Gone, new, static call, catch, instanceof; Thing and \\Exception are outside the prefix, ::class is not a use"
    );
}

#[test]
fn a_define_call_leaves_classes_provable_but_a_class_alias_does_not() {
    let mut w = World::new(PHP_ON);
    std::fs::write(w.dir.path().join("composer.json"), COMPOSER).unwrap();
    let a = w.file(
        "src/A.php",
        "<?php\nnamespace App;\nclass A { function f(Missing $x) {} }\n",
    );
    let d = w.file("src/D.php", "<?php\ndefine('X', 1);\n");
    open(&mut w, &[a, d]);
    assert_eq!(w.findings(a).len(), 1, "define declares constants");
    let literal = w.file(
        "src/E.php",
        "<?php\nnamespace App;\nclass_alias(A::class, 'App\\\\Old');\n",
    );
    open(&mut w, &[a, d, literal]);
    assert_eq!(
        w.findings(a).len(),
        1,
        "an alias of a known name declares only that name"
    );
    let dynamic = w.file("src/F.php", "<?php\nclass_alias($from, $to);\n");
    open(&mut w, &[a, d, literal, dynamic]);
    assert_eq!(
        w.findings(a),
        [],
        "class_alias of unknown names may declare the class"
    );
}

#[test]
fn an_alias_name_that_is_not_a_plain_literal_makes_the_project_blind() {
    for dynamic in [
        "class_alias(A::class, \"App\\\\$name\");",
        "class_alias(A::class, 'App\\\\' . 'Old');",
        "class_alias(A::class, $to::class);",
        "class_alias(A::class, self::class);",
    ] {
        let mut w = World::new(PHP_ON);
        std::fs::write(w.dir.path().join("composer.json"), COMPOSER).unwrap();
        let a = w.file(
            "src/A.php",
            "<?php\nnamespace App;\nclass A { function f(Missing $x) {} }\n",
        );
        let d = w.file("src/D.php", &format!("<?php\nnamespace App;\n{dynamic}\n"));
        open(&mut w, &[a, d]);
        assert_eq!(w.findings(a), [], "{dynamic}");
    }
}

#[test]
fn a_protobuf_message_named_like_a_keyword_of_another_case_is_a_type() {
    let mut w = World::new(ON);
    w.manifest();
    let a = w.file(
        "a.proto",
        &format!("{HEAD}import \"b.proto\";\nmessage A {{ String s = 1; }}\n"),
    );
    let b = w.file(
        "b.proto",
        &format!("{HEAD}message String {{}}\nmessage Double {{}}\n"),
    );
    open(&mut w, &[a, b]);
    assert_eq!(w.findings(a), [], "the import is used by String");
}

#[test]
fn a_class_the_file_tests_for_is_not_reported() {
    let mut w = World::new(PHP_ON);
    std::fs::write(w.dir.path().join("composer.json"), COMPOSER).unwrap();
    let a = w.file(
        "src/A.php",
        "<?php\nnamespace App;\nclass A { function f() {\n    if (class_exists(Foo::class)) { new Foo(); }\n    if (interface_exists('App\\\\Bar')) { new Bar(); }\n    new Plain();\n} }\n",
    );
    open(&mut w, &[a]);
    let lines: Vec<usize> = w.findings(a).into_iter().map(|(l, _)| l).collect();
    assert_eq!(lines, [6], "only the unguarded name");
}

#[test]
fn a_file_the_run_left_out_or_a_run_on_a_subfolder_proves_nothing_absent() {
    let mut w = World::new(PHP_ON);
    std::fs::write(w.dir.path().join("composer.json"), COMPOSER).unwrap();
    let a = w.file(
        "src/A.php",
        "<?php\nnamespace App;\nclass A { function f(Missing $x) {} }\n",
    );
    open(&mut w, &[a]);
    assert_eq!(w.findings(a).len(), 1, "everything under the root was read");
    // On disk, but not in the run (an ignored file), off its autoload path.
    let mut w2 = World::new(PHP_ON);
    std::fs::write(w2.dir.path().join("composer.json"), COMPOSER).unwrap();
    let a2 = w2.file(
        "src/A.php",
        "<?php\nnamespace App;\nclass A { function f(Missing $x) {} }\n",
    );
    std::fs::create_dir_all(w2.dir.path().join("generated")).unwrap();
    std::fs::write(
        w2.dir.path().join("generated/Any.php"),
        "<?php\nnamespace App;\nclass Missing {}\n",
    )
    .unwrap();
    open(&mut w2, &[a2]);
    assert_eq!(w2.findings(a2), [], "a file left out may declare it");
    // A run on a subfolder does not read every file of the project.
    let mut w3 = World::new(PHP_ON);
    std::fs::write(w3.dir.path().join("composer.json"), COMPOSER).unwrap();
    let a3 = w3.file(
        "src/A.php",
        "<?php\nnamespace App;\nclass A { function f(Missing $x) {} }\n",
    );
    let sub = [w3.dir.path().join("src")];
    open_projects(&mut w3.db, &[a3], &sub);
    assert_eq!(w3.findings(a3), [], "a subfolder run is not complete");
}

#[test]
fn a_stray_file_in_node_modules_does_not_leave_the_project_incomplete() {
    let mut w = World::new(PHP_ON);
    std::fs::write(w.dir.path().join("composer.json"), COMPOSER).unwrap();
    let a = w.file(
        "src/A.php",
        "<?php\nnamespace App;\nclass A { function f(Missing $x) {} }\n",
    );
    std::fs::create_dir_all(w.dir.path().join("node_modules/p")).unwrap();
    std::fs::write(
        w.dir.path().join("node_modules/p/Any.php"),
        "<?php\nnamespace App;\nclass Missing {}\n",
    )
    .unwrap();
    open(&mut w, &[a]);
    assert_eq!(w.findings(a).len(), 1, "dependency folders are not walked");
}

#[test]
fn a_project_is_walked_for_left_out_files_only_once_a_run_reads_it_whole() {
    let mut w = World::new(PHP_ON);
    std::fs::write(w.dir.path().join("composer.json"), COMPOSER).unwrap();
    let a = w.file(
        "src/A.php",
        "<?php\nnamespace App;\nclass A { function f(Missing $x) {} }\n",
    );
    let left_out = |w: &World| Projects::get(&w.db).list(&w.db)[0].left_out;
    let sub = [w.dir.path().join("src")];
    open_projects(&mut w.db, &[a], &sub);
    assert_eq!(left_out(&w), None, "a subfolder run does not walk");
    assert_eq!(w.findings(a), []);
    open(&mut w, &[a]);
    assert_eq!(left_out(&w), Some(false), "the same files, now read whole");
    assert_eq!(w.findings(a).len(), 1);
}
