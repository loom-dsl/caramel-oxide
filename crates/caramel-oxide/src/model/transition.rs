// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A machine's transitions, with their fan-outs and expectations: the shape
//! of R-MACH-011, R-MACH-016, R-MACH-018, R-MACH-020, and R-MACH-021.
//!
//! Left to check, because each relates one name to another the machine or
//! its closure declares: R-MACH-011 (declared states and signals, one
//! transition per state and signal, an actionless transition into a terminal
//! state), R-MACH-016 (join signals declared and routed), R-MACH-018 (the
//! element type's enum against `actions`, selected tools, routed signals),
//! R-MACH-019, R-MACH-020 (precedence kinds among `actions`, `refused`
//! declared and routed), R-MACH-021 (field paths and enum values against the
//! output type), R-MACH-022, and R-MACH-024.

use crate::finding::{NodePath, Statement};
use crate::syntax::{Content, Node};

use super::located::{Located, Value};
use super::parameter::{filled, is_open};
use super::read::{Fields, Reader, plain};

/// What a transition's `action` writes to let the model choose the tool.
const CHOSEN_TOOL: &str = "$tool";

/// The keynames a transition is read for; every other is kept as written.
const KEYS: [&str; 9] = [
    "state",
    "signal",
    "next",
    "action",
    "label",
    "summary",
    "report_output",
    "for_each",
    "expect",
];

/// How a selector opens.
const SELECTOR: &str = "$from(";

/// The words a fan-out's `mode` takes (R-MACH-016).
const MODES: [(&str, Mode); 2] = [
    ("sequential", Mode::Sequential),
    ("parallel", Mode::Parallel),
];

/// The words a fan-out's `failure` takes (R-MACH-016).
const FAILURES: [(&str, Failure); 2] = [
    ("fail_fast", Failure::FailFast),
    ("collect_all", Failure::CollectAll),
];

/// The keywords a refinement may use: the declaration type subset without
/// references or unions, and the bounds (R-MACH-021).
const REFINEMENT_KEYWORDS: [&str; 10] = [
    "type",
    "properties",
    "required",
    "items",
    "description",
    "enum",
    "min_items",
    "max_items",
    "min",
    "max",
];

/// The JSON types a refinement's `type` names.
const JSON_TYPES: [(&str, ()); 6] = [
    ("object", ()),
    ("array", ()),
    ("string", ()),
    ("number", ()),
    ("integer", ()),
    ("boolean", ()),
];

/// One transition (R-MACH-011).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// The state the transition leaves.
    pub state: Located<String>,
    /// The signal it leaves on.
    pub signal: Located<String>,
    /// The state it moves to.
    pub next: Located<String>,
    /// What it runs, if anything.
    pub action: Option<Located<Action>>,
    /// The address its step publishes its output under.
    pub label: Option<Located<String>>,
    /// Whether its action's output becomes the run's summary.
    pub summary: Option<Located<bool>>,
    /// What of its action's output the run reports, as written.
    pub report_output: Option<Located<Value>>,
    /// The fan-out it runs in place of one action.
    pub for_each: Option<Located<ForEach>>,
    /// What its result is held to beyond its type.
    pub expect: Option<Located<Expect>>,
    /// Every other keyname the transition carries, such as `metric_labels`,
    /// as written.
    pub other: Vec<(Located<String>, Located<Value>)>,
}

/// What a transition runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// The tool it names; a template's `$param` reference stays as written.
    Tool(String),
    /// `$tool`: the tool the model chooses (R-MACH-010).
    Chosen,
}

/// A selector, `$from(label).path` or `$from(label:Signal).path` (R-MACH-009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    /// The label of the step it reads.
    pub label: String,
    /// The signal it narrows the read to.
    pub signal: Option<String>,
    /// The field path into that step's output.
    pub path: Vec<String>,
}

