// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! An agent's lifecycle against a stub of the Kubernetes API
//! (st011-an-agents-lifecycle), run through the command, since the client reads
//! its authorities from the process's environment.

mod support;

use std::collections::HashMap;
use std::fs;
use std::io;
use std::net::SocketAddr;
use std::process::{Output, Stdio};
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use serde_json::{Value, json};
use support::until;
use tempfile::TempDir;
use tokio::net::{TcpListener, TcpStream};
use tokio::process::{Child, Command};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::{ServerConfig, crypto::ring, pki_types::PrivatePkcs8KeyDer};
use tokio_rustls::server::TlsStream;

const DOCUMENT: &str = include_str!("../documents/agent-lifecycle.yaml");
const AGENTS: &str =
    "/apis/declarative-agents.meshintelligence.ca/v1alpha1/namespaces/{namespace}/agents";
const TOKEN: &str = "the-service-accounts-token";

/// The API's state: the Agents it holds, and what it was asked.
#[derive(Default)]
struct Cluster {
    agents: HashMap<String, (Value, u32)>,
    calls: Vec<(String, u16)>,
    /// The read on which an Agent is Ready. 0 is never.
    ready_on: u32,
}

type Shared = Arc<Mutex<Cluster>>;

/// A stub of the Kubernetes API that serves TLS with an authority of its own
/// and answers for Agents as the API does.
struct Api {
    cluster: Shared,
    url: String,
    /// The service account's files, as a pod has them, and the run's own.
    dir: TempDir,
}

struct TlsListener {
    tcp: TcpListener,
    tls: TlsAcceptor,
}

impl axum::serve::Listener for TlsListener {
    type Io = TlsStream<TcpStream>;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            let Ok((stream, address)) = self.tcp.accept().await else {
                continue;
            };
            // A client that does not trust the certificate ends the handshake.
            if let Ok(stream) = self.tls.accept(stream).await {
                return (stream, address);
            }
        }
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.tcp.local_addr()
    }
}

impl Api {
    async fn serve(ready_on: u32) -> Self {
        let mut authority = CertificateParams::new(Vec::new()).unwrap();
        authority.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let authority_key = KeyPair::generate().unwrap();
        let trusted = authority.self_signed(&authority_key).unwrap().pem();
        let issuer = Issuer::new(authority, authority_key);
        let key = KeyPair::generate().unwrap();
        let certificate = CertificateParams::new(vec!["127.0.0.1".to_string()])
            .unwrap()
            .signed_by(&key, &issuer)
            .unwrap();
        let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![certificate.der().clone()],
                PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
            )
            .unwrap();

        let cluster = Shared::new(Mutex::new(Cluster {
            ready_on,
            ..Cluster::default()
        }));
        let router = Router::new()
            .route(AGENTS, post(create))
            .route(&format!("{AGENTS}/{{name}}"), get(read).delete(delete))
            .with_state(cluster.clone());
        let listener = TlsListener {
            tcp: TcpListener::bind("127.0.0.1:0").await.unwrap(),
            tls: TlsAcceptor::from(Arc::new(config)),
        };
        let url = format!("https://{}", listener.tcp.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });

        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("ca.crt"), trusted).unwrap();
        // The file Kubernetes writes ends without a newline, and others do not.
        fs::write(dir.path().join("token"), format!("{TOKEN}\n")).unwrap();
        fs::write(dir.path().join("document.yaml"), DOCUMENT).unwrap();
        let api = Self { cluster, url, dir };
        api.input(false);
        api
    }

    /// Writes the document's input.
    fn input(&self, fail: bool) {
        let images = json!({
            "runtime": "registry/agent-core@sha256:1",
            "conformance-task": "registry/conformance-task@sha256:2",
            "conformance-shared": "registry/conformance-shared@sha256:3",
            "agent-core-tools": "registry/agent-core-tools@sha256:4",
        });
        let input = json!({
            "api": self.url, "namespace": "trial", "name": "one", "images": images, "fail": fail,
        });
        fs::write(self.dir.path().join("input.json"), input.to_string()).unwrap();
    }

    fn command(&self) -> Command {
        let file = |name: &str| self.dir.path().join(name);
        let mut command = Command::new(env!("CARGO_BIN_EXE_ows-trial"));
        command
            .arg("run")
            .arg(file("document.yaml"))
            .arg("--input")
            .arg(file("input.json"))
            .arg("--store")
            .arg(file("runs.db"))
            .args(["--allow-host", "127.0.0.1", "--secret"])
            .arg(format!("token={}", file("token").display()))
            .env("SSL_CERT_FILE", file("ca.crt"))
            .kill_on_drop(true)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    async fn run(&self) -> Output {
        self.command().output().await.unwrap()
    }

    fn spawn(&self) -> Child {
        self.command().spawn().unwrap()
    }

    /// The calls so far, as `POST 201`.
    fn calls(&self) -> Vec<String> {
        let cluster = self.cluster.lock().unwrap();
        cluster
            .calls
            .iter()
            .map(|(method, status)| format!("{method} {status}"))
            .collect()
    }

    fn agents(&self) -> usize {
        self.cluster.lock().unwrap().agents.len()
    }
}

