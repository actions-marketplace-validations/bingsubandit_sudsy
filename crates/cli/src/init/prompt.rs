//! The questions of `sudsy init` as a trait, so the flow holds no terminal code: arrow keys on a
//! terminal (`dialoguer`), numbered lines on a dumb terminal or scripted input, and the defaults
//! for `--yes`.

use anyhow::Result;
use std::io::{BufRead, Write};

/// An answer was given up: Esc, Ctrl-C, or the input ended.
#[derive(Debug)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// One choice: a label and a short description.
pub struct Item {
    pub label: String,
    pub hint: String,
}

impl Item {
    pub fn new(label: impl Into<String>, hint: impl Into<String>) -> Self {
        Item {
            label: label.into(),
            hint: hint.into(),
        }
    }

    /// `label · hint`, the hint dimmed where the terminal has colour, cut to `width` columns (the
    /// hint goes first). The cut is made on the plain text, so the codes never count or break.
    fn text(&self, width: usize) -> String {
        self.styled(width, console::colors_enabled_stderr())
    }

    fn styled(&self, width: usize, color: bool) -> String {
        if self.hint.is_empty() {
            return console::truncate_str(&self.label, width.max(12), "...").into_owned();
        }
        let head = format!("{} · ", self.label);
        let plain = format!("{head}{}", self.hint);
        let cut = console::truncate_str(&plain, width.max(12), "...");
        match cut.strip_prefix(&head) {
            Some(rest) => format!("{head}{}", console::style(rest).dim().force_styling(color)),
            None => cut.into_owned(),
        }
    }
}

pub trait Prompter {
    fn select(&mut self, question: &str, items: &[Item], default: usize) -> Result<usize>;
    fn confirm(&mut self, question: &str, default: bool) -> Result<bool>;
    /// A line of text between the questions.
    fn say(&mut self, text: &str);
}

/// Takes every default (`--yes`).
pub struct Defaults;

impl Prompter for Defaults {
    fn select(&mut self, _: &str, _: &[Item], default: usize) -> Result<usize> {
        Ok(default)
    }
    fn confirm(&mut self, _: &str, default: bool) -> Result<bool> {
        Ok(default)
    }
    fn say(&mut self, text: &str) {
        eprintln!("{text}");
    }
}

/// Arrow keys, space and Enter on a terminal; Esc or Ctrl-C cancel.
pub struct Terminal {
    term: console::Term,
    theme: dialoguer::theme::ColorfulTheme,
}

impl Terminal {
    pub fn new() -> Self {
        // `console` raises SIGINT itself on Ctrl-C: give the cursor back and say nothing was written.
        let set = ctrlc::set_handler(|| {
            let term = console::Term::stderr();
            let _ = term.show_cursor();
            let _ = term.write_line("\ncancelled; nothing written");
            std::process::exit(130);
        });
        HANDLER.store(set.is_ok(), std::sync::atomic::Ordering::Relaxed);
        Terminal {
            term: console::Term::stderr(),
            theme: dialoguer::theme::ColorfulTheme::default(),
        }
    }

    /// The line that stays after a question: its text and the names chosen.
    fn result(&self, question: &str, answer: &str) {
        let width = usize::from(self.term.size().1).saturating_sub(4);
        let line = format!("{} {question} · {answer}", console::style("✔").green());
        let _ = self
            .term
            .write_line(&console::truncate_str(&line, width, "…"));
    }

    /// Columns an item may take: the terminal width minus the marker the library draws.
    fn width(&self) -> usize {
        usize::from(self.term.size().1).saturating_sub(6)
    }
}

