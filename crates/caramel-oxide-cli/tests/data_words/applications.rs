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

//! The schemas of the applications' `parse_structured` tools, and their
//! patterns beside air-apparent's answers (srd024-the-tool-kinds R13.2).
//!
//! The test reads the tool declarations of the checkouts of loom-examples,
//! writing-manager, and cohere-demo-private beside caramel-oxide's, as the
//! loader maps them, with the stages of their pipelines, and holds each
//! schema to caramel-oxide's rules. It then
//! runs the profile of `structured/` with a schema that holds each item of a
//! list to one of their patterns, over texts with digits, letters, and space
//! of ASCII and of Unicode, on caramel-oxide and on air-apparent, and the two
//! say the same of each item. Without the checkouts it says so and checks
//! nothing; without air-apparent it checks the schemas alone.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use caramel_oxide::engine::json;
use caramel_oxide::engine::structured::ParseStructured;
use caramel_oxide::model::{self, Body, Located, ToolKind, Value};
use tempfile::TempDir;

use super::go_engine::go_engine;

const CARAMEL_OXIDE: &str = env!("CARGO_BIN_EXE_caramel-oxide");
const STRUCTURED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data_words/structured");
const CORE_ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../.sdlc-workflows/agent-core"
);
/// The directory that holds caramel-oxide's checkout and the applications'.
const CHECKOUTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
const APPLICATIONS: [&str; 3] = ["loom-examples", "writing-manager", "cohere-demo-private"];
/// How many `parse_structured` tools the applications declare
/// (eng08-the-gap-of-the-applications, row D4).
const TOOLS: usize = 34;

/// The texts each pattern is held to.
const TEXTS: [&str; 22] = [
    "",
    "abc",
    "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    "0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF",
    "٠١٢٣٤٥٦٧٨٩٠١٢٣٤٥٦٧٨٩٠١٢٣٤٥٦٧٨٩٠١٢٣٤٥٦٧٨٩٠١٢٣٤٥٦٧٨٩٠١٢٣٤٥٦٧٨٩٠١٢٣",
    "# BLUF\nThe line.",
    "## Bottom Line Up Front\n\u{a0}text",
    "## Key Judgments \t\n\n  - one",
    "## Key Judgements\n\u{2003}#",
    "### Gaps\nnone",
    "#### Intelligence Gaps\n\u{3000}x",
    "## Threat Activity\n\tactor",
    "## Assessment\n#",
    "## Supporting Reporting\n\u{85}x",
    "Intro\n# BLUF\nx\n## Threat Activity\nx\n## Gaps\nx",
    "Intro\n# BLUF\nx\n## Assessment\nx\n## Intelligence Gaps",
    "# BLUF\nx\n## Gaps\nx",
    "#BLUF\nx",
    "####### BLUF\nx",
    "# BLUF\u{a0}\nx",
    "＃ BLUF\nx",
    "x # BLUF\ny",
];

/// The `parse_structured` tools of the applications, each with the file that
/// declares it, or `None` without the checkouts.
fn tools() -> Option<Vec<(String, Located<Value>)>> {
    let mut found = Vec::new();
    for application in APPLICATIONS {
        let root = Path::new(CHECKOUTS).join(application);
        if !root.is_dir() {
            eprintln!("skipped: no checkout of {application} beside caramel-oxide's");
            return None;
        }
        declarations(&root, &mut found);
    }
    Some(found)
}

