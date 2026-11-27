// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Source positions, and the conversion from the parser's character indices.

use std::ops::Range;

/// The characters that end a block scalar's span when they trail its content.
const TRAILING_SPACE: [char; 4] = [' ', '\t', '\r', '\n'];

/// The byte-order mark a YAML text may open with, which no column counts.
const BYTE_ORDER_MARK: char = '\u{feff}';

/// A point in a document's text.
///
/// The offset counts bytes from the start of the text. The line and the
/// column count from 1, and the column counts Unicode scalar values from the
/// start of its line (srd018-the-verdict R2.3). A line ends at a line feed, a
/// carriage return, or the two together, and a byte-order mark opening the
/// text takes no column. Positions order by offset, which is also line and
/// column order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    offset: usize,
    line: usize,
    column: usize,
}

/// The stretch of text a node or an event occupies.
///
/// The start is the position of the first character and the end the position
/// just after the last (R2.3), so a node written as no characters, such as a
/// value left empty, has a span whose start and end are the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    start: Position,
    end: Position,
}

/// Converts the character indices saphyr-parser reports into positions.
///
/// saphyr-parser counts its markers in characters; the tables here give each
/// character's byte offset and each line's first character, so a position is
/// two lookups rather than a scan of the text.
pub(super) struct Locator {
    /// The byte offset of each character, then the length of the text.
    bytes: Vec<usize>,
    /// The index of the first character of each line, in order.
    lines: Vec<usize>,
    /// One when the text opens with a byte-order mark, otherwise zero.
    mark: usize,
}

impl Position {
    /// The position of a text's first character.
    pub(crate) const ORIGIN: Self = Self {
        offset: 0,
        line: 1,
        column: 1,
    };

    /// Returns the offset in bytes from the start of the text.
    #[must_use]
    pub fn offset(self) -> usize {
        self.offset
    }

    /// Returns the line, counting from 1.
    #[must_use]
    pub fn line(self) -> usize {
        self.line
    }

    /// Returns the column, counting Unicode scalar values from 1.
    #[must_use]
    pub fn column(self) -> usize {
        self.column
    }
}

impl Span {
    /// Builds the span from `start` to `end`.
    pub(super) fn new(start: Position, end: Position) -> Self {
        Self { start, end }
    }

    /// Builds the span that starts and ends at `at`, covering no character.
    pub(crate) fn point(at: Position) -> Self {
        Self { start: at, end: at }
    }

    /// Returns the position of the first character.
    #[must_use]
    pub fn start(self) -> Position {
        self.start
    }

    /// Returns the position just after the last character.
    #[must_use]
    pub fn end(self) -> Position {
        self.end
    }

    /// Returns the span's byte range, for slicing the text it was parsed from.
    #[must_use]
    pub fn bytes(self) -> Range<usize> {
        self.start.offset..self.end.offset
    }
}

impl Locator {
    /// Builds the tables for `text`.
    pub(super) fn new(text: &str) -> Self {
        let mut bytes = Vec::with_capacity(text.len() + 1);
        let mut lines = vec![0];
        let mut chars = text.char_indices().enumerate().peekable();
        while let Some((index, (offset, c))) = chars.next() {
            bytes.push(offset);
            let follows_lf = matches!(chars.peek(), Some((_, (_, '\n'))));
            if c == '\n' || (c == '\r' && !follows_lf) {
                lines.push(index + 1);
            }
        }
        bytes.push(text.len());
        let mark = usize::from(text.starts_with(BYTE_ORDER_MARK));
        Self { bytes, lines, mark }
    }

    /// Returns the position of the character at `index`, or of the end of the
    /// text when `index` is past it.
    pub(super) fn position(&self, index: usize) -> Position {
        let index = index.min(self.bytes.len() - 1);
        let line = self.lines.partition_point(|&start| start <= index);
        let first = self.lines[line - 1];
        let skipped = if line == 1 { self.mark.min(index) } else { 0 };
        Position {
            offset: self.bytes[index],
            line,
            column: index - first - skipped + 1,
        }
    }

    /// Returns the span from the character at `start` to the one at `end`.
    pub(super) fn span(&self, start: usize, end: usize) -> Span {
        Span::new(self.position(start), self.position(end.max(start)))
    }

    /// Returns the text between the characters at `start` and `end`.
    pub(super) fn slice<'t>(&self, text: &'t str, start: usize, end: usize) -> &'t str {
        let (from, to) = (self.byte(start), self.byte(end.max(start)));
        text.get(from..to).unwrap_or_default()
    }

    /// Returns the index just after the last character before `end` that is
    /// not a space, a tab, or a line break, stopping at `start`.
    ///
    /// saphyr-parser ends a block scalar after the line breaks that follow its
    /// content; the node's last character is the last one written (R2.3).
    pub(super) fn trim_end(&self, text: &str, start: usize, end: usize) -> usize {
        let written = self.slice(text, start, end);
        let kept = written.trim_end_matches(TRAILING_SPACE).len();
        // Every trimmed character is one ASCII byte, so bytes and characters agree.
        end - (written.len() - kept)
    }

    fn byte(&self, index: usize) -> usize {
        self.bytes[index.min(self.bytes.len() - 1)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_count_lines_and_columns_from_one() {
        struct Case {
            name: &'static str,
            text: &'static str,
            index: usize,
            want: (usize, usize, usize),
        }
        let cases = [
            Case {
                name: "first character",
                text: "ab",
                index: 0,
                want: (0, 1, 1),
            },
            Case {
                name: "after a line feed",
                text: "a\nb",
                index: 2,
                want: (2, 2, 1),
            },
            Case {
                name: "after CR LF",
                text: "a\r\nb",
                index: 3,
                want: (3, 2, 1),
            },
            Case {
                name: "after a lone CR",
                text: "a\rb",
                index: 2,
                want: (2, 2, 1),
            },
            Case {
                name: "columns count scalar values",
                text: "é: ü",
                index: 3,
                want: (4, 1, 4),
            },
            Case {
                name: "a byte-order mark takes no column",
                text: "\u{feff}a",
                index: 1,
                want: (3, 1, 1),
            },
            Case {
                name: "past the end clamps to the end",
                text: "ab",
                index: 9,
                want: (2, 1, 3),
            },
        ];
        for case in cases {
            let at = Locator::new(case.text).position(case.index);
            assert_eq!(
                (at.offset(), at.line(), at.column()),
                case.want,
                "case: {}",
                case.name
            );
        }
    }

    #[test]
    fn trim_end_stops_at_the_last_written_character() {
        let text = "|\n  line\n\n";
        let locator = Locator::new(text);
        assert_eq!(locator.trim_end(text, 0, text.chars().count()), 8);
        assert_eq!(
            locator.trim_end("|\n", 0, 2),
            1,
            "an empty block keeps its indicator"
        );
    }
}
