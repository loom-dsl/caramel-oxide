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

//! The list of agents, the verdicts taken on each, the rows of
//! eng08-the-gap-of-the-applications that a refusal falls under, and the
//! table and failures they make. No program runs here.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use anyhow::{Result, bail};

/// The rows that st046 built, under which no refusal of caramel-oxide may
/// fall. L2 is the applications' own clean form (writing-manager#171).
const BUILT: [&str; 4] = ["L1", "L3", "L4", "L5"];

/// A part of a refusal, and the row of eng08 that it falls under, the first
/// that matches. A quoted `${}` reference is only L1's when no other row
/// matches.
const ROWS: &[(&str, &str)] = &[
    ("lacks `name`", "L3"),
    ("run_status", "L4"),
    ("packages.yaml", "L5"),
    ("`packages` declares", "L5"),
    ("is not declared by the profile", "L5"),
    ("`tools` is a scalar", "L6"),
    ("is a type no unit this one reaches declares", "L7"),
    ("allow_public_listener", "L8"),
    ("\"auth.type\"", "C1"),
    ("\"params.body_source\"", "C2"),
    ("minimum", "C3"),
    ("maximum", "C3"),
    ("\"compensation\"", "C4"),
    ("lacks `base_url`", "C6"),
    ("$.path or $from(label).path selector", "P2"),
    ("\"llm_timeout\"", "M1"),
    ("\"user_prompt_from\"", "M2"),
    ("\"answer_only\"", "M2"),
    ("\"normalize_vector\"", "D1"),
    ("\"list_resource\"", "D2"),
    ("\"read_resource\"", "D3"),
    ("\"parse_structured\"", "D4"),
    ("rest_server_launch", "S1"),
    ("rest_server_stop", "S2"),
    ("rest_await_event", "S3"),
    // Last: a finding quotes a reference as it is written (srd023 R11.4).
    ("${", "L1"),
];

/// One agent of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Agent {
    pub(super) application: String,
    pub(super) profile: String,
    pub(super) core_root: String,
    /// `-`, or the story or part whose rows it waits for.
    pub(super) waits: String,
}

/// An engine's verdict on an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Verdict {
    Accepts,
    /// With its first refusal.
    Refuses(String),
}

/// A machine by the names of its states and of its transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Shape {
    pub(super) states: BTreeSet<String>,
    pub(super) transitions: BTreeSet<String>,
}

/// What the comparison found for one agent.
#[derive(Debug, Clone)]
pub(super) struct Measure {
    pub(super) agent: Agent,
    /// How many variables its files name.
    pub(super) variables: usize,
    /// Whether one of its files declares `kind: machine-profile` (L2).
    pub(super) deprecated: bool,
    /// Each engine's verdicts, with the variables unset and then made up.
    pub(super) own: [Verdict; 2],
    pub(super) air: [Verdict; 2],
    /// Whether the composed machines agree, when both engines accept.
    pub(super) machines: Option<bool>,
}

/// A cut copy and both engines' verdicts on it.
#[derive(Debug, Clone)]
pub(super) struct Cut {
    pub(super) what: String,
    pub(super) agent: String,
    pub(super) own: Verdict,
    pub(super) air: Verdict,
}

impl Shape {
    /// Names a transition.
    pub(super) fn transition(state: &str, signal: &str, next: &str) -> String {
        format!("{state} -{signal}-> {next}")
    }
}

impl Verdict {
    fn word(&self) -> &'static str {
        match self {
            Self::Accepts => "accepts",
            Self::Refuses(_) => "refuses",
        }
    }

    fn refusal(&self) -> Option<&str> {
        match self {
            Self::Accepts => None,
            Self::Refuses(refusal) => Some(refusal),
        }
    }
}

impl Agent {
    fn name(&self) -> String {
        format!("{} {}", self.application, self.profile)
    }
}

impl Measure {
    /// Whether both engines give the same verdict on the run `run`: 0 with
    /// the variables unset, 1 with them made up.
    fn same(&self, run: usize) -> bool {
        self.own[run].word() == self.air[run].word()
    }

    /// The row of eng08 that caramel-oxide's first refusal falls under.
    fn row(&self) -> Option<&'static str> {
        let refusal = self.own.iter().find_map(Verdict::refusal)?;
        Some(row(refusal, self.deprecated))
    }

    /// The agent's line as it is measured.
    pub(super) fn line(&self) -> String {
        format!(
            "{}: caramel-oxide {}/{}, air-apparent {}/{}",
            self.agent.name(),
            self.own[0].word(),
            self.own[1].word(),
            self.air[0].word(),
            self.air[1].word()
        )
    }
}

