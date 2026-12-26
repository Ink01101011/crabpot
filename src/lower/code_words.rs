//! The code of a module, read by the word: what a question about one name asks of the text is answered from the places of
//! that name, not by a walk of the whole text for each name.

use super::dead_zone::words_at;
use super::*;

/// One place of a word: where it starts and ends, and whether it is a member's name (`.w`).
pub(super) type Site = (usize, usize, bool);

/// The words of a text, by their spelling as JS reads it (`dead_zone::words_at`).
pub(super) struct CodeWords {
    /// The module's text with its comments blanked.
    text: String,
    sites: HashMap<String, Vec<Site>>,
    /// Every name `made` is true of somewhere.
    made: HashSet<String>,
}

impl CodeWords {
    fn of(text: String) -> Self {
        let mut sites: HashMap<String, Vec<Site>> = HashMap::new();
        for (at, end, word, member) in words_at(&text) {
            match sites.get_mut(&*word) {
                Some(found) => found.push((at, end, member)),
                None => drop(sites.insert(word.into_owned(), vec![(at, end, member)])),
            }
        }
        let mut names = HashSet::new();
        let mut at = 0;
        while let Some(start) = text[at..].find(in_name).map(|i| at + i) {
            at = start
                + text[start..]
                    .find(|c| !in_name(c))
                    .unwrap_or(text.len() - start);
            if made(&text, start, at) {
                names.insert(text[start..at].to_string());
            }
        }
        Self {
            text,
            sites,
            made: names,
        }
    }

    /// The code at `span`.
    pub(super) fn code(&self, span: Span) -> &str {
        &self.text[span.start as usize..span.end as usize]
    }

    /// The places of `word` in the code at `span`, counted from its start. `span` splits no word.
    pub(super) fn sites(&self, word: &str, span: Span) -> impl Iterator<Item = Site> {
        let (from, to) = (span.start as usize, span.end as usize);
        let all = self.sites.get(word).map_or(&[][..], Vec::as_slice);
        let first = all.partition_point(|s| s.0 < from);
        all[first..]
            .iter()
            .take_while(move |s| s.1 <= to)
            .map(move |&(at, end, member)| (at - from, end - from, member))
    }
}

impl Lowerer<'_> {
    /// 1-based line and column of a place of the module.
    pub(super) fn line_col(&self, at: u32) -> (usize, usize) {
        let lines = self.lines.get_or_init(|| crate::lines::Lines::of(self.src));
        lines.line_col(at)
    }

    pub(super) fn code_words(&self) -> &CodeWords {
        self.code_words
            .get_or_init(|| CodeWords::of(self.code_text(Span::new(0, self.src.len() as u32))))
    }

    /// J105-PM1 (object model 6.1): the module uses `name` as a constructor: `new name` or `name.prototype` stands in
    /// its code.
    pub(super) fn named_ctor(&self, name: &str) -> bool {
        let words = self.code_words();
        if name.chars().all(in_name) {
            words.made.contains(name)
        } else {
            // A letter no `char::is_alphanumeric` is (a combining mark).
            let sites = words.text.match_indices(name);
            sites
                .into_iter()
                .any(|(at, _)| made(&words.text, at, at + name.len()))
        }
    }
}

fn in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// The whole name at `at..end` of `code` stands behind `new` or before `.prototype`.
fn made(code: &str, at: usize, end: usize) -> bool {
    let (before, after) = (&code[..at], &code[end..]);
    if before.chars().next_back().is_some_and(in_name) || after.chars().next().is_some_and(in_name)
    {
        return false;
    }
    let is_new = before
        .trim_end()
        .strip_suffix("new")
        .is_some_and(|head| !head.chars().next_back().is_some_and(in_name));
    is_new || after.trim_start().starts_with(".prototype")
}
