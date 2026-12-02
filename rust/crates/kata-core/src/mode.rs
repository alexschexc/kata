//! Professional and Personal mode: which books and plans the Library shows.
//!
//! Professional mode (the default on every launch) hides the Bible and every book on the
//! Personal list, together with every reading plan that reads any of them. Personal mode shows
//! everything. Only the Personal list is saved; the mode itself is never remembered.

use crate::plan::Plan;
use std::collections::BTreeSet;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Professional,
    Personal,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Professional => "Professional",
            Mode::Personal => "Personal",
        }
    }

    pub fn toggled(self) -> Mode {
        match self {
            Mode::Professional => Mode::Personal,
            Mode::Personal => Mode::Professional,
        }
    }
}

/// The current mode and the converted books (by library file name) kept for Personal mode.
#[derive(Debug, Clone, Default)]
pub struct Visibility {
    pub mode: Mode,
    personal_books: BTreeSet<String>,
}

pub fn list_path(base: &str) -> String {
    format!("{base}.personal")
}

impl Visibility {
    pub fn new(mode: Mode, personal_books: BTreeSet<String>) -> Visibility {
        Visibility {
            mode,
            personal_books,
        }
    }

    /// Reads the Personal list saved next to the state file (none yet is an empty list).
    pub fn load(base: &str, mode: Mode) -> io::Result<Visibility> {
        let personal_books = match std::fs::read_to_string(list_path(base)) {
            Ok(text) => text
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeSet::new(),
            Err(error) => return Err(error),
        };
        Ok(Visibility::new(mode, personal_books))
    }

    pub fn save(&self, base: &str) -> io::Result<()> {
        let path = list_path(base);
        if let Some(parent) = Path::new(&path).parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut text = String::new();
        for file in &self.personal_books {
            text.push_str(file);
            text.push('\n');
        }
        std::fs::write(path, text)
    }

    pub fn personal(&self) -> bool {
        self.mode == Mode::Personal
    }

    pub fn is_personal_book(&self, file: &str) -> bool {
        self.personal_books.contains(file)
    }

    /// Adds the book to the Personal list, or removes it. Returns true when it is now listed.
    pub fn toggle_book(&mut self, file: &str) -> bool {
        if self.personal_books.remove(file) {
            false
        } else {
            self.personal_books.insert(file.to_string());
            true
        }
    }

    /// True when a converted book may be shown in the current mode.
    pub fn book_visible(&self, file: &str) -> bool {
        self.personal() || !self.is_personal_book(file)
    }

    /// True when a plan may be shown: in Professional mode a plan that reads the Bible or any
    /// Personal-list book is hidden.
    pub fn plan_visible(&self, plan: &Plan) -> bool {
        self.personal()
            || plan
                .config()
                .streams
                .iter()
                .all(|stream| match &stream.library {
                    None => false,
                    Some(file) => !self.is_personal_book(file),
                })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(json: &str) -> Plan {
        Plan::new(json.as_bytes()).unwrap()
    }

    const BIBLE: &str = r#"{"name":"B","repeat":true,"phases":[{"days":21,"rates":[1]}],"streams":[{"books":[{"name":"John","chapters":21}]}]}"#;
    const BOOK: &str = r#"{"name":"K","repeat":true,"phases":[{"days":3,"rates":[1]}],"streams":[{"books":[{"name":"Ch","chapters":3}],"library":"x.json","unit":"chapter"}]}"#;
    const MIXED: &str = r#"{"name":"M","repeat":true,"phases":[{"days":3,"rates":[1,7]}],"streams":[{"books":[{"name":"Ch","chapters":3}],"library":"x.json","unit":"chapter"},{"books":[{"name":"John","chapters":21}]}]}"#;

    #[test]
    fn default_mode_is_professional() {
        assert_eq!(Visibility::default().mode, Mode::Professional);
    }

    #[test]
    fn professional_hides_bible_and_personal_books_and_their_plans() {
        let mut visibility = Visibility::default();
        assert!(visibility.plan_visible(&plan(BOOK)));
        assert!(!visibility.plan_visible(&plan(BIBLE)));
        assert!(!visibility.plan_visible(&plan(MIXED)));
        assert!(visibility.toggle_book("x.json"));
        assert!(!visibility.book_visible("x.json"));
        assert!(!visibility.plan_visible(&plan(BOOK)));
    }

    #[test]
    fn personal_shows_everything() {
        let mut visibility = Visibility::new(Mode::Personal, BTreeSet::new());
        visibility.toggle_book("x.json");
        assert!(visibility.book_visible("x.json"));
        assert!(visibility.plan_visible(&plan(BIBLE)));
        assert!(visibility.plan_visible(&plan(BOOK)));
    }

    #[test]
    fn toggling_twice_removes_the_book() {
        let mut visibility = Visibility::default();
        assert!(visibility.toggle_book("x.json"));
        assert!(!visibility.toggle_book("x.json"));
        assert!(visibility.book_visible("x.json"));
    }

    #[test]
    fn list_round_trips_and_mode_is_not_saved() {
        let dir = std::env::temp_dir().join(format!("kata-mode-{}", std::process::id()));
        let base = dir.join("state.json").to_string_lossy().into_owned();
        let mut visibility = Visibility::new(Mode::Personal, BTreeSet::new());
        visibility.toggle_book("a.json");
        visibility.save(&base).unwrap();
        let loaded = Visibility::load(&base, Mode::Professional).unwrap();
        assert_eq!(loaded.mode, Mode::Professional);
        assert!(loaded.is_personal_book("a.json"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