/// Reads the list of agents: one per line of four fields apart by tabs,
/// passing over blank lines and comments.
pub(super) fn agents(text: &str) -> Result<Vec<Agent>> {
    let mut agents = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let [application, profile, core_root, waits] = fields.as_slice() else {
            bail!("line {} of the list has no four fields", number + 1);
        };
        agents.push(Agent {
            application: (*application).to_owned(),
            profile: (*profile).to_owned(),
            core_root: (*core_root).to_owned(),
            waits: (*waits).to_owned(),
        });
    }
    Ok(agents)
}

/// Returns an engine's first refusal in its standard error: the first
/// finding, with its statement, or else the first line that says what is
/// wrong.
pub(super) fn first_refusal(stderr: &str) -> String {
    let mut statement = None;
    for line in stderr.lines().map(str::trim) {
        if line.starts_with("R-") && !line.contains(' ') {
            statement = Some(line);
        } else if let Some(message) = line.strip_prefix('×') {
            return match statement {
                Some(statement) => format!("{statement} {}", message.trim()),
                None => message.trim().to_owned(),
            };
        } else if let Some(error) = line.strip_prefix("Error:") {
            return error.trim().to_owned();
        }
    }
    let first = stderr.lines().map(str::trim).find(|line| !line.is_empty());
    first.unwrap_or("no word on standard error").to_owned()
}

/// Returns the row of eng08 that `refusal` falls under, `?` for none; a
/// profile of an agent whose files declare `kind: machine-profile` that is
/// no agent-profile is L2's.
pub(super) fn row(refusal: &str, deprecated: bool) -> &'static str {
    if deprecated && refusal.contains("is no agent-profile") {
        return "L2";
    }
    let found = ROWS.iter().find(|(part, _)| refusal.contains(part));
    found.map_or("?", |(_, row)| row)
}

/// Renders the table of the agents and of the cut copies.
pub(super) fn render(measures: &[Measure], cuts: &[Cut]) -> String {
    let mut out = String::from(
        "\n| agent | waits | variables | caramel-oxide | air-apparent | same | row | machine |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for measure in measures {
        let machine = match measure.machines {
            Some(true) => "same",
            Some(false) => "differs",
            None => "-",
        };
        let _ = writeln!(
            out,
            "| {} | {} | {} | {}, {} | {}, {} | {}, {} | {} | {} |",
            measure.agent.name(),
            measure.agent.waits,
            measure.variables,
            measure.own[0].word(),
            measure.own[1].word(),
            measure.air[0].word(),
            measure.air[1].word(),
            yes(measure.same(0)),
            yes(measure.same(1)),
            measure.row().unwrap_or("-"),
            machine
        );
    }
    out.push_str("\nFirst refusals:\n");
    for measure in measures {
        for (engine, verdicts) in [
            ("caramel-oxide", &measure.own),
            ("air-apparent", &measure.air),
        ] {
            for (run, verdict) in ["unset", "made up"].into_iter().zip(verdicts) {
                if let Some(refusal) = verdict.refusal() {
                    let _ = writeln!(
                        out,
                        "- {}, {engine}, {run}: {refusal}",
                        measure.agent.name()
                    );
                }
            }
        }
    }
    out.push_str("\n| cut copy | of | caramel-oxide | air-apparent | same |\n| --- | --- | --- | --- | --- |\n");
    let mut refusals = Vec::new();
    for cut in cuts {
        for (engine, verdict) in [("caramel-oxide", &cut.own), ("air-apparent", &cut.air)] {
            if let Some(refusal) = verdict.refusal() {
                refusals.push(format!("- {}, {engine}: {refusal}", cut.what));
            }
        }
        let same = cut.own.word() == cut.air.word();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            cut.what,
            cut.agent,
            cut.own.word(),
            cut.air.word(),
            yes(same)
        );
    }
    if !refusals.is_empty() {
        out.push_str("\nThe cut copies' first refusals:\n");
        for refusal in refusals {
            let _ = writeln!(out, "{refusal}");
        }
    }
    out
}

fn yes(same: bool) -> &'static str {
    if same { "yes" } else { "no" }
}

