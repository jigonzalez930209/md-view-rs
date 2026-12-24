//! Find and replace.

use regex::RegexBuilder;

use crate::Editor;

/// Search flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchOptions {
    /// Treat the query as a regular expression.
    pub regex: bool,
    /// Match case.
    pub case_sensitive: bool,
    /// Match whole words.
    pub whole_word: bool,
}

/// Find/replace UI state.
#[derive(Clone, Debug, Default)]
pub struct FindState {
    /// Whether the bar is visible.
    pub open: bool,
    /// Whether the replacement row is visible.
    pub replace: bool,
    /// Search query.
    pub query: String,
    /// Replacement text.
    pub replacement: String,
    /// Search flags.
    pub options: SearchOptions,
    /// Character ranges of matches.
    pub matches: Vec<(usize, usize)>,
    /// Request focus for the query field.
    pub focus_query: bool,
    /// Request focus for the replacement field.
    pub focus_replace: bool,
}

impl FindState {
    /// Hide the bar and clear transient state.
    pub fn reset(&mut self) {
        self.open = false;
        self.replace = false;
        self.query.clear();
        self.replacement.clear();
        self.matches.clear();
        self.focus_query = false;
        self.focus_replace = false;
    }
}

impl Editor {
    pub(crate) fn match_position(&self) -> (usize, usize) {
        let total = self.find.matches.len();
        if total == 0 {
            return (0, 0);
        }
        let selection = self.selection();
        let current = self
            .find
            .matches
            .iter()
            .position(|(start, end)| *start == selection.0 && *end == selection.1)
            .map_or(0, |index| index + 1);
        (current, total)
    }

    /// The compiled search, or `None` for an empty query or an invalid pattern.
    fn search_regex(&self) -> Option<regex::Regex> {
        if self.find.query.is_empty() {
            return None;
        }
        let pattern = if self.find.options.regex {
            self.find.query.clone()
        } else {
            regex::escape(&self.find.query)
        };
        let pattern = if self.find.options.whole_word {
            format!(r"\b(?:{pattern})\b")
        } else {
            pattern
        };
        RegexBuilder::new(&pattern)
            .case_insensitive(!self.find.options.case_sensitive)
            // `^` and `$` match at line starts and ends, as in other editors.
            .multi_line(true)
            .size_limit(10 * 1024 * 1024)
            .build()
            .ok()
    }

    /// Recompute matches from the current query and document.
    pub(crate) fn recompute_matches(&mut self) {
        self.find.matches.clear();
        let Some(regex) = self.search_regex() else {
            return;
        };
        let text = self.document.snapshot();
        self.find.matches = regex
            .find_iter(&text)
            // Empty matches (`a*`, `^`) cannot be selected or stepped through.
            .filter(|found| !found.is_empty())
            .map(|found| {
                (
                    self.document.byte_to_char(found.start()),
                    self.document.byte_to_char(found.end()),
                )
            })
            .collect();
    }

    /// The replacement for the match at `[start, end)`: `$1`/`${name}` expand in regex mode.
    fn replacement_for(&self, regex: &regex::Regex, text: &str, start: usize) -> String {
        if !self.find.options.regex {
            return self.find.replacement.clone();
        }
        let byte = self.document.char_to_byte(start);
        regex.captures_at(text, byte).map_or_else(
            || self.find.replacement.clone(),
            |captures| {
                let mut expanded = String::new();
                captures.expand(&self.find.replacement, &mut expanded);
                expanded
            },
        )
    }

    /// Select the next match after the cursor.
    pub(crate) fn find_next(&mut self) {
        self.recompute_matches();
        if self.find.matches.is_empty() {
            return;
        }
        let found = self
            .find
            .matches
            .iter()
            .copied()
            .find(|(start, _)| *start >= self.cursor)
            .or_else(|| self.find.matches.first().copied());
        if let Some((start, end)) = found {
            self.select(start, end);
        }
    }

    /// Select the previous match before the cursor.
    pub(crate) fn find_previous(&mut self) {
        self.recompute_matches();
        if self.find.matches.is_empty() {
            return;
        }
        let found = self
            .find
            .matches
            .iter()
            .copied()
            .rev()
            .find(|(start, _)| *start < self.cursor)
            .or_else(|| self.find.matches.last().copied());
        if let Some((start, end)) = found {
            self.select(start, end);
        }
    }

    pub(crate) fn replace_current(&mut self) {
        self.recompute_matches();
        let Some((start, end)) = self
            .find
            .matches
            .iter()
            .copied()
            .find(|(start, end)| *start == self.anchor.min(self.cursor) && *end == self.anchor.max(self.cursor))
        else {
            self.find_next();
            return;
        };
        let replacement = match self.search_regex() {
            Some(regex) => self.replacement_for(&regex, &self.document.snapshot(), start),
            None => self.find.replacement.clone(),
        };
        self.document.replace_range(start, end, &replacement);
        self.recompute_matches();
        self.cursor = start + replacement.chars().count();
        self.anchor = self.cursor;
        // Select the next match so repeated Replace walks through the document.
        if !self.find.matches.is_empty() {
            self.find_next();
        }
    }

    pub(crate) fn replace_all(&mut self) {
        self.recompute_matches();
        if self.find.matches.is_empty() {
            return;
        }
        let Some(regex) = self.search_regex() else {
            return;
        };
        let text = self.document.snapshot();
        let edits: Vec<(usize, usize, String)> = self
            .find
            .matches
            .iter()
            .map(|(start, end)| (*start, *end, self.replacement_for(&regex, &text, *start)))
            .collect();
        self.document.replace_ranges(&edits);
        self.recompute_matches();
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use mdview_model::{Document, Encoding, Eol};

    use crate::Editor;

    fn editor(text: &str) -> Editor {
        Editor::new(Document::from_loaded(
            PathBuf::from("fixture.txt"),
            text.to_owned(),
            Eol::Lf,
            Encoding::Utf8,
            false,
        ))
    }

    #[test]
    fn finds_literal_matches_and_replaces_all() {
        let mut editor = editor("one two one\n");
        editor.find.open = true;
        editor.find.query = "one".to_owned();
        editor.recompute_matches();
        assert_eq!(editor.find.matches.len(), 2);
        editor.replace_all();
        assert_eq!(editor.document().snapshot(), " two \n");
    }

    #[test]
    fn finds_regex_and_case_insensitive() {
        let mut editor = editor("Item 12 and item 34\n");
        editor.find.open = true;
        editor.find.query = r"item \d+".to_owned();
        editor.find.options.regex = true;
        editor.find.options.case_sensitive = false;
        editor.recompute_matches();
        assert_eq!(editor.find.matches.len(), 2);
        editor.find_next();
        assert_eq!(editor.document().slice(editor.anchor, editor.cursor), "Item 12");
    }
}

#[cfg(test)]
mod transaction_tests {
    use std::path::PathBuf;

    use mdview_model::{Document, Encoding, Eol};

    use crate::Editor;

    #[test]
    fn replace_all_is_one_undo_transaction() {
        let mut editor = Editor::new(Document::from_loaded(
            PathBuf::from("fixture.txt"),
            "one two one\n".to_owned(),
            Eol::Lf,
            Encoding::Utf8,
            false,
        ));
        editor.find.open = true;
        editor.find.query = "one".to_owned();
        editor.recompute_matches();
        editor.replace_all();
        assert_eq!(editor.document().snapshot(), " two \n");
        assert!(editor.document_mut().undo());
        assert_eq!(editor.document().snapshot(), "one two one\n");
    }
}