/// A transition's fan-out (R-MACH-016).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForEach {
    /// The prior step's array the fan-out runs over.
    pub items: Option<Located<Selector>>,
    /// The name each element is bound to, written under `as`.
    pub binding: Option<Located<String>>,
    /// The part of the bound element each step takes as its input body.
    pub body: Option<Located<Selector>>,
    /// Sequential or parallel; sequential when absent.
    pub mode: Option<Located<Mode>>,
    /// How many elements run at once in parallel mode.
    pub max_concurrency: Option<Located<u64>>,
    /// How an element's failure is handled; `fail_fast` when absent.
    pub failure: Option<Located<Failure>>,
    /// The signals that count an element as done.
    pub continue_on: Vec<Located<String>>,
    /// The signals that stop the fan-out.
    pub abort_on: Vec<Located<String>>,
    /// The signals that count an element as failed under `collect_all`.
    pub fail_on: Vec<Located<String>>,
    /// Where the fan-out joins.
    pub join: Option<Located<Join>>,
    /// The tool each element runs, by a field of the element (R-MACH-018).
    pub dispatch: Option<Located<Dispatch>>,
    /// The sequence contract over the dispatched kinds (R-MACH-020).
    pub order: Option<Located<Order>>,
}

/// A fan-out's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// One element at a time.
    Sequential,
    /// Up to `max_concurrency` elements at once.
    Parallel,
}

/// A fan-out's failure policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The first failure stops the fan-out.
    FailFast,
    /// Every element runs, and the join reports the outcomes.
    CollectAll,
}

/// Where a fan-out joins, and the signal each outcome raises there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Join {
    /// The state the join lands on.
    pub next: Option<Located<String>>,
    /// The label the join's step publishes.
    pub label: Option<Located<String>>,
    /// The signal raised when every element succeeds.
    pub all_success: Option<Located<String>>,
    /// The signal raised when the fan-out fails.
    pub failed: Option<Located<String>>,
    /// The signal raised when the array is empty.
    pub empty: Option<Located<String>>,
    /// The signal raised when some elements succeed, under `collect_all`.
    pub partial: Option<Located<String>>,
}

/// A fan-out's dispatch table (R-MACH-018).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispatch {
    /// The element field whose value selects the row.
    pub field: Option<Located<String>>,
    /// The rows, each a value of the field and the tool it runs.
    pub actions: Vec<DispatchRow>,
}

/// One row of a dispatch table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchRow {
    /// The field value that selects the row.
    pub kind: Located<String>,
    /// The tool the row runs.
    pub tool: Located<String>,
}

/// A fan-out's sequence contract over its kinds (R-MACH-020).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    /// The pairs of kinds whose elements keep their order.
    pub precedes: Vec<Located<Precedence>>,
    /// The signal raised for an array that breaks the contract.
    pub refused: Option<Located<String>>,
}

/// One pair of an order's `precedes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Precedence {
    /// The kind whose elements come first.
    pub before: Located<String>,
    /// The kind none of whose elements may come ahead of them.
    pub after: Located<String>,
}

/// A transition's expectation of its result (R-MACH-021).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expect {
    /// The body fields held, each to its refinement, written under `where`.
    pub conditions: Vec<Condition>,
    /// What a result outside them raises.
    pub otherwise: Option<Located<Otherwise>>,
}

/// One field of an expectation's `where`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    /// The body field the refinement holds.
    pub field: Located<String>,
    /// The refinement, as written: the declaration type subset with bounds.
    pub refinement: Located<Value>,
}

/// An expectation's `otherwise`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Otherwise {
    /// The signal raised in place of the tool's.
    pub signal: Option<Located<String>>,
    /// Whether the result is quarantined.
    pub quarantine: Option<Located<bool>>,
}

impl Selector {
    /// Parses a selector, or returns `None` when `text` is not one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let rest = text.strip_prefix(SELECTOR)?;
        let (inside, path) = rest.split_once(')')?;
        let (label, signal) = match inside.split_once(':') {
            Some((label, signal)) => (label, Some(signal)),
            None => (inside, None),
        };
        if !is_label(label) || signal.is_some_and(|signal| !is_label(signal)) {
            return None;
        }
        let path: Vec<String> = path
            .strip_prefix('.')?
            .split('.')
            .map(str::to_owned)
            .collect();
        if path.iter().any(String::is_empty) {
            return None;
        }
        Some(Self {
            label: label.to_owned(),
            signal: signal.map(str::to_owned),
            path,
        })
    }
}

