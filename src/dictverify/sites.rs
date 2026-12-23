//! J105-LMF3 (spec 5.4d): which site of the module a case is about, and the rows the compiler chose there.
//! An operand or a helper line of a case may choose the row under test too; it proves nothing of the case.

use std::collections::BTreeMap;

use super::{Body, Case};
use crate::dictionary::{Dictionary, Js, Meaning};

/// Where in its text a case writes the phrase it is about.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum About {
    /// The whole expression (a case of `receiver` and `args`, a generated one).
    Phrase(String),
    /// `"at"`: the site of a `program` that this text, found once in it, stands at.
    Text(String),
    /// A `program` without `"at"`: every site of the row's phrase.
    Every,
}

/// The rows chosen in one module, each with the byte offsets of its site.
pub(super) struct Chosen<'m> {
    /// The TypeScript that was compiled.
    pub text: &'m str,
    pub rows: Vec<((usize, usize), &'m str)>,
}

/// The rows chosen at one site.
type Ids<'m> = Vec<&'m str>;

impl<'m> Chosen<'m> {
    pub fn new(text: &'m str, modules: &'m [crate::Compiled]) -> Chosen<'m> {
        let rows = modules.iter().flat_map(|m| {
            let ids = m.selected_rows.iter().map(|(_, _, id)| id.as_str());
            m.selected_spans.iter().copied().zip(ids)
        });
        Chosen {
            text,
            rows: rows.collect(),
        }
    }

    /// The bytes of the lines `from..=to` (1-based) of the module.
    fn lines(&self, (from, to): (usize, usize)) -> (usize, usize) {
        let mut starts = vec![0];
        starts.extend(self.text.match_indices('\n').map(|(i, _)| i + 1));
        let end = starts.get(to).copied().unwrap_or(self.text.len());
        (starts[from - 1], end)
    }

    /// Every row chosen in the lines `lines`.
    pub fn within(&self, lines: (usize, usize)) -> Ids<'m> {
        let (from, to) = self.lines(lines);
        let inside = self
            .rows
            .iter()
            .filter(|((s, _), _)| (from..to).contains(s));
        inside.map(|(_, id)| *id).collect()
    }

    /// The rows chosen at each site `case`, on the lines `lines`, is about.
    pub fn at_case(
        &self,
        case: &Case,
        lines: (usize, usize),
        row: &Meaning,
        dictionary: &Dictionary,
    ) -> Result<Vec<Ids<'m>>, String> {
        let (from, to) = self.lines(lines);
        let chunk = &self.text[from..to];
        let starting = |at: std::ops::RangeInclusive<usize>| -> Ids<'m> {
            let here = self.rows.iter().filter(|((s, _), _)| at.contains(s));
            here.map(|(_, id)| *id).collect()
        };
        match &case.about {
            About::Phrase(phrase) => {
                let at = from
                    + chunk
                        .rfind(phrase.as_str())
                        .ok_or("the case is not compiled")?;
                // The tested value of `((x) ? true : false)` stands inside the parentheses.
                let inner = if row.js == Js::Op("truthy".to_string()) {
                    2
                } else {
                    0
                };
                Ok(vec![starting(at..=at + inner)])
            }
            About::Text(text) => {
                let mut found = chunk.match_indices(text.as_str());
                let (Some((at, _)), None) = (found.next(), found.next()) else {
                    return Err(format!("`at`: {text:?} is not written once in the program"));
                };
                Ok(vec![starting(from + at..=from + at)])
            }
            About::Every => {
                let phrase = |id: &str| {
                    let known = dictionary.rows_of(&row.js_text).any(|r| r.id == id);
                    known || id == row.id
                };
                let mut sites: BTreeMap<(usize, usize), Ids<'m>> = BTreeMap::new();
                for (span, id) in &self.rows {
                    if (from..to).contains(&span.0) && phrase(id) {
                        sites.entry(*span).or_default().push(id);
                    }
                }
                Ok(sites.into_values().collect())
            }
        }
    }

    /// Node's answer of `case` is the answer of the row's own phrase: the case is that expression, or a
    /// program whose last statement is `result = <phrase>;`, the phrase a site that chose `row`.
    pub fn answers_phrase(&self, case: &Case, lines: (usize, usize), row: &Meaning) -> bool {
        let Body::Program(program) = &case.body else {
            return true;
        };
        let Some((before, phrase)) = program.rsplit_once("result = ") else {
            return false;
        };
        let phrase = phrase.trim_end().trim_end_matches(';');
        if !matches!(before.trim_end().chars().last(), None | Some(';' | '}')) {
            return false;
        }
        let (from, to) = self.lines(lines);
        let written = format!("result = {phrase}");
        let Some(at) = self.text[from..to].rfind(&written) else {
            return false;
        };
        let end = from + at + written.len();
        let site = (end - phrase.len(), end);
        self.rows
            .iter()
            .any(|(span, id)| *span == site && *id == row.id)
    }
}
