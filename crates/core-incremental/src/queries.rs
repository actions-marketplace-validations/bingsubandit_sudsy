//! The derived queries. Dependencies (an arrow reads "reads"):
//!
//! ```text
//! format ──> parse ──> parse_settings ──> options ──> config ──> ConfigFile
//!    │          │                              │
//!    │          └──────────────────────────> selection ──> File.path
//!    ├──> options, File.text/version/had_bom
//!    └──> layout (the layout rules' directives; see [`crate::rules`])
//! ```
//!
//! Rule results are two more queries over `parse` (see [`crate::rules`]): `lint_settings(file)`
//! reads the config and the selection, and `lint(file)` reads `parse`, `lint_settings` and
//! `semantics(file)`, the provider's answers for the layers the file's rules ask for (empty at
//! `fast`, so syntax-only runs never touch the semantic model).
//!
//! concept: none (infrastructure: derived queries)

use crate::db::Db;
use crate::embedded::format_embedded;
use crate::failure::{Failure, Stage, guarded};
use crate::inputs::{ConfigFile, File};
use crate::intern::Interner;
use core_config::{ConfigChain, FileInput, ResolvedOptions};
use core_syntax::{GreenNode, SyntaxNode};
use provider_api::{
    LanguageProvider, ParseError, ParseResult, SourceFile, format_parsed_with, resolve_dialect,
    select_provider_index,
};
use std::cell::RefCell;
use std::sync::Arc;

/// Which provider handles a file and the dialect its matcher selects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    /// Position in [`Db::providers`].
    pub provider: usize,
    pub matcher_dialect: Option<String>,
}

/// Format options of one file, with the dialect fixed (see [`resolve_dialect`]).
#[derive(Clone, Debug, PartialEq)]
pub struct FileOptions {
    pub resolved: ResolvedOptions,
    pub language_version: Option<String>,
}

/// The part of the options that parsing reads: a separate value so that changing, say,
/// `indent_size` leaves the parse valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseSettings {
    pub language_version: Option<String>,
    /// Conditional compilation symbols (C#), from the `preprocessor_symbols` option.
    pub preprocessor_symbols: Vec<String>,
}

/// A parse as a query value. The tree is a green node: immutable, reference counted (cloning is
/// a pointer copy) and `Send + Sync`, unlike the red `SyntaxNode` the formatter wants, which is
/// rebuilt from it in O(1) wherever it is needed. Equality is structural and, because the tree
/// is lossless, equal trees mean equal text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub green: GreenNode,
    pub errors: Vec<ParseError>,
}

impl Parsed {
    pub fn root(&self) -> SyntaxNode {
        SyntaxNode::new_root(self.green.clone())
    }
}

fn unsupported() -> Failure {
    Failure::message(Stage::Unsupported, "no provider handles this file")
}

/// The config files, checked against the providers' option declarations (preset names, option
/// names and values in every section). Errors carry the path and position of the offending value.
#[salsa::tracked(returns(ref))]
pub fn config(db: &dyn Db) -> Result<ConfigChain, Failure> {
    let chain = ConfigFile::get(db)
        .chain(db)
        .as_ref()
        .map_err(|e| Failure::new(Stage::Config, e))?;
    let schemas: Vec<(&str, &core_config::OptionSchema)> = db
        .providers()
        .iter()
        .map(|p| (p.language(), p.option_schema()))
        .collect();
    chain
        .validate(&schemas)
        .map_err(|e| Failure::new(Stage::Config, &e))?;
    Ok(chain.clone())
}

/// Language and dialect selection: depends only on the file's path.
#[salsa::tracked(returns(ref))]
pub fn selection(db: &dyn Db, file: File) -> Option<Selection> {
    select_provider_index(db.providers(), file.path(db)).map(|(provider, matcher_dialect)| {
        Selection {
            provider,
            matcher_dialect,
        }
    })
}