/// Refuses a request without the token, as the API does.
fn refused(cluster: &mut Cluster, method: &str, headers: &HeaderMap) -> Option<Response> {
    let bearer = headers.get("authorization").map(HeaderValue::as_bytes);
    if bearer == Some(format!("Bearer {TOKEN}").as_bytes()) {
        return None;
    }
    Some(answer(cluster, method, 401, json!({"kind": "Status"})))
}

fn answer(cluster: &mut Cluster, method: &str, status: u16, body: Value) -> Response {
    cluster.calls.push((method.to_string(), status));
    (StatusCode::from_u16(status).unwrap(), Json(body)).into_response()
}

async fn create(State(shared): State<Shared>, headers: HeaderMap, body: Bytes) -> Response {
    let mut cluster = shared.lock().unwrap();
    if let Some(refused) = refused(&mut cluster, "POST", &headers) {
        return refused;
    }
    let mut agent: Value = serde_json::from_slice(&body).unwrap();
    let name = agent["metadata"]["name"].as_str().unwrap().to_string();
    if cluster.agents.contains_key(&name) {
        return answer(
            &mut cluster,
            "POST",
            409,
            json!({"reason": "AlreadyExists"}),
        );
    }
    agent["metadata"]["generation"] = json!(1);
    cluster.agents.insert(name, (agent.clone(), 0));
    answer(&mut cluster, "POST", 201, agent)
}

