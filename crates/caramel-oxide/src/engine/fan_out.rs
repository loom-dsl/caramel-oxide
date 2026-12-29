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

//! A `for_each` that runs: its elements one after the other, and the join that
//! follows the last one (srd023-the-run R6).

use std::fmt::Write as _;
use std::time::Duration;

use crate::model::Failure;

use super::json::{self, Value};
use super::log::Decided;
use super::program::{Each, ElementAction, RouteId, ToolId};

/// The field an element that is no object is bound under (R-MACH-016).
const VALUE: &str = "value";

/// A `for_each` between its first element and its join.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FanOut {
    pub(super) route: RouteId,
    /// The elements, each as the object it is bound as.
    items: Vec<Value>,
    /// How many have ended, and so the number of the one that runs.
    ended: usize,
    failed: usize,
    /// Whether an element has ended the loop, and no other follows it.
    stopped: bool,
    /// The ended elements, as the join's output holds them.
    results: String,
}

impl FanOut {
    pub(super) fn new(route: RouteId, items: &[Value]) -> Self {
        let items = items.iter().map(|item| match item {
            Value::Object(_) => item.clone(),
            other => Value::from_iter([(VALUE, other.clone())]),
        });
        Self {
            route,
            items: items.collect(),
            ended: 0,
            failed: 0,
            stopped: false,
            results: String::new(),
        }
    }

    /// Returns the next element and its number, or `None` when the join is
    /// next.
    pub(super) fn element(&self) -> Option<(usize, &Value)> {
        let item = self.items.get(self.ended)?;
        (!self.stopped).then_some((self.ended, item))
    }

    /// Takes the end of the element that ran. A signal in `continue_on` counts
    /// it as done and any other as failed; one in `abort_on` ends the loop, and
    /// under `fail_fast` each failure does (srd023-the-run R6.3).
    pub(super) fn end(
        &mut self,
        each: &Each,
        tool: &str,
        signal: &str,
        decided: &Decided,
        time: Duration,
    ) {
        let is = |signals: &[String]| signals.iter().any(|name| name == signal);
        let done = is(&each.continue_on);
        self.stopped = is(&each.abort_on) || !done && each.failure == Failure::FailFast;
        self.failed += usize::from(!done);
        let input = self.items.get(self.ended).map_or(String::new(), json::json);
        self.write(&input, tool, signal, decided, time);
        self.ended += 1;
    }

