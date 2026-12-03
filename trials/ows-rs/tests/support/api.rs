// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A stub of the Kubernetes API that holds Agents.

// Each test file is a crate of its own and uses some of this.
#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::{ServerConfig, crypto::ring, pki_types::PrivatePkcs8KeyDer};
use tokio_rustls::server::TlsStream;

const AGENTS: &str =
    "/apis/declarative-agents.meshintelligence.ca/v1alpha1/namespaces/{namespace}/agents";
/// The token the API asks for.
pub const TOKEN: &str = "the-service-accounts-token";

/// The API's state: the Agents it holds, and what it was asked.
#[derive(Default)]
pub struct Cluster {
    /// The Agents, and how often each was read.
    pub agents: HashMap<String, (Value, u32)>,
    /// The calls so far, with the status each was answered.
    pub calls: Vec<(String, u16)>,
    /// The read on which an Agent is Ready. 0 is never.
    pub ready_on: u32,
}

type Shared = Arc<Mutex<Cluster>>;

/// A stub of the Kubernetes API that serves TLS with an authority of its own
/// and answers for Agents as the API does.
pub struct Api {
    /// What the stub holds.
    pub cluster: Shared,
    /// Its URL, without a path.
    pub url: String,
    /// The service account's files, as a pod has them, and the run's own.
    pub dir: TempDir,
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
    /// Serves on a free port. An Agent is Ready on its `ready_on`th read.
    pub async fn serve(ready_on: u32) -> Self {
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
        Self { cluster, url, dir }
    }

    /// The file `name` of the directory the service account's files are in.
    pub fn file(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// The calls so far, as `POST 201`.
    pub fn calls(&self) -> Vec<String> {
        let cluster = self.cluster.lock().unwrap();
        cluster
            .calls
            .iter()
            .map(|(method, status)| format!("{method} {status}"))
            .collect()
    }

    /// The names of the Agents there are, sorted.
    pub fn agents(&self) -> Vec<String> {
        let cluster = self.cluster.lock().unwrap();
        let mut names: Vec<_> = cluster.agents.keys().cloned().collect();
        names.sort();
        names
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