/// Resolved format options of a file. Depends on the config and the selection, so a config edit
/// re-resolves it, but a file whose options come out equal does not disturb its dependents.
#[salsa::tracked(returns(ref))]
pub fn options(db: &dyn Db, file: File) -> Result<Arc<FileOptions>, Failure> {
    let Some(sel) = selection(db, file) else {
        return Err(unsupported());
    };
    let config = config(db).as_ref().map_err(Clone::clone)?;
    let provider = &db.providers()[sel.provider];
    let input = FileInput::language(provider.language())
        .with_base(provider.config_base())
        .with_path(file.path(db))
        .with_editorconfig(file.editorconfig(db));
    let mut resolved = config
        .format_options(&input, provider.option_schema())
        .map_err(|e| Failure::new(Stage::Options, &e))?
        .options;
    let language_version = resolve_dialect(&mut resolved, sel.matcher_dialect.clone());
    static OPTIONS: Interner<FileOptions> = Interner::new();
    Ok(OPTIONS.intern(FileOptions {
        resolved,
        language_version,
    }))
}

/// The only part of the options that parsing reads.
#[salsa::tracked(returns(clone))]
pub fn parse_settings(db: &dyn Db, file: File) -> Option<ParseSettings> {
    options(db, file).as_ref().ok().map(|o| ParseSettings {
        language_version: o.language_version.clone(),
        preprocessor_symbols: o
            .resolved
            .strings(core_config::opt::PREPROCESSOR_SYMBOLS)
            .map(String::from)
            .collect(),
    })
}

/// The file as the provider sees it.
pub(crate) fn source_file(db: &dyn Db, file: File, settings: Option<ParseSettings>) -> SourceFile {
    let (language_version, preprocessor_symbols) = settings
        .map(|s| (s.language_version, s.preprocessor_symbols))
        .unwrap_or_default();
    SourceFile {
        id: file.path(db).to_string_lossy().into_owned(),
        version: file.version(db),
        text: file.text(db).clone(),
        had_bom: file.had_bom(db),
        language_version,
        preprocessor_symbols,
        for_format: false,
    }
}

pub(crate) fn provider_of(db: &dyn Db, file: File) -> Result<&dyn LanguageProvider, Failure> {
    let sel = selection(db, file).as_ref().ok_or_else(unsupported)?;
    Ok(db.providers()[sel.provider].as_ref())
}

/// The memoized parse; see [`parse`].
#[salsa::tracked(returns(ref))]
fn parse_memo(db: &dyn Db, file: File) -> Result<Parsed, Failure> {
    parse_as(db, file, false)
}

/// [`parse_memo`] for formatting: the tree of a provider that adds what only the layout reads; the
/// plain tree for the others.
#[salsa::tracked(returns(ref))]
fn parse_for_format_memo(db: &dyn Db, file: File) -> Result<Parsed, Failure> {
    if provider_of(db, file)?.parses_for_format() {
        parse_as(db, file, true)
    } else {
        parse_memo(db, file).clone()
    }
}

/// The trees of one file's pass: file, whether it is the formatting tree, and the parse.
type Held = Vec<(File, bool, Result<Parsed, Failure>)>;

thread_local! {
    /// The trees of the file the thread is working on inside [`for_one_file`], by file and
    /// whether it is the formatting tree. `None` outside such a scope.
    static HELD: RefCell<Option<Held>> =
        const { RefCell::new(None) };
}

/// Runs `work`, the whole pass over one file, with its parse trees held on this thread instead
/// of memoized: the queries `work` runs share one parse per tree kind, and the trees are dropped
/// when it returns. What stays in the database is each query's small result (diagnostics,
/// formatted text, facts), so a run over a large repository holds one tree per worker, not one
/// per file. Outside a scope (an editor, `fix`) `parse` is the memoized query.
pub fn for_one_file<R>(work: impl FnOnce() -> R) -> R {
    struct Release(Option<Held>);
    impl Drop for Release {
        fn drop(&mut self) {
            HELD.with(|held| *held.borrow_mut() = self.0.take());
        }
    }
    let _release = Release(HELD.with(|held| held.borrow_mut().replace(Vec::new())));
    work()
}

fn held(
    file: File,
    for_format: bool,
    parse: impl FnOnce() -> Result<Parsed, Failure>,
) -> Option<Result<Parsed, Failure>> {
    let found = HELD.with(|held| {
        let held = held.borrow();
        let held = held.as_ref()?;
        Some(
            held.iter()
                .find(|(f, ff, _)| *f == file && *ff == for_format)
                .map(|(_, _, parsed)| parsed.clone()),
        )
    })?;
    if let Some(parsed) = found {
        return Some(parsed);
    }
    let parsed = parse();
    HELD.with(|held| {
        if let Some(held) = held.borrow_mut().as_mut() {
            held.push((file, for_format, parsed.clone()));
        }
    });
    Some(parsed)
}