/// Reads the machine's `transitions`, which are a sequence (R-MACH-001).
pub(super) fn transitions(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<Transition>> {
    let Some(field) = fields.get("transitions") else {
        return Vec::new();
    };
    let what = "`transitions`";
    let Some(items) = reader.items(field.value, &field.path, Statement::Mach001, what) else {
        return Vec::new();
    };
    let mut transitions = Vec::new();
    for (index, item) in items.iter().enumerate() {
        transitions.extend(transition(reader, item, &field.path.index(index)));
    }
    transitions
}

/// Reads `action`: a tool's name, or `$tool`.
pub(super) fn action_at(reader: &mut Reader, fields: &Fields<'_>) -> Option<Located<Action>> {
    let text = reader.text_at(fields, "action", Statement::Mach011)?;
    let action = if text.value == CHOSEN_TOOL {
        Action::Chosen
    } else {
        Action::Tool(text.value.clone())
    };
    Some(text.with(action))
}

/// Reads `label`, a non-empty address with no dot, parenthesis, or white
/// space (R-MACH-011). A template's label may reference a parameter
/// (R-MACH-008), which is judged where the template is composed; what stands
/// around the reference is judged here.
pub(super) fn label_at(reader: &mut Reader, fields: &Fields<'_>) -> Option<Located<String>> {
    let label = reader.text_at(fields, "label", Statement::Mach011)?;
    if !is_label(&filled(&label.value)) {
        let message = format!(
            "the label `{}` holds a dot, a parenthesis, or white space, so no selector can address it",
            label.value
        );
        reader.refuse_outright(Statement::Mach011, label.span, &label.node, message);
    }
    Some(label)
}

fn transition(reader: &mut Reader, node: &Node, path: &NodePath) -> Option<Located<Transition>> {
    const STATEMENT: Statement = Statement::Mach011;
    let entry = reader.fields(node, path, STATEMENT, "a transition")?;
    let state = reader.required_text(&entry, "state", STATEMENT, "a transition");
    let signal = reader.required_text(&entry, "signal", STATEMENT, "a transition");
    let next = reader.required_text(&entry, "next", STATEMENT, "a transition");
    refuse_without_action(reader, &entry);
    let transition = Transition {
        action: action_at(reader, &entry),
        label: label_at(reader, &entry),
        summary: reader.boolean_at(&entry, "summary", STATEMENT),
        report_output: entry.written_at("report_output"),
        for_each: for_each(reader, &entry),
        expect: expect(reader, &entry),
        other: entry.others(&KEYS),
        state: state?,
        signal: signal?,
        next: next?,
    };
    Some(reader.located(node, path, transition))
}

/// Refuses what reads an action's output on a transition that runs none:
/// `summary` and `report_output` (R-MACH-011), `expect` without a fan-out
/// either (R-MACH-021), and a fan-out routed by both or neither of `action`
/// and `dispatch` (R-MACH-018).
fn refuse_without_action(reader: &mut Reader, entry: &Fields<'_>) {
    let action = entry.has("action");
    if !action {
        for key in ["summary", "report_output"] {
            let why = "it reads an action's output, and the transition runs no `action`";
            reader.forbid(entry, key, Statement::Mach011, why);
        }
        if !entry.has("for_each") {
            let why = "an expectation holds an action's result, and the transition runs none";
            reader.forbid(entry, "expect", Statement::Mach021, why);
        }
    }
    let Some(field) = entry.get("for_each") else {
        return;
    };
    let dispatch = match field.value.content() {
        Content::Mapping(entries) => entries
            .iter()
            .any(|entry| super::read::key_text(entry.key()) == Some("dispatch")),
        _ => return,
    };
    if action == dispatch {
        let message = if action {
            "the fan-out is routed by both `action` and `dispatch`; exactly one routes it"
        } else {
            "the fan-out is routed by neither `action` nor `dispatch`; exactly one routes it"
        };
        let span = field.value.span();
        reader.refuse(Statement::Mach018, span, &field.path, message.to_owned());
    }
}

fn for_each(reader: &mut Reader, entry: &Fields<'_>) -> Option<Located<ForEach>> {
    const STATEMENT: Statement = Statement::Mach016;
    let field = entry.get("for_each")?;
    let each = reader.fields(field.value, &field.path, STATEMENT, "`for_each`")?;
    let binding = reader.text_at(&each, "as", STATEMENT);
    let mode = reader.pick_at(&each, "mode", STATEMENT, &MODES);
    let failure = reader.pick_at(&each, "failure", STATEMENT, &FAILURES);
    let collect_all = failure
        .as_ref()
        .is_some_and(|f| f.value == Failure::CollectAll);
    let items = reader
        .require(&each, "items", STATEMENT, "`for_each`")
        .and_then(|_| selector_at(reader, &each, "items", STATEMENT));
    let for_each = ForEach {
        items,
        body: body(reader, &each, binding.as_ref()),
        max_concurrency: concurrency(reader, &each, mode.as_ref()),
        continue_on: continue_on(reader, &each),
        abort_on: reader.texts_at(&each, "abort_on", STATEMENT),
        fail_on: fail_on(reader, &each, collect_all),
        join: join(reader, &each, collect_all),
        dispatch: dispatch(reader, &each),
        order: order(reader, &each),
        binding,
        mode,
        failure,
    };
    Some(field.located(for_each))
}

/// Reads a selector at `key`, refusing any other text.
fn selector_at(
    reader: &mut Reader,
    fields: &Fields<'_>,
    key: &str,
    statement: Statement,
) -> Option<Located<Selector>> {
    let text = reader.text_at(fields, key, statement)?;
    let Some(selector) = Selector::parse(&text.value) else {
        let message = format!(
            "`{key}` is `{}`, not a `$from(label).path` selector over a prior step's output",
            text.value
        );
        reader.refuse(statement, text.span, &text.node, message);
        return None;
    };
    Some(text.with(selector))
}

/// Reads `body`, a selector into the bound element (R-MACH-016).
fn body(
    reader: &mut Reader,
    each: &Fields<'_>,
    binding: Option<&Located<String>>,
) -> Option<Located<Selector>> {
    let body = selector_at(reader, each, "body", Statement::Mach016)?;
    let bound = binding.map(|binding| binding.value.as_str());
    let decided = !bound.is_some_and(is_open);
    if decided && bound != Some(body.value.label.as_str()) {
        let message = match bound {
            Some(bound) => format!(
                "`body` selects from `{}`, not from the bound element `{bound}`",
                body.value.label
            ),
            None => "`body` selects into the bound element, and the fan-out binds none under `as`"
                .to_owned(),
        };
        reader.refuse(Statement::Mach016, body.span, &body.node, message);
    }
    Some(body)
}

/// Reads `max_concurrency`, which parallel mode carries, positive, and
/// sequential mode does not (R-MACH-016).
fn concurrency(
    reader: &mut Reader,
    each: &Fields<'_>,
    mode: Option<&Located<Mode>>,
) -> Option<Located<u64>> {
    const STATEMENT: Statement = Statement::Mach016;
    let bound = reader.integer_at(each, "max_concurrency", STATEMENT);
    if reader.is_open_at(each, "mode") {
        return bound;
    }
    let parallel = mode.is_some_and(|mode| mode.value == Mode::Parallel);
    match (&bound, parallel) {
        (None, true) if !each.has("max_concurrency") => {
            let message = "a parallel fan-out lacks `max_concurrency`, so nothing bounds it";
            reader.refuse(STATEMENT, each.span(), &each.path, message.to_owned());
        }
        (Some(bound), true) if bound.value == 0 => {
            let message = "`max_concurrency` is 0, and a parallel fan-out's bound is positive";
            reader.refuse(STATEMENT, bound.span, &bound.node, message.to_owned());
        }
        (Some(bound), false) => {
            let message =
                "`max_concurrency` bounds parallel dispatch, and this fan-out is sequential";
            reader.refuse(STATEMENT, bound.span, &bound.node, message.to_owned());
        }
        _ => {}
    }
    bound
}

/// Reads `continue_on`, which names at least one signal (R-MACH-016).
fn continue_on(reader: &mut Reader, each: &Fields<'_>) -> Vec<Located<String>> {
    let signals = reader.texts_at(each, "continue_on", Statement::Mach016);
    if signals.is_empty() {
        let (span, path) = each
            .get("continue_on")
            .map_or((each.span(), each.path.clone()), |field| {
                (field.value.span(), field.path)
            });
        let message = "`continue_on` names no signal, so nothing counts an element as done";
        reader.refuse(Statement::Mach016, span, &path, message.to_owned());
    }
    signals
}

/// Reads `fail_on`, which appears only with `collect_all` (R-MACH-016).
fn fail_on(reader: &mut Reader, each: &Fields<'_>, collect_all: bool) -> Vec<Located<String>> {
    if !collect_all && !reader.is_open_at(each, "failure") {
        let why = "it appears only with `failure: collect_all`";
        reader.forbid(each, "fail_on", Statement::Mach016, why);
    }
    reader.texts_at(each, "fail_on", Statement::Mach016)
}

/// Reads `join`: its state, label, and outcome signals (R-MACH-016).
fn join(reader: &mut Reader, each: &Fields<'_>, collect_all: bool) -> Option<Located<Join>> {
    const STATEMENT: Statement = Statement::Mach016;
    let field = reader.require(each, "join", STATEMENT, "`for_each`")?;
    let join = reader.fields(field.value, &field.path, STATEMENT, "`join`")?;
    let next = reader.required_text(&join, "next", STATEMENT, "`join`");
    let label = reader.text_at(&join, "label", STATEMENT);
    let signals = reader
        .require(&join, "signals", STATEMENT, "`join`")
        .and_then(|field| reader.fields(field.value, &field.path, STATEMENT, "`signals`"));
    let mut outcome = |key: &str, required: bool| {
        let signals = signals.as_ref()?;
        if required {
            reader.required_text(signals, key, STATEMENT, "`join.signals`")
        } else {
            reader.text_at(signals, key, STATEMENT)
        }
    };
    let join = Join {
        all_success: outcome("all_success", true),
        failed: outcome("failed", true),
        empty: outcome("empty", true),
        partial: outcome("partial", collect_all),
        next,
        label,
    };
    Some(field.located(join))
}

/// Reads `dispatch`: the element field and the tool each of its values runs
/// (R-MACH-018).
fn dispatch(reader: &mut Reader, each: &Fields<'_>) -> Option<Located<Dispatch>> {
    const STATEMENT: Statement = Statement::Mach018;
    let field = each.get("dispatch")?;
    let table = reader.fields(field.value, &field.path, STATEMENT, "`dispatch`")?;
    let selector = reader.required_text(&table, "field", STATEMENT, "`dispatch`");
    let rows = reader
        .require(&table, "actions", STATEMENT, "`dispatch`")
        .and_then(|field| reader.fields(field.value, &field.path, STATEMENT, "`actions`"));
    let mut actions = Vec::new();
    for (kind, row) in rows.iter().flat_map(Fields::each) {
        let Some(kind) = kind else { continue };
        let what = format!("the tool `{kind}` runs");
        let Some(tool) = reader.text(row.value, &row.path, STATEMENT, &what) else {
            continue;
        };
        if tool.value == CHOSEN_TOOL {
            let message = format!("the row `{kind}` runs `$tool`; runtime data never names a tool");
            reader.refuse(STATEMENT, tool.span, &tool.node, message);
        }
        let kind = row.keyed(kind.to_owned());
        actions.push(DispatchRow { kind, tool });
    }
    let dispatch = Dispatch {
        field: selector,
        actions,
    };
    Some(field.located(dispatch))
}

/// Reads `order`, which only a dispatching fan-out carries (R-MACH-020).
fn order(reader: &mut Reader, each: &Fields<'_>) -> Option<Located<Order>> {
    const STATEMENT: Statement = Statement::Mach020;
    let field = each.get("order")?;
    if !each.has("dispatch") {
        let message =
            "`order` constrains the kinds `dispatch` routes, and the fan-out has no `dispatch`";
        reader.refuse(STATEMENT, field.key.span(), &field.path, message.to_owned());
    }
    let contract = reader.fields(field.value, &field.path, STATEMENT, "`order`")?;
    let refused = reader.required_text(&contract, "refused", STATEMENT, "`order`");
    let mut precedes = Vec::new();
    let pairs = contract.get("precedes");
    let items = pairs
        .as_ref()
        .and_then(|pairs| reader.items(pairs.value, &pairs.path, STATEMENT, "`precedes`"));
    for (index, item) in items.unwrap_or_default().iter().enumerate() {
        let path = pairs
            .as_ref()
            .map_or_else(NodePath::root, |pairs| pairs.path.index(index));
        let Some(pair) = reader.fields(item, &path, STATEMENT, "a precedence") else {
            continue;
        };
        let before = reader.required_text(&pair, "before", STATEMENT, "a precedence");
        let after = reader.required_text(&pair, "after", STATEMENT, "a precedence");
        if let (Some(before), Some(after)) = (before, after) {
            let precedence = Precedence { before, after };
            precedes.push(reader.located(item, &path, precedence));
        }
    }
    let order = Order { precedes, refused };
    Some(field.located(order))
}

/// Reads `expect`: its refinements under `where` and its `otherwise`
/// (R-MACH-021).
fn expect(reader: &mut Reader, entry: &Fields<'_>) -> Option<Located<Expect>> {
    const STATEMENT: Statement = Statement::Mach021;
    let field = entry.get("expect")?;
    let expect = reader.fields(field.value, &field.path, STATEMENT, "`expect`")?;
    let mut conditions = Vec::new();
    let held = reader
        .require(&expect, "where", STATEMENT, "`expect`")
        .and_then(|field| reader.fields(field.value, &field.path, STATEMENT, "`where`"));
    for (name, field) in held.iter().flat_map(Fields::each) {
        let Some(name) = name else { continue };
        refuse_selectors(reader, field.value, &field.path);
        refinement(reader, field.value, &field.path);
        let field_name = field.keyed(name.to_owned());
        let refinement = field.written();
        conditions.push(Condition {
            field: field_name,
            refinement,
        });
    }
    let otherwise = otherwise(reader, &expect);
    let expect = Expect {
        conditions,
        otherwise,
    };
    Some(field.located(expect))
}

fn otherwise(reader: &mut Reader, expect: &Fields<'_>) -> Option<Located<Otherwise>> {
    const STATEMENT: Statement = Statement::Mach021;
    let field = reader.require(expect, "otherwise", STATEMENT, "`expect`")?;
    let otherwise = reader.fields(field.value, &field.path, STATEMENT, "`otherwise`")?;
    let otherwise = Otherwise {
        signal: reader.required_text(&otherwise, "signal", STATEMENT, "`otherwise`"),
        quarantine: reader.boolean_at(&otherwise, "quarantine", STATEMENT),
    };
    Some(field.located(otherwise))
}

/// Refuses a refinement outside the declaration type subset, or one whose
/// lower bound lies above its upper bound (R-MACH-021).
fn refinement(reader: &mut Reader, node: &Node, path: &NodePath) {
    const STATEMENT: Statement = Statement::Mach021;
    let Some(fields) = reader.fields(node, path, STATEMENT, "a refinement") else {
        return;
    };
    reader.only(&fields, &REFINEMENT_KEYWORDS, STATEMENT, "a refinement");
    reader.pick_at(&fields, "type", STATEMENT, &JSON_TYPES);
    if let Some(field) = fields.get("enum") {
        reader.items(field.value, &field.path, STATEMENT, "`enum`");
    }
    reader.texts_at(&fields, "required", STATEMENT);
    if let Some(field) = fields.get("items") {
        refinement(reader, field.value, &field.path);
    }
    let properties = fields
        .get("properties")
        .and_then(|field| reader.fields(field.value, &field.path, STATEMENT, "`properties`"));
    for (_, property) in properties.iter().flat_map(Fields::each) {
        refinement(reader, property.value, &property.path);
    }
    let low = reader.integer_at(&fields, "min_items", STATEMENT);
    let high = reader.integer_at(&fields, "max_items", STATEMENT);
    let counts = (low.map(|low| low.value), high.map(|high| high.value));
    refuse_crossed_bounds(reader, &fields, counts, ("min_items", "max_items"));
    let bounds = (
        number_at(reader, &fields, "min"),
        number_at(reader, &fields, "max"),
    );
    refuse_crossed_bounds(reader, &fields, bounds, ("min", "max"));
}

fn number_at(reader: &mut Reader, fields: &Fields<'_>, key: &str) -> Option<f64> {
    let field = fields.get(key)?;
    let text = reader.text(
        field.value,
        &field.path,
        Statement::Mach021,
        &format!("`{key}`"),
    )?;
    let number = plain(field.value).and_then(|plain| plain.parse::<f64>().ok());
    if number.is_none() {
        let message = format!("`{key}` is `{}`, not a number", text.value);
        reader.refuse(Statement::Mach021, text.span, &text.node, message);
    }
    number
}

fn refuse_crossed_bounds<T: PartialOrd>(
    reader: &mut Reader,
    fields: &Fields<'_>,
    bounds: (Option<T>, Option<T>),
    keys: (&str, &str),
) {
    if let (Some(low), Some(high)) = bounds
        && low > high
    {
        let message = format!(
            "the lower bound `{}` lies above the upper bound `{}`",
            keys.0, keys.1
        );
        reader.refuse(Statement::Mach021, fields.span(), &fields.path, message);
    }
}

/// Refuses every selector in a refinement, which is static data (R-MACH-021).
fn refuse_selectors(reader: &mut Reader, node: &Node, path: &NodePath) {
    match node.content() {
        Content::Scalar(scalar) if scalar.text().contains(SELECTOR) => {
            let message = format!(
                "a refinement is static data, and `{}` is a selector",
                scalar.text()
            );
            reader.refuse(Statement::Mach021, node.span(), path, message);
        }
        Content::Sequence(items) => {
            for (index, item) in items.iter().enumerate() {
                refuse_selectors(reader, item, &path.index(index));
            }
        }
        Content::Mapping(entries) => {
            for entry in entries {
                let key = super::read::key_text(entry.key()).unwrap_or_default();
                refuse_selectors(reader, entry.value(), &path.key(key));
            }
        }
        Content::Scalar(_) | Content::Alias(_) => {}
    }
}

/// Reports whether `text` is a label: non-empty, with no dot, parenthesis,
/// or white space.
fn is_label(text: &str) -> bool {
    !text.is_empty()
        && !text
            .chars()
            .any(|c| c == '.' || c == '(' || c == ')' || c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::findings;
    use super::*;

    #[test]
    fn selectors_parse_their_label_signal_and_path() {
        let parsed = Selector::parse("$from(plan:Planned).body.steps").expect("a selector");
        assert_eq!(parsed.label, "plan");
        assert_eq!(parsed.signal.as_deref(), Some("Planned"));
        assert_eq!(parsed.path, ["body", "steps"]);
        for text in [
            "pods",
            "$from(plan)",
            "$from(a.b).x",
            "$from().x",
            "$from(a).x..y",
        ] {
            assert!(Selector::parse(text).is_none(), "refuses {text:?}");
        }
    }

    #[test]
    fn a_label_is_judged_as_far_as_its_parameters_leave_it_written() {
        let cases: [(&str, &[&str]); 4] = [
            ("gather", &[]),
            ("$param(p)-gather", &[]),
            (
                "\"$param(p) gather\"",
                &["R-MACH-011 11:55-11:73 /transitions/0/label"],
            ),
            (
                "$param(p).gather",
                &["R-MACH-011 11:55-11:71 /transitions/0/label"],
            ),
        ];
        for (label, want) in cases {
            let text = format!(
                "kind: machine\nschema_version: 1\nname: m\nparams: [{{name: p}}]\ninitial_state: A\n\
                 terminal_states: [B]\nstates: [A, {{name: B, run_status: succeeded}}]\nsignals: [S]\n\
                 budget: {{max_iterations: 1}}\ntransitions:\n  \
                 - {{state: A, signal: S, next: B, action: go, label: {label}}}\n"
            );
            assert_eq!(findings(&text), want, "case: {label}");
        }
    }
}
