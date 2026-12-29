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

//! The check component's purity (st007-the-checker R1.1, srd018-the-verdict
//! R5.4): the same declaration set gives the same findings, however often it
//! is checked and in whatever order its documents arrived.

use std::fmt::Write as _;

use caramel_oxide::check::{self, Implementation, Index};
use caramel_oxide::model::{DocumentSet, Loading};
use caramel_oxide_test_support::loading::{Order, gather_in};
use proptest::prelude::*;

/// The most templates a generated set holds.
const TEMPLATES: usize = 5;

/// A generated machine's compose entry: the template it includes and the
/// parameters it binds, where index 3 binds a parameter no template declares.
type Entry = (usize, Vec<usize>);

/// A generated template: each parameter's whether it has a default, and the
/// templates it composes in turn.
#[derive(Debug, Clone)]
struct Template {
    defaults: Vec<bool>,
    compose: Vec<Entry>,
}

fn entry() -> impl Strategy<Value = Entry> {
    (0..TEMPLATES, proptest::collection::vec(0..4_usize, 0..=4))
}

fn template() -> impl Strategy<Value = Template> {
    (
        proptest::collection::vec(any::<bool>(), 0..=3),
        proptest::collection::vec(entry(), 0..=2),
    )
        .prop_map(|(defaults, compose)| Template { defaults, compose })
}

/// Writes a machine named `name` with `defaults` as its parameters and
/// `compose` as its entries.
fn machine(name: &str, defaults: &[bool], compose: &[Entry], count: usize) -> String {
    let mut text = format!("kind: machine\nschema_version: 1\nname: {name}\n");
    if !defaults.is_empty() {
        text.push_str("params:\n");
        for (index, default) in defaults.iter().enumerate() {
            let default = if *default { ", default: d" } else { "" };
            // Writing to a String cannot fail.
            let _ = writeln!(text, "  - {{name: p{index}, type: string{default}}}");
        }
    }
    if !compose.is_empty() {
        text.push_str("compose:\n");
    }
    for (template, bound) in compose {
        let mut names: Vec<String> = bound
            .iter()
            .map(|index| {
                if *index == 3 {
                    "z".to_owned()
                } else {
                    format!("p{index}")
                }
            })
            .collect();
        names.sort();
        names.dedup();
        let args: Vec<String> = names.iter().map(|name| format!("{name}: v")).collect();
        let template = template % count;
        let _ = writeln!(
            text,
            "  - {{template: t{template}.yaml, args: {{{}}}}}",
            args.join(", ")
        );
    }
    text
}

/// Gathers the set `host.yaml` reaches from `files`, answering the needs
/// outstanding at each round in the order given or reversed.
fn gather(files: &[(String, String)], reversed: bool) -> DocumentSet {
    let mut loading = Loading::new();
    loading.name_file("host.yaml");
    let order = if reversed {
        Order::Reversed
    } else {
        Order::Asked
    };
    gather_in(order, loading, files)
}

proptest! {
    #[test]
    fn the_same_set_gives_the_same_findings(
        templates in proptest::collection::vec(template(), 1..=TEMPLATES),
        host in proptest::collection::vec(entry(), 1..=3),
    ) {
        let count = templates.len();
        let mut files = vec![("host.yaml".to_owned(), machine("host", &[], &host, count))];
        for (index, template) in templates.iter().enumerate() {
            let text = machine(&format!("t{index}"), &template.defaults, &template.compose, count);
            files.push((format!("t{index}.yaml"), text));
        }
        let set = gather(&files, false);
        let findings = check::findings(&set);
        prop_assert_eq!(&findings, &check::findings(&set), "checked twice");
        prop_assert_eq!(&findings, &check::findings(&set.clone()), "checked over a copy");
        let reordered = gather(&files, true);
        prop_assert_eq!(&findings, &check::findings(&reordered), "documents in another order");
        let index = Index::new(&set);
        for statement in check::implemented() {
            if let Some(Implementation::Check(check)) = check::implementation(statement) {
                prop_assert_eq!(check(&index), check(&index), "{} checked twice", statement);
            }
        }
    }
}
