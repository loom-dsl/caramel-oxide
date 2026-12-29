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

//! A script of results, and the run of an engine that takes its results from
//! one (ft002-the-scripted-run R1.2). `caramel run --help` describes the form.

use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use caramel_oxide::engine::exec::ExecEnd;
use caramel_oxide::engine::{Effect, Engine, Finished, Outcome, Request, Step};
use serde::Deserialize;
use serde_json::Value;

/// The results of a run's steps, in order.
pub(crate) struct Script {
    results: Vec<Scripted>,
}

/// One result, with the number of its line.
struct Scripted {
    line: usize,
    tool: String,
    end: End,
    output: Vec<u8>,
}

/// How a step ended.
enum End {
    /// Its program exited with a status, which the tool's declaration reads.
    Exit(i32),
    /// It raised a signal.
    Signal(String),
}

/// One line of a script, as it is written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    tool: String,
    exit: Option<i32>,
    signal: Option<String>,
    #[serde(default)]
    output: Value,
}

impl Script {
    /// Reads a script. A line without text is passed over.
    pub(crate) fn parse(text: &str) -> Result<Self> {
        let lines = text
            .lines()
            .enumerate()
            .map(|(index, line)| (index + 1, line));
        let results = lines
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(number, line)| Scripted::parse(number, line).context(format!("line {number}")))
            .collect::<Result<_>>()?;
        Ok(Self { results })
    }

    /// Runs `engine` to its end with the script's results. What the run says to
    /// its reader goes to `say` as it comes.
    ///
    /// # Errors
    ///
    /// Returns where the script and the run part: a result is of another step
    /// than the one the run waits for, or one is missing or left over. The
    /// engine then holds the run up to there.
    pub(crate) fn play(self, engine: &mut Engine, mut say: impl FnMut(String)) -> Result<Finished> {
        let mut results = self.results.into_iter();
        let mut said = 0;
        loop {
            let step = engine.next_step();
            for note in &engine.notes()[said..] {
                say(note.to_string());
            }
            said = engine.notes().len();
            let result = results.next();
            match (step, result) {
                (Step::Effect(effect), Some(result)) => result.give(engine, &effect)?,
                (Step::Effect(effect), None) => {
                    bail!(
                        "the results end, and the run waits for one of {}",
                        effect.tool
                    )
                }
                (Step::Finished(_), Some(Scripted { line, tool, .. })) => {
                    bail!("line {line}: the run has ended before this result of {tool}")
                }
                (Step::Finished(finished), None) => return Ok(finished),
            }
        }
    }
}

impl Scripted {
    fn parse(line: usize, text: &str) -> Result<Self> {
        let Line {
            tool,
            exit,
            signal,
            output,
        } = serde_json::from_str(text)?;
        let end = match (exit, signal) {
            (Some(status), None) => End::Exit(status),
            (None, Some(signal)) => End::Signal(signal),
            _ => bail!("a result has either `exit` or `signal`"),
        };
        let output = match output {
            Value::Null => Vec::new(),
            Value::String(text) => text.into_bytes(),
            value => value.to_string().into_bytes(),
        };
        Ok(Self {
            line,
            tool,
            end,
            output,
        })
    }

    /// Gives the result to the engine that waits for `effect`.
    fn give(self, engine: &mut Engine, effect: &Effect) -> Result<()> {
        let Self {
            line,
            tool,
            end,
            output,
        } = self;
        let waits = &effect.tool;
        ensure!(
            tool == *waits,
            "line {line}: the result is of {tool}, and the run waits for one of {waits}"
        );
        let outcome = match end {
            End::Signal(signal) => Outcome::Raised { signal, output },
            End::Exit(status) => {
                ensure!(
                    matches!(effect.request, Request::Exec(_)),
                    "line {line}: {tool} runs no program, so its result has a `signal`"
                );
                Outcome::Exec(ExecEnd::Exited { status, output })
            }
        };
        // No time passes in a script, so a join holds none.
        engine
            .resume(effect.id, outcome, Duration::ZERO)
            .with_context(|| format!("line {line}"))
    }
}

#[cfg(test)]
mod tests {
    use super::Script;

    /// Returns why a script is refused.
    fn refused(text: &str) -> String {
        match Script::parse(text) {
            Ok(_) => panic!("{text} is refused"),
            Err(error) => format!("{error:#}"),
        }
    }

    #[test]
    fn an_output_is_a_text_or_any_other_json_value() {
        let script = Script::parse(
            "{\"tool\": \"a\", \"exit\": 0}\n\n\
             {\"tool\": \"b\", \"exit\": 1, \"output\": \"two\\nlines\\n\"}\n\
             {\"tool\": \"c\", \"signal\": \"Read\", \"output\": {\"n\": [1, \"2\"]}}\n",
        );
        let results = script.expect("a script").results;
        let outputs: Vec<_> = results
            .iter()
            .map(|result| (result.line, String::from_utf8_lossy(&result.output)))
            .collect();
        assert_eq!(
            outputs,
            [
                (1, "".into()),
                (3, "two\nlines\n".into()),
                (4, r#"{"n":[1,"2"]}"#.into())
            ]
        );
    }

    #[test]
    fn a_result_is_refused_with_its_line() {
        assert_eq!(
            refused("\n{\"tool\": \"a\"}"),
            "line 2: a result has either `exit` or `signal`"
        );
        assert_eq!(
            refused(r#"{"tool": "a", "exit": 0, "signal": "Read"}"#),
            "line 1: a result has either `exit` or `signal`"
        );
        for (text, reason) in [
            (r#"{"exit": 0}"#, "missing field `tool`"),
            (r#"{"tool": "a", "exits": 0}"#, "unknown field `exits`"),
            ("tool: a", "expected ident"),
        ] {
            let refused = refused(text);
            assert!(refused.contains(reason), "{refused}");
        }
    }
}
