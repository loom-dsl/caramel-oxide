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

//! A machine composed of two templates, which runs to each of its ends. The
//! first template is entered on the host's `Seed`, runs the action and the label
//! its arguments name, and leaves into a state of the second one, or into one of
//! the host's. The smoke test runs the same machine on wasm32.

use super::helpers::{Played, Scripted, exit, play, texts};

/// Returns the machine's run over a script.
fn desk(script: &[Scripted]) -> Played {
    let agent = texts(&[
        ("profile.yaml", include_str!("desk/profile.yaml")),
        ("selection.yaml", include_str!("desk/selection.yaml")),
        ("words.yaml", include_str!("desk/words.yaml")),
        ("types.yaml", include_str!("desk/types.yaml")),
        ("machine.yaml", include_str!("desk/machine.yaml")),
        ("inspect.yaml", include_str!("desk/inspect.yaml")),
        ("ship.yaml", include_str!("desk/ship.yaml")),
    ]);
    play(agent, Some("an order"), script)
}

/// The look at an order of a weight.
fn looked(weight: &str) -> Scripted {
    exit(
        "look",
        0,
        &format!(r#"{{"weight": {weight}, "to": "Ana"}}"#),
    )
}

#[test]
fn an_order_is_sent_by_both_templates() {
    let played = desk(&[looked("3.5"), exit("post", 0, "sent to Ana\n")]);
    assert_eq!(played.end(), "succeeded in Done after 3");
    assert_eq!(played.report(), "sent to Ana\n");
    insta::assert_snapshot!(played.record);
}

#[test]
fn a_damaged_order_leaves_the_first_template_for_the_host() {
    let played = desk(&[exit("look", 1, "it is wet\n")]);
    assert_eq!(played.end(), "failed in Returned after 1");
    assert_eq!(
        played.path(),
        ["Idle-Seed->CheckLooked", "CheckLooked-Damaged->Returned"]
    );
}

#[test]
fn a_heavy_order_leaves_the_second_template_for_the_host() {
    let played = desk(&[looked("20.5")]);
    assert_eq!(played.end(), "failed in Kept after 2");
}

#[test]
fn a_word_that_fails_ends_either_template_in_failed() {
    let played = desk(&[exit("look", 7, "no light\n")]);
    assert_eq!(played.end(), "failed in Failed after 1");
    let played = desk(&[looked("3"), exit("post", 7, "closed\n")]);
    assert_eq!(played.end(), "failed in Failed after 3");
    assert_eq!(played.notes(), ["post failed: closed"]);
}