/// The Ctrl-C handler is installed: it prints the cancel line and exits.
static HANDLER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Esc gives `None`, Ctrl-C an `Interrupted` error: both cancel.
fn done<T>(r: dialoguer::Result<Option<T>>) -> Result<T> {
    match r {
        Ok(Some(v)) => Ok(v),
        Ok(None) => Err(Cancelled.into()),
        Err(dialoguer::Error::IO(e)) if e.kind() == std::io::ErrorKind::Interrupted => {
            // The handler is exiting the process; do not race it with a second message.
            while HANDLER.load(std::sync::atomic::Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
            Err(Cancelled.into())
        }
        Err(e) => Err(e.into()),
    }
}

impl Prompter for Terminal {
    fn select(&mut self, question: &str, items: &[Item], default: usize) -> Result<usize> {
        let w = self.width();
        let texts: Vec<String> = items.iter().map(|i| i.text(w)).collect();
        let at = done(
            dialoguer::Select::with_theme(&self.theme)
                .with_prompt(question)
                .items(&texts)
                .default(default)
                .report(false)
                .interact_on_opt(&self.term),
        )?;
        self.result(question, &items[at].label);
        Ok(at)
    }

    fn confirm(&mut self, question: &str, default: bool) -> Result<bool> {
        let yes = done(
            dialoguer::Confirm::with_theme(&self.theme)
                .with_prompt(question)
                .default(default)
                .report(false)
                .interact_on_opt(&self.term),
        )?;
        self.result(question, if yes { "yes" } else { "no" });
        Ok(yes)
    }

    fn say(&mut self, text: &str) {
        let _ = self.term.write_line(text);
    }
}

/// Numbered lines read from `input` and written to `out`: a dumb terminal, or scripted input.
/// The end of the input cancels.
pub struct Lines<R, W> {
    pub input: R,
    pub out: W,
}

impl<R: BufRead, W: Write> Lines<R, W> {
    fn line(&mut self, prompt: &str) -> Result<String> {
        write!(self.out, "{prompt}")?;
        self.out.flush()?;
        let mut line = String::new();
        if self.input.read_line(&mut line)? == 0 {
            return Err(Cancelled.into());
        }
        Ok(line.trim().to_string())
    }

    fn list(&mut self, question: &str, items: &[Item], default: usize) -> Result<()> {
        writeln!(self.out, "{question}")?;
        for (i, item) in items.iter().enumerate() {
            let mark = if i == default { "*" } else { " " };
            writeln!(
                self.out,
                " {mark}{:>2}) {}",
                i + 1,
                item.styled(usize::MAX, console::colors_enabled_stderr())
            )?;
        }
        Ok(())
    }
}

impl<R: BufRead, W: Write> Prompter for Lines<R, W> {
    fn select(&mut self, question: &str, items: &[Item], default: usize) -> Result<usize> {
        self.list(question, items, default)?;
        loop {
            let answer = self.line(&format!("number, Enter for {}: ", default + 1))?;
            if answer.is_empty() {
                return Ok(default);
            }
            match answer.parse::<usize>() {
                Ok(n) if (1..=items.len()).contains(&n) => return Ok(n - 1),
                _ => writeln!(self.out, "not a choice: {answer}")?,
            }
        }
    }

    fn confirm(&mut self, question: &str, default: bool) -> Result<bool> {
        let hint = if default { "Y/n" } else { "y/N" };
        loop {
            let answer = self.line(&format!("{question} [{hint}] "))?;
            match answer.to_ascii_lowercase().as_str() {
                "" => return Ok(default),
                "y" | "yes" => return Ok(true),
                "n" | "no" => return Ok(false),
                _ => writeln!(self.out, "answer y or n")?,
            }
        }
    }

    fn say(&mut self, text: &str) {
        let _ = writeln!(self.out, "{text}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(input: &str) -> Lines<&[u8], Vec<u8>> {
        Lines {
            input: input.as_bytes(),
            out: Vec::new(),
        }
    }

    fn items() -> Vec<Item> {
        ["a", "b", "c"].map(|l| Item::new(l, "")).into()
    }

    #[test]
    fn enter_takes_the_default_and_a_number_picks() {
        assert_eq!(lines("\n").select("q", &items(), 1).unwrap(), 1);
        assert_eq!(lines("3\n").select("q", &items(), 1).unwrap(), 2);
        assert_eq!(lines("9\n1\n").select("q", &items(), 1).unwrap(), 0);
    }

    #[test]
    fn the_end_of_the_input_cancels() {
        let err = lines("").confirm("ok?", true).unwrap_err();
        assert!(err.downcast_ref::<Cancelled>().is_some());
        assert!(lines("n\n").confirm("ok?", true).is_ok_and(|v| !v));
    }

    #[test]
    fn long_items_are_cut_to_the_width() {
        let item = Item::new("label", "x".repeat(200));
        assert!(item.text(40).chars().count() <= 40);
    }

    #[test]
    fn the_hint_follows_a_separator_and_is_dimmed_only_with_colour() {
        let item = Item::new("label", "what it does");
        assert_eq!(item.styled(80, false), "label · what it does");
        let colored = item.styled(80, true);
        assert!(colored.starts_with("label · \x1b[2m") && colored.ends_with("\x1b[0m"));
        assert_eq!(console::strip_ansi_codes(&colored), "label · what it does");
    }

    #[test]
    fn a_cut_hint_keeps_its_codes_whole_and_its_width() {
        let item = Item::new("label", "x".repeat(200));
        let cut = item.styled(40, true);
        assert_eq!(console::measure_text_width(&cut), 40);
        assert!(
            cut.contains("\x1b[2m") && cut.ends_with("...\x1b[0m"),
            "{cut:?}"
        );
    }
}
