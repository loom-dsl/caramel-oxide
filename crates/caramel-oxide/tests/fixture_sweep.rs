// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The fixture sweep over Loom 2.0.0's static statements, as
//! docs/specs/test-suites/test-rel99.0-fixture-sweep.md specifies it.
//!
//! The fixture set is every `assertion: fixture` entry of an active static
//! statement of the vendored v2.0/language.yaml. Each fixture is the one entry
//! of its own declaration set, gathered through the loading exchange with
//! every need answered from the vendored tree, and its verdict reads against
//! the findings that cite its owning statement (srd018-the-verdict R6.2): a
//! valid fixture passes with none, an invalid one with at least one.
//!
//! R-APP-011's fixtures are each the schema a channel names, not an
//! application naming it, so each is named as an entry standing where a
//! channel's schema goes, and its kind is held to that position.
//!
//! A statement the check component decides passes when every fixture it names
//! passes. A statement with no check would be pending, its invalid fixtures
//! the model's refusals decide passing through the model; every statement the
//! set names is decided, so a fixture left pending fails the sweep, as does
//! any fixture decided against its verdict.
//!
//! One test function per statement, named as the suite's case `test`, sweeps
//! that statement's fixtures; `fixture_sweep_summary` sweeps them all and
//! prints the counts by statement group. Run it with `-- --nocapture` to see
//! each fixture's line.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use caramel_oxide::check;
use caramel_oxide::model::{DocumentSet, Kind, Listed, Loading, Need};
use caramel_oxide::syntax::{self, Content, Node};
use caramel_oxide::{Finding, Statement};

/// The vendored v2.0/ directory every fixture path is relative to.
const SPEC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/loom-specification/v2.0");

/// The counts the suite states for the fixture set.
const STATEMENTS: usize = 51;
const FIXTURES: usize = 203;
const VALID: usize = 60;

/// The statements whose fixtures stand where a document of a kind goes,
/// rather than as entries any kind may fill: R-APP-011's are the schemas
/// channels name.
const POSITIONS: &[(&str, &[Kind])] = &[("R-APP-011", &[Kind::ChannelSchema])];

/// One fixture of the set.
struct Fixture {
    statement: String,
    path: String,
    valid: bool,
}

/// How one fixture came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Passed,
    Failed,
    Pending,
}

/// One fixture swept.
struct Swept {
    fixture: Fixture,
    /// Whether the set drew no finding citing the fixture's statement.
    accepted: bool,
    outcome: Outcome,
    /// How many findings cite other statements.
    other: usize,
    /// How many references reached files the fixture tree lacks.
    unresolved: usize,
}

/// Declares one test function per statement, as the suite names them.
macro_rules! sweeps {
    ($($test:ident => $id:literal,)*) => {
        $(
            #[test]
            fn $test() {
                assert_statement_sweeps($id);
            }
        )*

        /// Every statement a test function sweeps, in the suite's order.
        const SWEPT: &[&str] = &[$($id,)*];
    };
}

