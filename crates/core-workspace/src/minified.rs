//! Minified files: generated bundles that nobody edits and whose findings are noise. A file is
//! minified when its name has a `.min.` part (`app.min.js`) or it is over [`MIN_SIZE`] bytes and
//! its lines average over [`MAX_AVERAGE_LINE`] bytes, judged on the first [`SAMPLE`] bytes (the
//! whole file when it is shorter). Hand-written files stay below 100 on average (the first-use
//! corpus: the longest of 733 files over 1 KB was 96, the one minified file 39,606). Data that
//! starts with `{` or `[` (JSON, notebooks with embedded images) is never judged by its lines,
//! and the size floor keeps one-line queries and generated snippets in.
//!
//! concept: none (infrastructure: file discovery)

use std::io::Read;
use std::path::Path;

/// Files up to this size are never minified by content.
pub const MIN_SIZE: u64 = 4096;
/// The average line length (bytes) above which a file counts as minified.
pub const MAX_AVERAGE_LINE: usize = 500;
/// How much of a file the content check reads.
pub const SAMPLE: usize = 8192;

/// Is `path` a minified file? Unreadable files are not.
pub fn is_minified(path: &Path) -> bool {
    if path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.contains(".min."))
    {
        return true;
    }
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    if file.metadata().map_or(true, |m| m.len() <= MIN_SIZE) {
        return false;
    }
    let mut sample = vec![0u8; SAMPLE];
    let Ok(read) = file.read(&mut sample) else {
        return false;
    };
    average_line_is_long(&sample[..read])
}

fn average_line_is_long(text: &[u8]) -> bool {
    if matches!(
        text.iter().find(|b| !b.is_ascii_whitespace()),
        Some(b'{' | b'[')
    ) {
        return false;
    }
    let lines = text.iter().filter(|&&b| b == b'\n').count().max(1);
    text.len() / lines > MAX_AVERAGE_LINE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(dir: &tempfile::TempDir, name: &str, text: &str) -> std::path::PathBuf {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn a_min_name_or_very_long_lines_make_a_minified_file() {
        let dir = tempfile::tempdir().unwrap();
        let long = format!("var a=\"{}\";", "x".repeat(6000));
        assert!(is_minified(&file(&dir, "a.min.js", "x = 1\n")));
        assert!(is_minified(&file(&dir, "bundle.js", &long)));
        // data is not judged by its lines
        let data = format!("{{\"a\":\"{}\"}}", "x".repeat(9000));
        assert!(!is_minified(&file(&dir, "data.json", &data)));
        // many long lines: the average counts, not one line
        let lines = format!("{}\n", "y".repeat(700)).repeat(8);
        assert!(is_minified(&file(&dir, "b.js", &lines)));
    }

    #[test]
    fn short_or_ordinary_files_are_not() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!is_minified(&file(&dir, "small.js", &"z".repeat(3000))));
        assert!(!is_minified(&file(
            &dir,
            "code.js",
            &"let a = 1;\n".repeat(400)
        )));
        // one long line among ordinary ones
        let mixed = format!("{}\n{}", "q".repeat(600), "let a = 1;\n".repeat(200));
        assert!(!is_minified(&file(&dir, "mixed.js", &mixed)));
        assert!(!is_minified(&dir.path().join("missing.js")));
        assert!(!is_minified(&file(&dir, "admin.js", "x\n")));
    }
}