async fn read(
    State(shared): State<Shared>,
    Path((_, name)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let mut cluster = shared.lock().unwrap();
    if let Some(refused) = refused(&mut cluster, "GET", &headers) {
        return refused;
    }
    let ready_on = cluster.ready_on;
    let Some((agent, reads)) = cluster.agents.get_mut(&name) else {
        return answer(&mut cluster, "GET", 404, json!({"reason": "NotFound"}));
    };
    *reads += 1;
    // First no status at all, then one of an earlier generation, then its own.
    let observed = i32::from(ready_on != 0 && *reads >= ready_on);
    if *reads > 1 {
        agent["status"] = json!({"conditions": [
            {"type": "Degraded", "status": "False", "observedGeneration": 1},
            {"type": "Ready", "status": "True", "observedGeneration": observed},
        ]});
    }
    let agent = agent.clone();
    answer(&mut cluster, "GET", 200, agent)
}

async fn delete(
    State(shared): State<Shared>,
    Path((_, name)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let mut cluster = shared.lock().unwrap();
    if let Some(refused) = refused(&mut cluster, "DELETE", &headers) {
        return refused;
    }
    match cluster.agents.remove(&name) {
        Some(_) => answer(&mut cluster, "DELETE", 200, json!({"status": "Success"})),
        None => answer(&mut cluster, "DELETE", 404, json!({"reason": "NotFound"})),
    }
}

fn output(ran: &Output) -> Value {
    assert!(ran.status.success(), "{}", stderr(ran));
    serde_json::from_slice(&ran.stdout).unwrap()
}

fn stderr(ran: &Output) -> String {
    String::from_utf8_lossy(&ran.stderr).into_owned()
}

#[tokio::test]
async fn an_agent_is_created_awaited_used_and_deleted() {
    let api = Api::serve(3).await;
    assert_eq!(
        output(&api.run().await),
        json!({"result": "used", "generation": 1})
    );
    assert_eq!(
        api.calls(),
        ["POST 201", "GET 200", "GET 200", "GET 200", "DELETE 200"]
    );
    // The token is in no record of the run.
    let store = fs::read(api.dir.path().join("runs.db")).unwrap();
    assert!(!store.windows(TOKEN.len()).any(|at| at == TOKEN.as_bytes()));
}

#[tokio::test]
async fn an_agent_is_deleted_after_a_catch_too() {
    let api = Api::serve(1).await;
    api.input(true);
    assert_eq!(
        output(&api.run().await),
        json!({"result": "failed", "why": "The work on the agent failed", "status": 500})
    );
    assert_eq!(api.calls().last().unwrap(), "DELETE 200");
    assert_eq!(api.agents(), 0);
}

#[tokio::test]
async fn a_count_of_attempts_that_runs_out_is_an_error() {
    let api = Api::serve(0).await;
    let short = DOCUMENT
        .replace("delay: { seconds: 1 }", "delay: { milliseconds: 20 }")
        .replace("count: 60", "count: 4");
    assert_ne!(short, DOCUMENT);
    fs::write(api.dir.path().join("document.yaml"), short).unwrap();

    assert_eq!(
        output(&api.run().await),
        json!({"result": "failed", "why": "The agent did not become Ready", "status": 504})
    );
    // The first read and four attempts more.
    let reads = api.calls().iter().filter(|call| *call == "GET 200").count();
    assert_eq!(reads, 5);
    assert_eq!(api.calls().last().unwrap(), "DELETE 200");
}

#[tokio::test]
async fn a_resumed_run_passes_over_a_repeated_create_and_a_repeated_delete() {
    // Killed while it awaits the Agent, which is there.
    let api = Api::serve(0).await;
    let mut killed = api.spawn();
    until("a read of the Agent", async || api.calls().len() >= 2).await;
    killed.kill().await.unwrap();
    api.cluster.lock().unwrap().ready_on = 1;
    assert_eq!(output(&api.run().await)["result"], "used");
    let calls = api.calls();
    assert_eq!(calls.iter().filter(|call| *call == "POST 409").count(), 1);
    assert_eq!(calls.iter().filter(|call| *call == "POST 201").count(), 1);

    // An Agent that is gone before the document deletes it.
    let api = Api::serve(0).await;
    let mut running = api.spawn();
    until("a read of the Agent", async || api.calls().len() >= 2).await;
    running.kill().await.unwrap();
    api.input(false);
    let gone = DOCUMENT.replace(
        "/agents/\" + $context.name }\n                authentication",
        "/agents/gone\" }\n                authentication",
    );
    assert_ne!(gone, DOCUMENT);
    fs::write(api.dir.path().join("document.yaml"), gone).unwrap();
    api.cluster.lock().unwrap().ready_on = 1;
    assert_eq!(output(&api.run().await)["result"], "used");
    assert_eq!(api.calls().last().unwrap(), "DELETE 404");
}

#[tokio::test]
async fn the_apis_certificate_is_checked_and_the_token_is_asked_for() {
    // Without the cluster's authority no request is made, nor with another's.
    let api = Api::serve(1).await;
    let another = Api::serve(1).await;
    let mut without = api.command();
    without.env_remove("SSL_CERT_FILE");
    let mut wrong = api.command();
    wrong.env("SSL_CERT_FILE", another.dir.path().join("ca.crt"));
    for mut command in [without, wrong] {
        let refused = command.output().await.unwrap();
        assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
        assert!(api.calls().is_empty());
    }

    // With another token the API refuses.
    let api = Api::serve(1).await;
    fs::write(api.dir.path().join("token"), "another").unwrap();
    assert_eq!(api.run().await.status.code(), Some(1));
    assert_eq!(api.calls(), ["POST 401", "DELETE 401"]);
}