sweeps! {
    fixture_sweep_r_intro_001 => "R-INTRO-001",
    fixture_sweep_r_intro_003 => "R-INTRO-003",
    fixture_sweep_r_intro_005 => "R-INTRO-005",
    fixture_sweep_r_model_001 => "R-MODEL-001",
    fixture_sweep_r_app_001 => "R-APP-001",
    fixture_sweep_r_app_002 => "R-APP-002",
    fixture_sweep_r_app_003 => "R-APP-003",
    fixture_sweep_r_app_004 => "R-APP-004",
    fixture_sweep_r_app_005 => "R-APP-005",
    fixture_sweep_r_app_007 => "R-APP-007",
    fixture_sweep_r_app_008 => "R-APP-008",
    fixture_sweep_r_app_010 => "R-APP-010",
    fixture_sweep_r_app_011 => "R-APP-011",
    fixture_sweep_r_app_015 => "R-APP-015",
    fixture_sweep_r_app_016 => "R-APP-016",
    fixture_sweep_r_app_017 => "R-APP-017",
    fixture_sweep_r_prof_001 => "R-PROF-001",
    fixture_sweep_r_prof_005 => "R-PROF-005",
    fixture_sweep_r_mach_001 => "R-MACH-001",
    fixture_sweep_r_mach_004 => "R-MACH-004",
    fixture_sweep_r_mach_008 => "R-MACH-008",
    fixture_sweep_r_mach_011 => "R-MACH-011",
    fixture_sweep_r_mach_012 => "R-MACH-012",
    fixture_sweep_r_mach_013 => "R-MACH-013",
    fixture_sweep_r_mach_014 => "R-MACH-014",
    fixture_sweep_r_mach_015 => "R-MACH-015",
    fixture_sweep_r_mach_016 => "R-MACH-016",
    fixture_sweep_r_mach_018 => "R-MACH-018",
    fixture_sweep_r_mach_019 => "R-MACH-019",
    fixture_sweep_r_mach_020 => "R-MACH-020",
    fixture_sweep_r_mach_021 => "R-MACH-021",
    fixture_sweep_r_mach_022 => "R-MACH-022",
    fixture_sweep_r_mach_024 => "R-MACH-024",
    fixture_sweep_r_mach_025 => "R-MACH-025",
    fixture_sweep_r_tool_001 => "R-TOOL-001",
    fixture_sweep_r_tool_002 => "R-TOOL-002",
    fixture_sweep_r_tool_004 => "R-TOOL-004",
    fixture_sweep_r_tool_005 => "R-TOOL-005",
    fixture_sweep_r_tool_006 => "R-TOOL-006",
    fixture_sweep_r_prof_007 => "R-PROF-007",
    fixture_sweep_r_prof_008 => "R-PROF-008",
    fixture_sweep_r_tool_007 => "R-TOOL-007",
    fixture_sweep_r_tool_008 => "R-TOOL-008",
    fixture_sweep_r_tool_009 => "R-TOOL-009",
    fixture_sweep_r_tool_011 => "R-TOOL-011",
    fixture_sweep_r_rest_001 => "R-REST-001",
    fixture_sweep_r_rest_002 => "R-REST-002",
    fixture_sweep_r_model_007 => "R-MODEL-007",
    fixture_sweep_r_model_002 => "R-MODEL-002",
    fixture_sweep_r_model_004 => "R-MODEL-004",
    fixture_sweep_r_model_005 => "R-MODEL-005",
}

/// Sweeps the whole set, checks it against the suite's counts, and prints
/// the passed, failed, and pending counts by statement group.
#[test]
fn fixture_sweep_summary() {
    let fixtures = fixtures();
    assert_suite_counts(&fixtures);
    let swept: Vec<Swept> = fixtures.into_iter().map(sweep).collect();
    let mut groups: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    for fixture in &swept {
        let counts = groups.entry(group(&fixture.fixture.statement)).or_default();
        counts[outcome_index(fixture.outcome)] += 1;
    }
    let totals = groups.values().fold([0; 3], |sum, counts| {
        [sum[0] + counts[0], sum[1] + counts[1], sum[2] + counts[2]]
    });
    let by_group: Vec<String> = groups
        .iter()
        .map(|(group, [passed, failed, pending])| format!("{group} {passed}/{failed}/{pending}"))
        .collect();
    let decided: Vec<&str> = check::implemented().map(Statement::id).collect();
    println!(
        "fixture sweep: {FIXTURES} fixtures, {} passed, {} failed, {} pending \
         (passed/failed/pending by group: {}); statements decided: {}",
        totals[0],
        totals[1],
        totals[2],
        by_group.join(", "),
        decided.join(" ")
    );
    assert_eq!(totals[1], 0, "no fixture fails the sweep");
    assert_eq!(totals[2], 0, "no fixture is pending");
}

