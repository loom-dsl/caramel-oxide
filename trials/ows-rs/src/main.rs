// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `ows-trial`, the command line of the `ows-rs` trial
//! (st009-the-runner-on-one-host R1.3 and R1.4).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Context;
use clap::{Parser, Subcommand};
use ows_trial::Runner;
use serde_json::Value;

/// The trial of ows-rs.
#[derive(Parser)]
#[command(name = "ows-trial")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a workflow document to its end and print its output as JSON.
    ///
    /// If the store holds an unfinished run of the document, that run is
    /// resumed with the input it was started with, and no other is started.
    Run {
        /// The workflow document, YAML of DSL 1.0.3.
        document: PathBuf,
        /// The workflow's input, a JSON file.
        #[arg(long)]
        input: PathBuf,
        /// The `SQLite` file that holds the runs, created if it is absent.
        #[arg(long)]
        store: PathBuf,
        /// A host the document may call by HTTP. Without one it may call none.
        #[arg(long = "allow-host", value_name = "HOST")]
        allowed_hosts: Vec<String>,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    // ows-rs says a checkpoint it failed to write only in its log.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let Command::Run {
        document,
        input,
        store,
        allowed_hosts,
    } = Cli::parse().command;
    match run(&document, &input, &store, allowed_hosts).await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("ows-trial: {error:#}");
            ExitCode::from(2)
        }
    }
}

async fn run(
    document: &Path,
    input: &Path,
    store: &Path,
    allowed_hosts: Vec<String>,
) -> anyhow::Result<ExitCode> {
    let yaml = fs::read_to_string(document)
        .with_context(|| format!("read the document {}", document.display()))?;
    let input: Value = serde_json::from_str(
        &fs::read_to_string(input)
            .with_context(|| format!("read the input {}", input.display()))?,
    )
    .with_context(|| format!("parse the input {}", input.display()))?;

    let runner = Runner::open(store, allowed_hosts)?;
    let document = runner.load(&yaml)?;
    let run = if let Some(record) = runner.unfinished(&document).await?.first() {
        eprintln!("ows-trial: resume run {}", record.execution_id);
        runner.resume(&record.execution_id)
    } else {
        let run = runner.start(&document, input).await?;
        if let Some(id) = &run.id {
            eprintln!("ows-trial: start run {id}");
        }
        run
    };
    match run.wait().await {
        Ok(output) => {
            println!("{output}");
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => {
            eprintln!("{}", error.to_problem_json());
            Ok(ExitCode::FAILURE)
        }
    }
}
