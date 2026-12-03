// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The service in a process of its own, started as the operator starts it.

// Each test file is a crate of its own and uses some of this.
#![allow(dead_code)]

use std::path::Path;
use std::process::{ExitStatus, Stdio};

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::{Child, ChildStderr, Command};

use super::until;

/// `ows-trial serve` over the document and the store of one directory.
pub struct Served {
    /// The service's URL, without a path.
    pub url: String,
    child: Child,
}

/// A service that has said nothing on where it serves yet.
pub struct Starting {
    child: Child,
    lines: Lines<BufReader<ChildStderr>>,
}

impl Starting {
    /// Starts the command over `document.yaml` and `runs.db` of `dir`, with the
    /// flags the operator passes and the variables an Agent names.
    pub fn spawn(dir: &Path, variables: &[(&str, &str)]) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ows-trial"))
            .arg("serve")
            .arg("--profile")
            .arg(dir.join("document.yaml"))
            .args(["--directory", "/work"])
            .args(["--application", "/packages/agents/application.yaml"])
            .args(["--root", "workflow-runner"])
            .args(["--bindings", "/etc/agent-core/bindings/bindings.yaml"])
            .args(["--channel-listen", "127.0.0.1:0"])
            .env("OWS_TRIAL_STORE", dir.join("runs.db"))
            .envs(variables.iter().copied())
            .kill_on_drop(true)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let lines = BufReader::new(child.stderr.take().unwrap()).lines();
        Self { child, lines }
    }

    /// The next line it says that holds `what`.
    pub async fn says(&mut self, what: &str) -> String {
        loop {
            let line = self.lines.next_line().await.unwrap();
            let line = line.unwrap_or_else(|| panic!("it ended and never said {what:?}"));
            if line.contains(what) {
                return line;
            }
        }
    }

    /// Waits until it serves.
    pub async fn serves(mut self) -> Served {
        let line = self.says("ows-trial: serve ").await;
        let address = line.rsplit(' ').next().unwrap();
        let url = format!("http://{address}");
        let mut lines = self.lines;
        tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });
        Served {
            url,
            child: self.child,
        }
    }
}

impl Served {
    /// Starts the service and waits until it serves.
    pub async fn start(dir: &Path, variables: &[(&str, &str)]) -> Self {
        Starting::spawn(dir, variables).serves().await
    }

    /// Kills the service where it is.
    pub async fn kill(mut self) {
        self.child.kill().await.unwrap();
    }

    /// Asks the service to end, as Kubernetes does, and waits for it.
    pub async fn end(mut self) -> ExitStatus {
        let id = self.child.id().unwrap().to_string();
        let sent = Command::new("kill").args(["-TERM", &id]).status();
        assert!(sent.await.unwrap().success());
        self.child.wait().await.unwrap()
    }

    /// Posts `body` and answers the status and the JSON of the answer.
    pub async fn post(&self, path: &str, body: &Value) -> (u16, Value) {
        let request = reqwest::Client::new().post(format!("{}{path}", self.url));
        read(request.json(body)).await
    }

    /// Gets `path` and answers the status and the JSON of the answer.
    pub async fn get(&self, path: &str) -> (u16, Value) {
        read(reqwest::Client::new().get(format!("{}{path}", self.url))).await
    }

    /// Starts an instance and answers its id.
    pub async fn instance(&self, input: &Value) -> String {
        let (status, answer) = self.post("/instances", input).await;
        assert_eq!(status, 202, "{answer}");
        answer["id"].as_str().unwrap().to_string()
    }

    /// The instance `id`, read once.
    pub async fn read(&self, id: &str) -> Value {
        let (status, instance) = self.get(&format!("/instances/{id}")).await;
        assert_eq!(status, 200, "{instance}");
        instance
    }

    /// The instance `id` once it ended.
    pub async fn ended(&self, id: &str) -> Value {
        until("the instance's end", async || {
            self.read(id).await["phase"] != "running"
        })
        .await;
        self.read(id).await
    }

    /// Sends an agent's reply to the step `id`.
    pub async fn reply(&self, id: &str, state: &str, output: Value) {
        let reply = json!({"id": id, "state": state, "output": output});
        assert_eq!(self.post("/channels/replies", &reply).await.0, 202);
    }
}

async fn read(request: reqwest::RequestBuilder) -> (u16, Value) {
    let answer = request.send().await.unwrap();
    let status = answer.status().as_u16();
    let body = answer.bytes().await.unwrap();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}
