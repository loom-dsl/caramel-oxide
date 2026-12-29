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

//! A finding written for a reader, through miette (srd018-the-verdict
//! R3.1). The JSON object a program reads (R3.2) is the core's
//! [`caramel_oxide::check::json_line`]. Neither form adds anything the
//! finding does not carry.

use std::error::Error;
use std::fmt;

use caramel_oxide::Finding;
use miette::{
    Diagnostic, GraphicalReportHandler, GraphicalTheme, LabeledSpan, MietteError,
    MietteSpanContents, SourceCode, SourceSpan, SpanContents,
};

/// How a finding's text is themed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Theme {
    /// With colour, for a terminal.
    Colour,
    /// Plain, for a file or a pipe.
    Plain,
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
