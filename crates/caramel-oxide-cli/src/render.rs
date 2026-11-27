// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A finding written for a reader, through miette, or for a program, as one
//! JSON object (srd018-the-verdict R3.1, R3.2). Neither form adds anything
//! the finding does not carry.

use std::error::Error;
use std::fmt;

use caramel_oxide::syntax::Position;
use caramel_oxide::{Finding, Step};
use miette::{
    Diagnostic, GraphicalReportHandler, GraphicalTheme, LabeledSpan, MietteError,
    MietteSpanContents, SourceCode, SourceSpan, SpanContents,
};
use serde::Serialize;

/// How a finding's text is themed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Theme {
    /// With colour, for a terminal.
    Colour,
    /// Plain, for a file or a pipe.
    Plain,
}

/// A finding as R3.2's JSON object, its fields in R3.2's order.
#[derive(Serialize)]
struct Record<'f> {
    statement: &'static str,
    file: &'f str,
    start: At,
    end: At,
    node: Vec<NodeStep<'f>>,
    message: &'f str,
}

/// A position as R3.2 writes it.
#[derive(Serialize)]
struct At {
    line: usize,
    column: usize,
}

/// A node path step: a keyname as a string, an index as an integer.
#[derive(Serialize)]
#[serde(untagged)]
enum NodeStep<'f> {
    Key(&'f str),
    Index(usize),
}

impl From<Position> for At {
    fn from(position: Position) -> Self {
        Self {
            line: position.line(),
            column: position.column(),
        }
    }
}

/// Returns the finding as one line of JSON, with no line feed.
///
/// # Errors
///
/// Returns `serde_json`'s error, which a record of strings and integers does
/// not meet.
pub(crate) fn json(finding: &Finding) -> serde_json::Result<String> {
    let node = finding
        .node()
        .steps()
        .iter()
        .map(|step| match step {
            Step::Key(key) => NodeStep::Key(key),
            Step::Index(index) => NodeStep::Index(*index),
        })
        .collect();
    serde_json::to_string(&Record {
        statement: finding.statement().id(),
        file: finding.file(),
        start: finding.span().start().into(),
        end: finding.span().end().into(),
        node,
        message: finding.message(),
    })
}

/// Returns the finding rendered through miette: its statement id, its file,
/// line, and column, its message, and the source lines of its span, the
/// underline labelled with its node path. With no `text` for its file, the
/// source lines are left out.
pub(crate) fn text(finding: &Finding, text: Option<&str>, theme: Theme) -> String {
    let theme = match theme {
        Theme::Colour => GraphicalTheme::unicode(),
        Theme::Plain => GraphicalTheme::unicode_nocolor(),
    };
    // The handler would head the snippet with its own line and column, which
    // count bytes; the finding's, which count Unicode scalar values, head it
    // instead, through the source's name.
    let handler = GraphicalReportHandler::new_themed(theme).without_primary_span_start();
    let start = finding.span().start();
    let source = text.map(|text| Source {
        name: format!("{}:{}:{}", finding.file(), start.line(), start.column()),
        text,
    });
    let report = Report { finding, source };
    let mut rendered = String::new();
    match handler.render_report(&mut rendered, &report) {
        Ok(()) => rendered,
        // A span the text cannot hold: the finding without its source lines.
        Err(fmt::Error) => format!(
            "{}\n",
            Report {
                finding,
                source: None
            }
            .located()
        ),
    }
}

/// One finding as a miette diagnostic.
#[derive(Debug)]
struct Report<'f> {
    finding: &'f Finding,
    source: Option<Source<'f>>,
}

impl Report<'_> {
    /// The finding's statement id, place, and message on one line.
    fn located(&self) -> String {
        let start = self.finding.span().start();
        format!(
            "{} {}:{}:{}: {}",
            self.finding.statement(),
            self.finding.file(),
            start.line(),
            start.column(),
            self.finding.message()
        )
    }
}

impl fmt::Display for Report<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.source.is_some() {
            f.write_str(self.finding.message())
        } else {
            f.write_str(&self.located())
        }
    }
}

impl Error for Report<'_> {}

