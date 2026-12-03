// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `ows-trial`, the command line of the `ows-rs` trial
//! (st009-the-runner-on-one-host R1.3 and R1.4, st012-two-agents-on-kind R1.2).

use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::Context;
use clap::{Args, Parser, Subcommand};
use ows_trial::{Agent, Replies, Runner, SecretFiles, Service, Settings};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};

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
    /// Stay up and run instances of one workflow document over HTTP.
    ///
    /// The agent operator can run it as an Agent in service mode: it takes the
    /// flags the operator passes, and an Agent's profile is its document.
    Serve(Serve),
}

#[derive(Args)]
struct Serve {
    /// The workflow document, YAML of DSL 1.0.3.
    #[arg(long, value_name = "DOCUMENT")]
    profile: PathBuf,
    /// The address to serve on, such as `:8080`.
    #[arg(long = "channel-listen", value_name = "ADDRESS:PORT", value_parser = address)]
    listen: SocketAddr,
    /// The application root the posts to an agent name.
    #[arg(long, default_value = "ows-trial")]
    root: String,
    /// The `SQLite` file that holds the runs, created if it is absent.
    #[arg(long, env = "OWS_TRIAL_STORE")]
    store: PathBuf,
    /// The hosts the document may call by HTTP. Without one it may call none.
    #[arg(
        long = "allow-host",
        value_name = "HOST",
        env = "OWS_TRIAL_ALLOW_HOSTS",
        value_delimiter = ','
    )]
    allowed_hosts: Vec<String>,
    /// The secrets the document may name, and the files they are read from
    /// when a run starts.
    #[arg(
        long = "secret",
        value_name = "NAME=FILE",
        env = "OWS_TRIAL_SECRETS",
        value_delimiter = ',',
        value_parser = secret
    )]
    secrets: Vec<(String, PathBuf)>,
    #[command(flatten)]
    _operator: OperatorFlags,
}

/// What the operator passes to every agent and this one has no use for.
#[derive(Args)]
#[allow(dead_code, reason = "taken and not used")]
struct OperatorFlags {
    #[arg(long, hide = true)]
    directory: Option<String>,
    #[arg(long, hide = true)]
    application: Option<String>,
    #[arg(long, hide = true)]
    bindings: Option<String>,
    #[arg(long, hide = true)]
    otel_otlp_endpoint: Option<String>,
    #[arg(long, hide = true)]
    otel_metric_otlp_endpoint: Option<String>,
}

#[tokio::main]
async fn main() -> ExitCode {
    let command = Cli::parse().command;
    // ows-rs says a checkpoint it failed to write only in its log. The service
    // also says what its instances do.
    let quiet = match command {
        Command::Run { .. } => "warn",
        Command::Serve(_) => "warn,ows_trial=info",
    };
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(quiet)),
        )
        .init();

    let ran = match command {
        Command::Run {
            document,
            input,
            store,
            allowed_hosts,
            secrets,
            listen,
            root,
        } => {
            let settings = Settings {
                allowed_hosts,
                secrets: SecretFiles(secrets.into_iter().collect()),
                agent: None,
            };
            run(&document, &input, &store, settings, listen, &root).await
        }
        Command::Serve(options) => serve(options).await,
    };
    match ran {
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

/// An address as the operator writes it, where no host is every one.
fn address(argument: &str) -> Result<SocketAddr, String> {
    let full = match argument.strip_prefix(':') {
        Some(port) => format!("0.0.0.0:{port}"),
        None => argument.to_string(),
    };
    full.parse()
        .map_err(|_| "an address is HOST:PORT, or :PORT for every host".to_string())
}

async fn listener(address: SocketAddr) -> anyhow::Result<TcpListener> {
    TcpListener::bind(address)
        .await
        .with_context(|| format!("listen on {address}"))
}

fn read(document: &Path) -> anyhow::Result<String> {
    fs::read_to_string(document)
        .with_context(|| format!("read the document {}", document.display()))
}

async fn run(
    document: &Path,
    input: &Path,
    store: &Path,
    mut settings: Settings,
    listen: Option<SocketAddr>,
    root: &str,
) -> anyhow::Result<ExitCode> {
    let yaml = read(document)?;
    let input: Value = serde_json::from_str(
        &fs::read_to_string(input)
            .with_context(|| format!("read the input {}", input.display()))?,
    )
    .with_context(|| format!("parse the input {}", input.display()))?;

    if let Some(address) = listen {
        let listener = listener(address).await?;
        eprintln!("ows-trial: replies on {}", listener.local_addr()?);
        let replies = Arc::new(Replies::default());
        let router = replies.router();
        tokio::spawn(async move { axum::serve(listener, router).await });
        settings.agent = Some(Agent::new(root, replies));
    }
    let runner = Runner::open(store, settings)?;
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

async fn serve(options: Serve) -> anyhow::Result<ExitCode> {
    // A pod's first process gets no default handling of a signal, so without
    // this a pod that is deleted would stay for its whole grace period. What
    // is running is in the store, and the next runner resumes it.
    let mut ended = signal(SignalKind::terminate()).context("wait for SIGTERM")?;
    let serving = async {
        let yaml = read(&options.profile)?;
        let replies = Arc::new(Replies::default());
        let settings = Settings {
            allowed_hosts: options.allowed_hosts,
            secrets: SecretFiles(options.secrets.into_iter().collect()),
            agent: Some(Agent::new(&options.root, replies.clone())),
        };
        let store = options.store;
        // Waiting for the store's lock blocks its thread.
        let runner = tokio::task::spawn_blocking(move || Runner::open(&store, settings)).await??;
        let document = runner.load(&yaml)?;
        // Agents can reply before an instance that waits for them is resumed,
        // and their replies are kept.
        let listener = listener(options.listen).await?;
        let key = document.key();
        let service = Service::open(runner, document, replies).await?;
        eprintln!("ows-trial: serve {key} on {}", listener.local_addr()?);
        axum::serve(listener, service.router()).await?;
        Ok(ExitCode::SUCCESS)
    };
    tokio::select! {
        served = serving => served,
        _ = ended.recv() => {
            eprintln!("ows-trial: asked to end");
            // The lock's wait is on a thread of its own, which would hold the
            // runtime.
            std::process::exit(0)
        }
    }
}