/// Parse tree and parse errors.
///
/// Not a pure function for C#: the provider talks to a worker process. It is still a sound
/// query because its answer is determined by the inputs it reads (path, version, text, dialect)
/// as long as the worker is deterministic, which the protocol requires. A worker that is
/// missing, crashed or refusing is an `Err(Failure)` value like any other result; it is
/// memoized, so one run does not retry a worker that is gone. Setting the file again (same text,
/// new version) retries. Inside [`for_one_file`] it is held for the file's pass instead.
pub fn parse(db: &dyn Db, file: File) -> Result<Parsed, Failure> {
    held(file, false, || parse_as(db, file, false)).unwrap_or_else(|| parse_memo(db, file).clone())
}

/// [`parse`] for formatting: the tree of a provider that adds what only the layout reads; the
/// plain tree for the others.
pub fn parse_for_format(db: &dyn Db, file: File) -> Result<Parsed, Failure> {
    if !provider_of(db, file)?.parses_for_format() {
        return parse(db, file);
    }
    held(file, true, || parse_as(db, file, true))
        .unwrap_or_else(|| parse_for_format_memo(db, file).clone())
}

fn parse_as(db: &dyn Db, file: File, for_format: bool) -> Result<Parsed, Failure> {
    let provider = provider_of(db, file)?;
    let source = SourceFile {
        for_format,
        ..source_file(db, file, parse_settings(db, file))
    };
    match provider_api::guard::parse(provider, &source) {
        Ok(result) => Ok(Parsed {
            green: result.tree.green().into_owned(),
            errors: result.errors,
        }),
        Err(e) => Err(Failure::new(Stage::Parse, &e)),
    }
}

/// The formatted text, or why the file is left alone: a worker failure, syntax errors, a
/// formatter error, or (debug builds) a failed safety check (lossless, meaning-preserving; see
/// `core_format::safety`). The safety check's re-parse of the output goes straight to the
/// provider: the output is not a file, so there is nothing to key a query on.
#[salsa::tracked(returns(ref))]
pub fn format(db: &dyn Db, file: File) -> Result<String, Failure> {
    guarded(Stage::Format, || format_body(db, file))
}

/// Whether formatting changes the file, for the runs that only check: the formatted text is not
/// kept, so a run over a large repository holds a flag per file, not a second copy of its text.
/// (A file whose rules read the formatter's findings has the text memoized by `format` anyway.)
#[salsa::tracked]
pub fn format_changes(db: &dyn Db, file: File) -> Result<bool, Failure> {
    guarded(Stage::Format, || {
        let reads = crate::rules::active_rules(db, file)
            .as_ref()
            .is_ok_and(|(active, _)| active.iter().any(|a| a.rule.reads_formatted()));
        let text = if reads {
            format(db, file).as_ref().map_err(Clone::clone)?.clone()
        } else {
            format_body(db, file)?
        };
        Ok(text != *file.text(db))
    })
}

fn format_body(db: &dyn Db, file: File) -> Result<String, Failure> {
    let provider = provider_of(db, file)?;
    let parsed = parse_for_format(db, file)?;
    let options = options(db, file).as_ref().map_err(Clone::clone)?;
    let directives = crate::rules::layout(db, file)
        .as_ref()
        .map_err(Clone::clone)?;
    let source = SourceFile {
        for_format: true,
        ..source_file(db, file, parse_settings(db, file))
    };
    let result = ParseResult {
        tree: parsed.root(),
        errors: parsed.errors.clone(),
    };
    let engine = crate::embedded::Engine::new(db, file);
    let text = format_parsed_with(
        provider,
        &source,
        &result,
        &options.resolved,
        directives,
        Some(&engine),
    )
    .map_err(|e| Failure::new(Stage::Format, &e))?;
    Ok(format_embedded(
        db,
        file,
        provider,
        &options.resolved,
        &result.tree,
        text,
    ))
}