impl Diagnostic for Report<'_> {
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(self.finding.statement()))
    }

    fn source_code(&self) -> Option<&dyn SourceCode> {
        self.source.as_ref().map(|source| source as &dyn SourceCode)
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        self.source.as_ref()?;
        let bytes = self.finding.span().bytes();
        let span = SourceSpan::from((bytes.start, bytes.end - bytes.start));
        let label = LabeledSpan::new_with_span(Some(self.finding.node().to_string()), span);
        Some(Box::new(std::iter::once(label)))
    }
}

/// A file's text, named by the finding's own file, line, and column.
#[derive(Debug)]
struct Source<'t> {
    name: String,
    text: &'t str,
}

impl SourceCode for Source<'_> {
    fn read_span<'a>(
        &'a self,
        span: &SourceSpan,
        context_lines_before: usize,
        context_lines_after: usize,
    ) -> Result<Box<dyn SpanContents<'a> + 'a>, MietteError> {
        let contents = self
            .text
            .read_span(span, context_lines_before, context_lines_after)?;
        Ok(Box::new(MietteSpanContents::new_named(
            self.name.clone(),
            contents.data(),
            *contents.span(),
            contents.line(),
            contents.column(),
            contents.line_count(),
        )))
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use caramel_oxide::check;
    use caramel_oxide::model::{Loading, Need};

    use super::*;

    /// A machine whose one transition, on line 9, leads to a state it does
    /// not declare.
    const MACHINE: &str = "kind: machine\nschema_version: 1\nname: m\ninitial_state: Idle\n\
                           terminal_states: [Done]\nstates: [Idle, {name: Done, run_status: succeeded}]\n\
                           signals: [{name: Seed}]\ntransitions:\n  - {state: Idle, signal: Seed, next: Gone}\n";

    /// Returns the R-MACH-011 finding of `MACHINE`.
    fn finding() -> Finding {
        let mut loading = Loading::new();
        loading.name_file("m.yaml");
        while let Some(need) = loading.next_need() {
            if let Need::Read(path) = need {
                loading.read(&path, Some(MACHINE));
            }
        }
        check::findings(&loading.finish())
            .into_iter()
            .find(|finding| finding.statement().id() == "R-MACH-011")
            .expect("the transition's next is found")
    }

    #[test]
    fn the_json_record_holds_the_fields_in_order() {
        let line = json(&finding()).expect("a record serializes");
        assert!(
            line.starts_with(r#"{"statement":"R-MACH-011","file":"m.yaml","start":{"line":9,"#),
            "{line}"
        );
        assert!(
            line.contains(r#""node":["transitions",0,"next"],"message":"#),
            "{line}"
        );
        assert!(!line.contains('\n'));
    }

    #[test]
    fn the_json_record_is_the_core_s_record_byte_for_byte() {
        // A state named with every control character, a quotation mark, a
        // reverse solidus, a solidus, DEL, and a letter beyond ASCII.
        let controls = (0..0x20_u8).fold(String::new(), |mut controls, byte| {
            // Writing to a String cannot fail.
            let _ = write!(controls, "\\x{byte:02x}");
            controls
        });
        let name = format!("{controls}\\\"\\\\/\\x7fé");
        let text = MACHINE.replace("next: Gone", &format!("next: \"{name}\""));
        let refusal = check::check_texts(&[("m.yaml", &text)]).expect_err("refused");
        let escaped = |finding: &Finding| finding.message().contains("\u{1f}\"\\/\u{7f}é");
        let reached = refusal.findings().iter().any(escaped);
        assert!(reached, "the name reaches a message");
        for finding in refusal.findings() {
            let line = json(finding).expect("a record serializes");
            assert_eq!(line, check::json_line(finding));
        }
    }

    #[test]
    fn the_text_names_the_statement_the_place_and_the_message() {
        let finding = &finding();
        let rendered = text(finding, Some(MACHINE), Theme::Plain);
        assert!(rendered.contains("R-MACH-011"), "{rendered}");
        assert!(rendered.contains("[m.yaml:9:"), "{rendered}");
        assert!(rendered.contains(finding.message()), "{rendered}");
        assert!(rendered.contains("next: Gone"), "{rendered}");
        let bare = text(finding, None, Theme::Plain);
        assert!(bare.contains("m.yaml:9:"), "{bare}");
    }
}