/// Returns what fails: an agent that waits for nothing and does not load the
/// same with its variables unset, a refusal of caramel-oxide under a built row, composed machines that
/// differ, and a cut copy that the engines judge apart.
pub(super) fn failures(measures: &[Measure], cuts: &[Cut]) -> Vec<String> {
    let mut failures = Vec::new();
    for measure in measures {
        let name = measure.agent.name();
        if measure.agent.waits == "-" && !measure.same(0) {
            failures.push(format!("{name}: the engines' verdicts differ"));
        }
        if let Some(row) = measure.row().filter(|row| BUILT.contains(row)) {
            failures.push(format!(
                "{name}: caramel-oxide refuses it under {row}, which is built"
            ));
        }
        if measure.machines == Some(false) {
            failures.push(format!("{name}: the composed machines differ"));
        }
    }
    for cut in cuts {
        if cut.own.word() != cut.air.word() {
            failures.push(format!(
                "{} of {}: the engines' verdicts differ",
                cut.what, cut.agent
            ));
        }
    }
    failures
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list of two agents, as `agents.tsv` writes it.
    const LIST: &str =
        "# a comment\n\nex\ta/profile.yaml\tcore\t-\nwm\tb/profile.yaml\tcore\tst047\n";

    fn measure(agent: &Agent, own: [Verdict; 2], air: [Verdict; 2], deprecated: bool) -> Measure {
        Measure {
            agent: agent.clone(),
            variables: 1,
            deprecated,
            own,
            air,
            machines: None,
        }
    }

    fn refuses(text: &str) -> Verdict {
        Verdict::Refuses(text.to_owned())
    }

    #[test]
    fn applications_table() {
        let agents = agents(LIST).expect("a list");
        assert_eq!(agents.len(), 2);
        assert_eq!(agents[1].waits, "st047");
        assert!(super::agents("a\tb\n").is_err(), "a line has four fields");
        let listed = super::agents(super::super::AGENTS).expect("the kept list");
        assert_eq!(listed.len(), 28, "the 28 agents");

        // Recorded standard errors of both engines.
        let finding = "  R-REST-001\n\n  × a client lacks `base_url`\n   ╭─[x.yaml:3:1]\n";
        assert_eq!(
            first_refusal(finding),
            "R-REST-001 a client lacks `base_url`"
        );
        let error = "Error: p.yaml is refused: tool chroma_add: an operation has an unknown field \"compensation\"\n";
        assert_eq!(row(&first_refusal(error), false), "C4");
        assert_eq!(row("p.yaml is no agent-profile", true), "L2");
        let timeout =
            "p.yaml is refused: tool invoke_llm: config field \"llm_timeout\" is none the tool has";
        assert_eq!(row(timeout, false), "M1");
        let builtin = "p.yaml is refused: tool parse_plan is a builtin \"parse_structured\", which the engine does not have";
        assert_eq!(row(builtin, false), "D4");
        assert_eq!(row("p.yaml is no agent-profile", false), "?");
        let package = "unresolved reference: p.yaml:7:10-7:36 /machine names the package pk, which no packages.yaml names";
        assert_eq!(row(package, false), "L5");
        assert_eq!(first_refusal("\n"), "no word on standard error");

        let same = measure(
            &agents[0],
            [Verdict::Accepts, Verdict::Accepts],
            [Verdict::Accepts, Verdict::Accepts],
            false,
        );
        let waiting = measure(
            &agents[1],
            [refuses(error.trim_start_matches("Error: ")), refuses("x")],
            [Verdict::Accepts, Verdict::Accepts],
            false,
        );
        let cut = Cut {
            what: "a template's state removed".into(),
            agent: "ex a/profile.yaml".into(),
            own: refuses("y"),
            air: refuses("z"),
        };
        let measures = [same.clone(), waiting];
        let table = render(&measures, std::slice::from_ref(&cut));
        assert!(table.contains(
            "| ex a/profile.yaml | - | 1 | accepts, accepts | accepts, accepts | yes, yes | - | - |"
        ));
        assert!(table.contains(
            "| wm b/profile.yaml | st047 | 1 | refuses, refuses | accepts, accepts | no, no | C4 | - |"
        ));
        assert!(table.contains("- wm b/profile.yaml, caramel-oxide, made up: x"));
        assert!(table.contains("- a template's state removed, air-apparent: z"));
        let address = "R-REST-002 the address `${HOST:-127.0.0.1}:1` is not loopback, and the server does not carry `allow_public_listener`";
        assert_eq!(row(address, false), "L8", "a quoted reference is L1's last");
        assert!(table.contains(
            "| a template's state removed | ex a/profile.yaml | refuses | refuses | yes |"
        ));
        assert_eq!(
            failures(&measures, &[cut]),
            [""; 0],
            "an agent that waits may differ"
        );

        let mut differs = measure(
            &agents[0],
            [refuses(package), Verdict::Accepts],
            [Verdict::Accepts, Verdict::Accepts],
            false,
        );
        let cut = Cut {
            own: Verdict::Accepts,
            ..Cut {
                what: "a broken flow sequence".into(),
                agent: "ex a/profile.yaml".into(),
                own: refuses("y"),
                air: refuses("z"),
            }
        };
        let mut machines = same;
        machines.machines = Some(false);
        differs.machines = None;
        assert_eq!(
            failures(&[differs, machines], &[cut]),
            [
                "ex a/profile.yaml: the engines' verdicts differ",
                "ex a/profile.yaml: caramel-oxide refuses it under L5, which is built",
                "ex a/profile.yaml: the composed machines differ",
                "a broken flow sequence of ex a/profile.yaml: the engines' verdicts differ",
            ]
        );
    }
}
