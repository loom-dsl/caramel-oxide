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

//! The type gate (decision 3, srd018-the-verdict R5.3): check consumes a
//! loaded set and returns either a [`Checked`] value of it or its refusal,
//! never both.

use crate::finding::Finding;
use crate::model::{DocumentSet, Reference, gather_texts};

/// A value the check component found clean: a set that loaded completely
/// and drew no finding.
///
/// Its one field is private and only [`check`] builds it, so no code outside
/// the check component holds a `Checked` value it did not earn (decision 3).
/// The engine's constructors will take nothing else.
///
/// The type parameter is the whole set, `Checked<DocumentSet>`, rather than
/// one machine: a machine's verdict depends on its closure, the profile that
/// selects it, the tools, types, and templates it reaches, and the
/// application it runs in, so the set is the smallest unit a clean verdict
/// covers. A [`Checked<Agent>`](super::Agent) and a `Checked<Machine>` are
/// parts of a checked set, taken from it without checking again.
///
/// Nothing outside check can build one:
///
/// ```compile_fail,E0451
/// use caramel_oxide::check::Checked;
/// use caramel_oxide::model::DocumentSet;
///
/// let forged = Checked { value: DocumentSet::default() };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked<T> {
    value: T,
}

impl<T> Checked<T> {
    /// Returns the checked value.
    #[must_use]
    pub fn get(&self) -> &T {
        &self.value
    }

    /// Returns the checked value, giving up its witness.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.value
    }

    /// Returns the part `read` takes of this value, under this value's
    /// verdict.
    pub(super) fn part<U>(&self, read: impl FnOnce(&T) -> U) -> Checked<U> {
        Checked {
            value: read(&self.value),
        }
    }
}

/// Why a set yields no [`Checked`] value: its findings, the references it
/// left unresolved, and the named paths that could not be read (R1.5). At
/// least one of the three is non-empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    findings: Vec<Finding>,
    unresolved: Vec<Reference>,
    unreadable: Vec<String>,
}

impl Refusal {
    /// Returns every finding of the set, in srd018-the-verdict R3.3's order.
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// Returns each reference whose document could not be read.
    #[must_use]
    pub fn unresolved(&self) -> &[Reference] {
        &self.unresolved
    }

    /// Returns each named path, file or directory, that could not be read.
    #[must_use]
    pub fn unreadable(&self) -> &[String] {
        &self.unreadable
    }
}

/// Checks `set`, returning it as a [`Checked`] value when it has no finding,
/// no unresolved reference, and no unreadable named path, and its
/// [`Refusal`] otherwise (srd018-the-verdict R5.3).
///
/// # Errors
///
/// Returns the refusal when the set draws any finding or did not load
/// completely.
pub fn check(set: DocumentSet) -> Result<Checked<DocumentSet>, Refusal> {
    let refusal = Refusal {
        findings: super::findings(&set),
        unresolved: set.unresolved().into_iter().cloned().collect(),
        unreadable: set
            .unreadable_entries()
            .into_iter()
            .map(str::to_owned)
            .collect(),
    };
    if refusal.findings.is_empty() && refusal.unresolved.is_empty() && refusal.unreadable.is_empty()
    {
        Ok(Checked { value: set })
    } else {
        Err(refusal)
    }
}

/// Checks the declaration set `files` make, each a path and its text, as
/// [`check`] does: every file is an entry, every reference is answered from
/// `files`, and one to a path `files` lacks is unresolved (st008 R1.3,
/// srd018-the-verdict R5.2). It reads nothing, so a wasm32 host calls it with
/// the texts it holds; a host that reads files as it goes drives
/// [`Loading`](crate::model::Loading) instead and passes the set to
/// [`check`].
///
/// # Errors
///
/// Returns the refusal when the set draws any finding or references a path
/// `files` lacks.
pub fn check_texts(files: &[(&str, &str)]) -> Result<Checked<DocumentSet>, Refusal> {
    check(gather_texts(files))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finding::Statement;
    use crate::model::{Loading, Need, gather};

    /// A machine that draws no finding: one signal takes `Idle` to `Done`.
    const MACHINE: &str = "kind: machine\nschema_version: 1\nname: m\ninitial_state: Idle\n\
                           terminal_states: [Done]\nstates: [Idle, {name: Done, run_status: succeeded}]\n\
                           signals: [{name: Seed}]\ntransitions:\n  - {state: Idle, signal: Seed, next: Done}\n";

    #[test]
    fn a_clean_set_yields_its_checked_value() {
        let set = gather("m.yaml", &[("m.yaml", MACHINE)]);
        let checked = check(set.clone()).expect("a clean set is checked");
        assert_eq!(checked.get(), &set);
        assert_eq!(checked.into_inner(), set);
    }

    #[test]
    fn a_set_with_a_finding_yields_its_findings_and_no_checked_value() {
        let text = MACHINE.replace("next: Done", "next: Gone");
        let refusal = check(gather("m.yaml", &[("m.yaml", &text)])).expect_err("refused");
        let statements: Vec<Statement> =
            refusal.findings().iter().map(Finding::statement).collect();
        assert!(statements.contains(&Statement::Mach011), "{statements:?}");
        assert!(refusal.unresolved().is_empty());
        assert!(refusal.unreadable().is_empty());
    }

    #[test]
    fn a_set_left_unresolved_yields_no_checked_value() {
        let mut loading = Loading::new();
        loading.name_file("m.yaml");
        let text = format!("{MACHINE}compose:\n  - {{template: t.yaml, as: T}}\n");
        while let Some(need) = loading.next_need() {
            match need {
                Need::Read(path) if path == "m.yaml" => loading.read(&path, Some(&text)),
                Need::Read(path) => loading.read(&path, None),
                Need::List(path) => loading.list(&path, None),
            }
        }
        let refusal = check(loading.finish()).expect_err("refused");
        assert!(refusal.findings().is_empty(), "{:?}", refusal.findings());
        assert_eq!(refusal.unresolved().len(), 1, "the include of t.yaml");
    }

    #[test]
    fn an_unreadable_entry_yields_no_checked_value() {
        let mut loading = Loading::new();
        loading.name_file("m.yaml");
        while let Some(need) = loading.next_need() {
            if let Need::Read(path) = need {
                loading.read(&path, None);
            }
        }
        let refusal = check(loading.finish()).expect_err("refused");
        assert_eq!(refusal.unreadable(), ["m.yaml".to_owned()]);
    }
}
