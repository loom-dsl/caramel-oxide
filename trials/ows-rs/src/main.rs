// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `ows-trial`, the command line of the `ows-rs` trial
//! (st009-the-runner-on-one-host R1.3 and R1.4).

use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::Context;
use clap::{Parser, Subcommand};
use ows_trial::{Agent, Replies, Runner, SecretFiles, Settings};
use serde_json::Value;
use tokio::net::TcpListener;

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
        /// A secret the document may name, and the file it is read from when a
        /// run starts.
        #[arg(long = "secret", value_name = "NAME=FILE", value_parser = secret)]
        secrets: Vec<(String, PathBuf)>,
        /// The address to take the replies of agents on. Without one a document
        /// cannot call the function `agent`.
        #[arg(long, value_name = "ADDRESS:PORT")]
        listen: Option<SocketAddr>,
        /// The application root the posts to an agent name.
        #[arg(long, default_value = "ows-trial")]
        root: String,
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
        secrets,
        listen,
        root,
    } = Cli::parse().command;
    let ran = async {
        let agent = match listen {
            Some(address) => Some(take_replies(address, &root).await?),
            None => None,
        };
        let settings = Settings {
            allowed_hosts,
            secrets: SecretFiles(secrets.into_iter().collect()),
            agent,
        };
        let runner = Runner::open(&store, settings)?;
        run(&runner, &document, &input).await
    };
    match ran.await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("ows-trial: {error:#}");
            ExitCode::from(2)
        }
    }
}

fn secret(argument: &str) -> Result<(String, PathBuf), String> {
    match argument.split_once('=') {
        Some((name, file)) if !name.is_empty() && !file.is_empty() => {
            Ok((name.to_string(), PathBuf::from(file)))
        }
        _ => Err("a secret is NAME=FILE".to_string()),
    }
}

/// Serves the endpoint agents reply to, and answers the function that waits for
/// what comes in there.
async fn take_replies(address: SocketAddr, root: &str) -> anyhow::Result<Agent> {
    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("listen on {address}"))?;
    eprintln!("ows-trial: replies on {}", listener.local_addr()?);
    let replies = Arc::new(Replies::default());
    let router = replies.router();
    tokio::spawn(async move { axum::serve(listener, router).await });
    Ok(Agent::new(root, replies))
}

async fn run(runner: &Runner, document: &Path, input: &Path) -> anyhow::Result<ExitCode> {
    let yaml = fs::read_to_string(document)
        .with_context(|| format!("read the document {}", document.display()))?;
    let input: Value = serde_json::from_str(
        &fs::read_to_string(input)
            .with_context(|| format!("read the input {}", input.display()))?,
    )
    .with_context(|| format!("parse the input {}", input.display()))?;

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