/// Holds the fixture set to the suite's counts, with a test function per
/// statement.
fn assert_suite_counts(fixtures: &[Fixture]) {
    assert_eq!(fixtures.len(), FIXTURES, "the suite's 203 fixtures");
    assert_eq!(
        fixtures.iter().filter(|fixture| fixture.valid).count(),
        VALID
    );
    let statements: Vec<&str> = ordered_statements(fixtures);
    assert_eq!(statements.len(), STATEMENTS, "the suite's 51 statements");
    let mut swept_order: Vec<&str> = SWEPT.to_vec();
    let mut statement_order = statements.clone();
    swept_order.sort_unstable();
    statement_order.sort_unstable();
    assert_eq!(
        swept_order, statement_order,
        "a test function per statement"
    );
}

/// Sweeps one statement's fixtures, printing each, and fails when any fails
/// or is pending.
fn assert_statement_sweeps(statement: &str) {
    let fixtures: Vec<Fixture> = fixtures()
        .into_iter()
        .filter(|fixture| fixture.statement == statement)
        .collect();
    assert!(!fixtures.is_empty(), "{statement} names fixtures");
    let decided = Statement::from_id(statement)
        .and_then(check::implementation)
        .is_some();
    let swept: Vec<Swept> = fixtures.into_iter().map(sweep).collect();
    for fixture in &swept {
        println!("{}", report(fixture));
    }
    let failed: Vec<String> = swept
        .iter()
        .filter(|fixture| fixture.outcome != Outcome::Passed)
        .map(report)
        .collect();
    assert!(
        failed.is_empty(),
        "{statement} fails the sweep:\n{}",
        failed.join("\n")
    );
    let verdict = if decided { "pass" } else { "pending" };
    println!("{statement}: {verdict}");
}

/// Gathers a fixture's set and reads its verdict against its statement.
fn sweep(fixture: Fixture) -> Swept {
    let position = POSITIONS
        .iter()
        .find(|(statement, _)| *statement == fixture.statement)
        .map(|(_, kinds)| *kinds);
    let set = gather(&fixture.path, position);
    let findings = check::findings(&set);
    let cites = |finding: &&Finding| finding.statement().id() == fixture.statement;
    let cited = findings.iter().filter(cites).count();
    let accepted = cited == 0;
    let decided = Statement::from_id(&fixture.statement)
        .and_then(check::implementation)
        .is_some();
    let outcome = match (decided, accepted == fixture.valid) {
        (true, true) => Outcome::Passed,
        (true, false) => Outcome::Failed,
        // No check yet: the model's refusal decides an invalid fixture, and
        // a refusal of a valid one is the model deciding it wrongly.
        (false, _) if !accepted && fixture.valid => Outcome::Failed,
        (false, _) if !accepted => Outcome::Passed,
        (false, _) => Outcome::Pending,
    };
    Swept {
        other: findings.len() - cited,
        unresolved: set.unresolved().len(),
        fixture,
        accepted,
        outcome,
    }
}

/// Runs the loading exchange for one entry file, named where a document of
/// one of `position`'s kinds goes when it is given, answering every need from
/// the vendored tree and nothing outside it.
fn gather(entry: &str, position: Option<&'static [Kind]>) -> DocumentSet {
    let mut loading = Loading::new();
    match position {
        Some(kinds) => loading.name_file_at(entry, kinds),
        None => loading.name_file(entry),
    }
    while let Some(need) = loading.next_need() {
        match need {
            Need::Read(path) => {
                let text = vendored(&path).and_then(|file| fs::read_to_string(file).ok());
                loading.read(&path, text.as_deref());
            }
            Need::List(path) => {
                let listing = vendored(&path).and_then(|directory| listing(&directory));
                loading.list(&path, listing.as_deref());
            }
        }
    }
    loading.finish()
}