    /// Writes an ended element. A field with nothing in it is left out.
    fn write(&mut self, input: &str, tool: &str, signal: &str, decided: &Decided, time: Duration) {
        let text = json::text(&decided.output);
        let out = &mut self.results;
        // Writing to a String cannot fail, here and below.
        let _ = write!(
            out,
            r#"{}{{"index":{},"input":{input},"command_name":{},"result":{{"signal":{}"#,
            if self.ended == 0 { "" } else { "," },
            self.ended,
            json::quoted(tool),
            json::quoted(signal)
        );
        if !text.is_empty() {
            let _ = write!(out, r#","output":{}"#, json::quoted(&text));
        }
        // A child that failed has no `error` (srd023-the-run R6.5).
        if let (None, Some(error)) = (&decided.signal, &decided.error) {
            let _ = write!(out, r#","error":{}"#, json::quoted(error));
        }
        let _ = write!(
            out,
            r#","cost":{{"duration":{},"tokens_in":0,"tokens_out":0,"dollars":0}},"redaction_version":1,"redaction_status":"applied""#,
            time.as_nanos()
        );
        if decided.json {
            let _ = write!(out, r#","structured_output":{}"#, json::compact(&text));
        }
        out.push_str("}}");
    }

    /// Returns the join's signal and its output (srd023-the-run R6.4, R6.5).
    pub(super) fn join(&self, each: &Each) -> (String, String) {
        let (failed, succeeded) = (self.failed, self.ended - self.failed);
        let join = &each.join;
        let signal = if self.items.is_empty() {
            &join.empty
        } else if failed == 0 {
            &join.all_success
        } else if succeeded == 0 || self.stopped {
            &join.failed
        } else {
            join.partial.as_ref().unwrap_or(&join.failed)
        };
        let policy = match each.failure {
            Failure::FailFast => "fail_fast",
            Failure::CollectAll => "collect_all",
        };
        let results = &self.results;
        let output = format!(
            r#"{{"failed":{failed},"items":[{results}],"policy":"{policy}","succeeded":{succeeded}}}"#
        );
        (signal.clone(), output)
    }
}

impl ElementAction {
    /// Returns the tool every element runs, or `None` when the element names
    /// it.
    pub(super) fn only(&self) -> Option<ToolId> {
        match self {
            Self::Tool(tool) => Some(*tool),
            Self::Dispatch { .. } => None,
        }
    }

    /// Returns every tool that may run for an element.
    pub(super) fn tools(&self) -> Vec<ToolId> {
        match self {
            Self::Tool(tool) => vec![*tool],
            Self::Dispatch { actions, .. } => actions.values().copied().collect(),
        }
    }

    /// Returns the tool that runs for the element with the number `index`, or
    /// the reason there is none. The checker holds the element's type to the
    /// table, so only an element without the field has none.
    pub(super) fn tool(&self, index: usize, element: &Value) -> Result<ToolId, String> {
        let (field, actions) = match self {
            Self::Tool(tool) => return Ok(*tool),
            Self::Dispatch { field, actions } => (field, actions),
        };
        let Some(kind) = element.get(field).and_then(Value::as_str) else {
            return Err(format!(
                "for_each item {index}: dispatch field {field:?} is absent or not a string"
            ));
        };
        actions.get(kind).copied().ok_or_else(|| {
            format!("for_each item {index}: dispatch field {field:?} is {kind:?}, and no action is for it")
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::super::json::{self, Value};
    use super::super::log::Decided;
    use super::super::program::RouteId;
    use super::{ElementAction, FanOut, ToolId};

    /// Returns a loop over two elements.
    fn fan_out() -> FanOut {
        let items = json::parse(br#"[{"b": 1, "a": "<"}, "text"]"#).expect("an array");
        FanOut::new(RouteId::default(), items.as_array().expect("an array"))
    }

    #[test]
    fn an_element_that_is_no_object_is_one_with_a_value() {
        let mut fan_out = fan_out();
        let element = |fan_out: &FanOut| fan_out.element().map(|(i, item)| (i, json::json(item)));
        assert_eq!(
            element(&fan_out),
            Some((0, r#"{"a":"\u003c","b":1}"#.to_owned()))
        );
        fan_out.ended = 1;
        assert_eq!(
            element(&fan_out),
            Some((1, r#"{"value":"text"}"#.to_owned()))
        );
        fan_out.ended = 2;
        assert_eq!(element(&fan_out), None);
    }

    #[test]
    fn an_ended_element_holds_what_its_step_left() {
        let time = Duration::from_millis(2);
        for (decided, want) in [
            (Decided::raised("Done", "a\n"), r#""output":"a\n","#),
            (Decided::raised("Done", ""), ""),
            (
                Decided::failed("no".to_owned()),
                r#""output":"no","error":"no","#,
            ),
            (
                Decided::broken(Vec::new(), "gone".to_owned()),
                r#""error":"gone","#,
            ),
            (Decided::raised("Done", "").because("gone"), ""),
        ] {
            let mut fan_out = fan_out();
            fan_out.write("{}", "t", "Done", &decided, time);
            let want = format!(
                r#"{{"index":0,"input":{{}},"command_name":"t","result":{{"signal":"Done",{want}"cost":{{"duration":2000000,"tokens_in":0,"tokens_out":0,"dollars":0}},"redaction_version":1,"redaction_status":"applied"}}}}"#
            );
            assert_eq!(fan_out.results, want);
        }
        let mut fan_out = fan_out();
        let decided = Decided::json("Done", r#"{ "z": 1.50, "a": "x y" }"#);
        fan_out.write("{}", "t", "Done", &decided, time);
        let structured = r#","structured_output":{"z":1.50,"a":"x y"}}}"#;
        assert!(fan_out.results.ends_with(structured), "{}", fan_out.results);
    }

    #[test]
    fn an_element_without_a_kind_names_no_tool() {
        let action = ElementAction::Dispatch {
            field: "op".to_owned(),
            actions: [("x".to_owned(), ToolId::default())].into(),
        };
        let tool = |element: &str| {
            let element: Value = json::parse(element.as_bytes()).expect("an element");
            action.tool(1, &element).map(|_| ())
        };
        assert_eq!(tool(r#"{"op": "x"}"#), Ok(()));
        for (element, reason) in [
            (
                "{}",
                r#"for_each item 1: dispatch field "op" is absent or not a string"#,
            ),
            (
                r#"{"op": 1}"#,
                r#"for_each item 1: dispatch field "op" is absent or not a string"#,
            ),
            (
                r#"{"op": "y"}"#,
                r#"for_each item 1: dispatch field "op" is "y", and no action is for it"#,
            ),
        ] {
            assert_eq!(tool(element), Err(reason.to_owned()), "{element}");
        }
    }
}
