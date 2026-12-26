//! Where the lines of a source start: asked for many places of one text, each answer costs a search, not a walk from the
//! start of the text.

/// The line starts of one text.
pub struct Lines<'s> {
    source: &'s str,
    starts: Vec<usize>,
    /// Every character is one byte: a column is a difference.
    ascii: bool,
}

impl<'s> Lines<'s> {
    pub fn of(source: &'s str) -> Self {
        let ends = source.match_indices('\n').map(|(at, _)| at + 1);
        Self {
            source,
            starts: std::iter::once(0).chain(ends).collect(),
            ascii: source.is_ascii(),
        }
    }

    /// 1-based line and column (in characters) of a byte offset, as `line_col` counts them.
    pub fn line_col(&self, offset: u32) -> (usize, usize) {
        let offset = (offset as usize).min(self.source.len());
        let line = self.starts.partition_point(|start| *start <= offset);
        let start = self.starts[line - 1];
        let column = if self.ascii {
            offset - start
        } else {
            self.source[start..offset].chars().count()
        };
        (line, column + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::Lines;

    #[test]
    fn a_place_is_counted_as_from_the_start_of_the_text() {
        for source in ["", "\n", "a\nbc\n\nd", "é\r\n\u{1f600}x\nz"] {
            let lines = Lines::of(source);
            let places = (0..=source.len()).filter(|&i| source.is_char_boundary(i));
            for at in places.map(|i| i as u32) {
                assert_eq!(
                    lines.line_col(at),
                    crate::line_col(source, at),
                    "{source:?} {at}"
                );
            }
            let end = crate::line_col(source, u32::MAX);
            assert_eq!(lines.line_col(u32::MAX), end);
        }
    }
}