/// Returns where a path the exchange asks for lies in the vendored tree, or
/// `None` for a path outside it, absolute or climbing above v2.0/.
fn vendored(path: &str) -> Option<std::path::PathBuf> {
    let outside = path.starts_with('/') || path.split('/').any(|step| step == "..");
    (!outside).then(|| Path::new(SPEC).join(path))
}

fn listing(directory: &Path) -> Option<Vec<Listed>> {
    let mut entries: Vec<Listed> = fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| Listed {
            name: entry.file_name().to_string_lossy().into_owned(),
            directory: entry.path().is_dir(),
        })
        .collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Some(entries)
}

/// Writes one fixture's line: its statement, path, expected and actual
/// verdict, and outcome.
fn report(swept: &Swept) -> String {
    let verdict = |valid: bool| if valid { "valid" } else { "invalid" };
    let outcome = match swept.outcome {
        Outcome::Passed => "passed",
        Outcome::Failed => "FAILED",
        Outcome::Pending => "pending",
    };
    format!(
        "{} {}: expected {}, found {}, {outcome} ({} other findings, {} unresolved)",
        swept.fixture.statement,
        swept.fixture.path,
        verdict(swept.fixture.valid),
        verdict(swept.accepted),
        swept.other,
        swept.unresolved
    )
}

/// Reads the fixture set from the vendored language.yaml: every fixture entry
/// of an active statement whose target is specification or processor.
fn fixtures() -> Vec<Fixture> {
    let text = fs::read_to_string(Path::new(SPEC).join("language.yaml")).expect("language.yaml");
    let tree = syntax::parse(&text).expect("language.yaml is YAML");
    let root = tree.root().expect("language.yaml holds a document");
    let mut fixtures = Vec::new();
    for statement in items(entry(root, "statements").expect("language.yaml lists statements")) {
        let target = entry(statement, "target").and_then(scalar);
        let active = entry(statement, "status").is_none();
        if !active || !matches!(target, Some("specification" | "processor")) {
            continue;
        }
        let id = entry(statement, "id")
            .and_then(scalar)
            .expect("a statement has an id");
        for evidence in entry(statement, "acceptance")
            .map(items)
            .unwrap_or_default()
        {
            if entry(evidence, "assertion").and_then(scalar) != Some("fixture") {
                continue;
            }
            let path = entry(evidence, "path")
                .and_then(scalar)
                .expect("a fixture has a path");
            let valid = entry(evidence, "verdict").and_then(scalar) == Some("valid");
            fixtures.push(Fixture {
                statement: id.to_owned(),
                path: path.to_owned(),
                valid,
            });
        }
    }
    fixtures
}

/// Returns the statements that name fixtures, in language.yaml's order.
fn ordered_statements(fixtures: &[Fixture]) -> Vec<&str> {
    let mut statements: Vec<&str> = Vec::new();
    for fixture in fixtures {
        if !statements.contains(&fixture.statement.as_str()) {
            statements.push(&fixture.statement);
        }
    }
    statements
}

/// Names a statement's group: the family between `R-` and its number.
fn group(statement: &str) -> &str {
    statement.split('-').nth(1).unwrap_or(statement)
}

fn outcome_index(outcome: Outcome) -> usize {
    match outcome {
        Outcome::Passed => 0,
        Outcome::Failed => 1,
        Outcome::Pending => 2,
    }
}

fn entry<'n>(node: &'n Node, key: &str) -> Option<&'n Node> {
    let Content::Mapping(entries) = node.content() else {
        return None;
    };
    entries
        .iter()
        .find(|entry| scalar(entry.key()) == Some(key))
        .map(|entry| entry.value())
}

fn items(node: &Node) -> &[Node] {
    match node.content() {
        Content::Sequence(items) => items,
        _ => &[],
    }
}

fn scalar(node: &Node) -> Option<&str> {
    match node.content() {
        Content::Scalar(scalar) => Some(scalar.text()),
        _ => None,
    }
}
