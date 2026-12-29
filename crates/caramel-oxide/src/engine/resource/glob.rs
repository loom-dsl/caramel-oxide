// Copyright (C) 2026 Petar Djukic
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3 of the License.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

//! The patterns of `include` and `category_rules` (srd024-the-tool-kinds
//! R12.4).
//!
//! A pattern matches a whole path, with case. It is cut at its slashes, and so
//! is the path. A part `**` is any number of the path's parts, none among them.
//! In another part `*` is any characters, `?` one, `[...]` one of a set, with
//! ranges `a-z` and `^` after the `[` for one not in the set, and `\` takes the
//! character after it as itself. That is Go's grammar of a pattern, with `**`
//! as usual globs have it. A name that begins with a dot is matched as others
//! are. A pattern that this grammar does not read, as one with a `[` that is
//! never closed, matches nothing.

use std::iter::Peekable;
use std::str::Chars;

/// A pattern, read from its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pattern {
    /// Its parts, or `None` for a pattern that matches nothing.
    parts: Option<Vec<Part>>,
}

/// A part of a pattern between two slashes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    /// `**`: any number of parts of the path.
    Any,
    /// A pattern of one part of the path.
    Name(Vec<Token>),
}

/// What one place of a part's pattern matches.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    /// `*`: any characters.
    Star,
    /// `?`: one character.
    One,
    /// `[...]`: one character of the set, or with `^` one not in it.
    Set {
        not: bool,
        ranges: Vec<(char, char)>,
    },
    /// The character itself.
    Char(char),
}

impl Pattern {
    /// Reads the pattern `text`.
    pub(super) fn new(text: &str) -> Self {
        let parts = text.split('/').map(|part| match part {
            "**" => Some(Part::Any),
            part => tokens(part).map(Part::Name),
        });
        Self {
            parts: parts.collect(),
        }
    }

    /// Whether the pattern matches the whole of `path`, a clean relative path.
    pub(super) fn matches(&self, path: &str) -> bool {
        let names: Vec<Vec<char>> = path.split('/').map(|name| name.chars().collect()).collect();
        self.parts.as_ref().is_some_and(|parts| fits(parts, &names))
    }
}

/// Whether `parts` match all of `names`.
fn fits(parts: &[Part], names: &[Vec<char>]) -> bool {
    match parts.split_first() {
        None => names.is_empty(),
        Some((Part::Any, rest)) => (0..=names.len()).any(|skipped| fits(rest, &names[skipped..])),
        Some((Part::Name(tokens), rest)) => names
            .split_first()
            .is_some_and(|(name, more)| takes(tokens, name) && fits(rest, more)),
    }
}

/// Whether `tokens` match all of `name`.
fn takes(tokens: &[Token], name: &[char]) -> bool {
    match tokens.split_first() {
        None => name.is_empty(),
        Some((Token::Star, rest)) => (0..=name.len()).any(|taken| takes(rest, &name[taken..])),
        Some((token, rest)) => name
            .split_first()
            .is_some_and(|(c, more)| token.takes(*c) && takes(rest, more)),
    }
}

impl Token {
    /// Whether the token matches the one character `c`.
    fn takes(&self, c: char) -> bool {
        match self {
            Self::Star | Self::One => true,
            Self::Char(own) => *own == c,
            Self::Set { not, ranges } => {
                ranges.iter().any(|(low, high)| (*low..=*high).contains(&c)) != *not
            }
        }
    }
}

/// Reads the pattern of one part of a path, or returns `None` for one that the
/// grammar does not read.
fn tokens(part: &str) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut chars = part.chars().peekable();
    while let Some(c) = chars.next() {
        tokens.push(match c {
            '*' if tokens.last() == Some(&Token::Star) => continue,
            '*' => Token::Star,
            '?' => Token::One,
            '\\' => Token::Char(chars.next()?),
            '[' => set(&mut chars)?,
            c => Token::Char(c),
        });
    }
    Some(tokens)
}

/// Reads a set after its `[`, to its `]`.
fn set(chars: &mut Peekable<Chars<'_>>) -> Option<Token> {
    let not = chars.next_if_eq(&'^').is_some();
    let mut ranges = Vec::new();
    loop {
        let low = match chars.next()? {
            ']' if !ranges.is_empty() => break,
            ']' | '-' => return None,
            '\\' => chars.next()?,
            c => c,
        };
        let high = if chars.next_if_eq(&'-').is_some() {
            match chars.next()? {
                ']' | '-' => return None,
                '\\' => chars.next()?,
                c => c,
            }
        } else {
            low
        };
        if high < low {
            return None;
        }
        ranges.push((low, high));
    }
    Some(Token::Set { not, ranges })
}

#[cfg(test)]
mod tests {
    use super::Pattern;

    /// The corpus of air-apparent's runs, and what each pattern matched there
    /// or matches here (srd024-the-tool-kinds R12.4).
    const PATHS: [&str; 4] = ["a.md", "sub/b.md", "sub/deep/c.md", ".hidden/h.md"];

    fn matched(pattern: &str) -> Vec<&'static str> {
        let pattern = Pattern::new(pattern);
        PATHS
            .into_iter()
            .filter(|path| pattern.matches(path))
            .collect()
    }

    #[test]
    fn a_pattern_matches_as_a_glob() {
        assert_eq!(matched("*.md"), ["a.md"]);
        assert_eq!(matched("**/*.md"), PATHS);
        assert_eq!(matched("**"), PATHS);
        assert_eq!(matched("sub/**"), ["sub/b.md", "sub/deep/c.md"]);
        assert_eq!(matched("sub/*.md"), ["sub/b.md"]);
        assert_eq!(matched("sub/**/*.md"), ["sub/b.md", "sub/deep/c.md"]);
        assert_eq!(matched("sub/**/b.md"), ["sub/b.md"]);
        assert_eq!(matched("**/b.md"), ["sub/b.md"]);
        assert_eq!(matched("*/*.md"), ["sub/b.md", ".hidden/h.md"]);
        assert_eq!(matched("[az].md"), ["a.md"]);
        assert_eq!(matched("[^b-z].md"), ["a.md"]);
        assert_eq!(matched("?.md"), ["a.md"]);
        assert!(matched("{a,Z}.md").is_empty());
        assert!(matched("*.MD").is_empty());
    }

    #[test]
    fn a_pattern_that_is_not_read_matches_nothing() {
        for pattern in ["[a.md", "[].md", "a\\", "[z-a].md", "**/[-a].md"] {
            assert!(matched(pattern).is_empty(), "{pattern}");
        }
        assert_eq!(matched("\\a.md"), ["a.md"]);
        assert_eq!(matched("[\\a].md"), ["a.md"]);
    }
}