/// Collects the `parse_structured` tools of the declarations below `directory`.
fn declarations(directory: &Path, found: &mut Vec<(String, Located<Value>)>) {
    let mut entries: Vec<_> = fs::read_dir(directory)
        .expect("a directory")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if path.is_dir() {
            if ![".git", ".sdlc-workflows", "target", "tests", "node_modules"].contains(&name) {
                declarations(&path, found);
            }
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let yaml = path
            .extension()
            .is_some_and(|extension| extension == "yaml");
        if !yaml || !text.contains("init: parse_structured") {
            continue;
        }
        let file = path.to_string_lossy();
        let mapped = model::map(&file, &text);
        let Some(Body::Declarations(declared)) = mapped.document().map(|document| &document.body)
        else {
            continue;
        };
        for tool in &declared.tools {
            let Some(ToolKind::Builtin(builtin)) = &tool.value.kind else {
                continue;
            };
            let init = builtin.init.as_ref().map(|init| init.value.as_str());
            let name = &tool.value.name.value;
            match (init, &builtin.config) {
                (Some("parse_structured"), Some(config)) => {
                    found.push((format!("{file}: {name}"), config.clone()));
                }
                (Some("pipeline"), Some(config)) => {
                    stages(&format!("{file}: {name}"), config, found);
                }
                _ => {}
            }
        }
    }
}

/// Collects the `parse_structured` stages of the pipeline `tool`.
fn stages(tool: &str, config: &Located<Value>, found: &mut Vec<(String, Located<Value>)>) {
    let Some(stages) = config.value.get("stages") else {
        return;
    };
    for stage in stages.value.items() {
        let init = stage.value.get("init").and_then(|init| init.value.text());
        let name = stage
            .value
            .get("name")
            .and_then(|name| name.value.text())
            .unwrap_or("");
        if let (Some("parse_structured"), Some(config)) = (init, stage.value.get("config")) {
            found.push((format!("{tool}.{name}"), config.clone()));
        }
    }
}

/// Collects the patterns of a schema and of the schemas in it.
fn patterns(value: &Value, found: &mut BTreeSet<String>) {
    for (name, entry) in value.entries() {
        match entry.value.text() {
            Some(pattern) if name.value == "pattern" => {
                found.insert(pattern.to_owned());
            }
            _ => patterns(&entry.value, found),
        }
    }
    for item in value.items() {
        patterns(&item.value, found);
    }
}

/// Returns what `program` printed for the texts held to `pattern`.
fn answers(program: &str, pattern: &str, top: &Path) -> String {
    let pattern = json::quoted(pattern);
    let config = format!(
        "      source: $.output\n      schema:\n        type: array\n        items:\n          \
         pattern: {pattern}\n      parsed: Parsed\n      unparsed: ParseFailed\n"
    );
    for file in [
        "profile.yaml",
        "machine.yaml",
        "tools.yaml",
        "declarations.yaml",
    ] {
        let text = fs::read_to_string(format!("{STRUCTURED}/{file}")).expect("a document");
        fs::write(top.join(file), text.replace("CONFIG\n", &config)).expect("it can be written");
    }
    let texts: Vec<_> = TEXTS.iter().map(|text| json::quoted(text)).collect();
    let seed = format!("[{}]", texts.join(","));
    fs::write(top.join("seed"), &seed).expect("it can be written");
    fs::write(top.join("seed2"), &seed).expect("it can be written");
    let output = Command::new(program)
        .current_dir(top)
        .args(["--profile", "profile.yaml", "--directory"])
        .arg(top)
        .args(["--core-root", CORE_ROOT])
        .output()
        .expect("it runs");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(
        stdout.starts_with('[') || stdout.starts_with("schema validation failed"),
        "{program} on {pattern}: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

#[test]
fn parse_structured_applications() {
    let Some(tools) = tools() else {
        return;
    };
    assert_eq!(tools.len(), TOOLS);
    let mut found = BTreeSet::new();
    for (tool, config) in &tools {
        let accepted = ParseStructured::new("ps", &json::declared(&config.value), Some(config));
        assert!(accepted.is_ok(), "{tool}: {accepted:?}");
        if let Some(schema) = config.value.get("schema") {
            patterns(&schema.value, &mut found);
        }
    }
    assert!(!found.is_empty());
    let Some(program) = go_engine() else {
        return;
    };
    let directory = TempDir::new().expect("a temporary directory");
    let top = directory.path().canonicalize().expect("it is there");
    for pattern in &found {
        let ours = answers(CARAMEL_OXIDE, pattern, &top);
        let theirs = answers(program, pattern, &top);
        assert_eq!(ours, theirs, "{pattern}");
    }
}
