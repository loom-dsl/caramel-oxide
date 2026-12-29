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

//! The REST rules the model leaves to check: a client's profiles declared
//! and every path parameter declared (R-REST-001), and no two endpoints of
//! one server on one method and path (R-REST-002). Methods and paths compare
//! as written. A definition is judged with its fragments expanded; a fragment
//! on its own is not held to the profiles it declares, since the definition
//! that expands it may declare the rest. A REST client route beside a channel
//! (R-APP-012) needs the application and the agents' files, and is not checked
//! here.

use std::collections::BTreeSet;

use crate::finding::{Finding, Statement};
use crate::model::{Body, Located, Operation, RestDefinition, RestProfile, is_open};

use super::index::Index;

/// The `params` key a path's parameters are declared under.
const PATH_PARAMS: &str = "path";

/// R-REST-001: each profile a client names is declared, and each operation
/// declares under `params.path` every parameter its path uses.
pub(super) fn clients(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for document in set.documents() {
        let Body::Rest(rest) = &set.assembled(document).body else {
            continue;
        };
        let whole = rest.params.is_empty() && set.is_whole(document);
        for client in &rest.clients {
            let client = &client.value;
            let references = [
                (&client.auth_ref, &rest.auth, "auth"),
                (&client.limits_ref, &rest.limits, "limits"),
                (&client.retry_ref, &rest.retry, "retry"),
            ];
            for (reference, declared, what) in references {
                if let Some(name) = reference
                    .as_ref()
                    .filter(|name| !declares(declared, &name.value))
                    .filter(|_| whole)
                {
                    let message = format!(
                        "`{}` names no {what} profile the definition declares",
                        name.value
                    );
                    findings.push(name.finding(Statement::Rest001, message));
                }
            }
            for operation in &client.operations {
                findings.extend(path_params(&operation.value, None));
            }
            for resource in &client.resources {
                for operation in &resource.value.operations {
                    let path = resource.value.path.as_ref();
                    findings.extend(path_params(&operation.value, path));
                }
            }
        }
    }
    findings
}

/// R-REST-002's last rule: two endpoints of one server answer different
/// methods or paths.
pub(super) fn endpoints(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for document in set.documents() {
        let Body::Rest(rest) = &set.assembled(document).body else {
            continue;
        };
        findings.extend(servers(rest));
    }
    findings
}

fn servers(rest: &RestDefinition) -> Vec<Finding> {
    let mut findings = Vec::new();
    for server in &rest.servers {
        let mut routes = BTreeSet::new();
        for endpoint in &server.value.endpoints {
            let endpoint = &endpoint.value;
            let (Some(method), Some(path)) = (&endpoint.method, &endpoint.path) else {
                continue;
            };
            if !routes.insert((method.value.as_str(), path.value.as_str())) {
                let message = format!(
                    "`{}` answers {} {}, which an earlier endpoint of the server answers",
                    endpoint.name.value, method.value, path.value
                );
                findings.push(endpoint.name.finding(Statement::Rest002, message));
            }
        }
    }
    findings
}

/// Refuses each `{name}` a path uses that `params.path` does not declare; a
/// resource's operation may take its resource's path.
fn path_params(operation: &Operation, resource_path: Option<&Located<String>>) -> Vec<Finding> {
    let Some(path) = operation.path.as_ref().or(resource_path) else {
        return Vec::new();
    };
    let declared = declared_params(operation);
    placeholders(&path.value)
        .filter(|name| !declared.contains(name) && !is_open(name))
        .map(|name| {
            let message =
                format!("the path uses `{{{name}}}`, which `params.path` does not declare");
            path.finding(Statement::Rest001, message)
        })
        .collect()
}

/// Returns the parameter names an operation declares under `params.path`.
fn declared_params(operation: &Operation) -> BTreeSet<&str> {
    let params = operation.params.as_ref();
    params
        .and_then(|params| params.value.get(PATH_PARAMS))
        .into_iter()
        .flat_map(|path| path.value.entries())
        .map(|(key, _)| key.value.as_str())
        .collect()
}

/// Returns the name inside each `{...}` of a path.
fn placeholders(path: &str) -> impl Iterator<Item = &str> {
    path.split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
}

fn declares(profiles: &[RestProfile], name: &str) -> bool {
    profiles.iter().any(|profile| profile.name.value == name)
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::found;
    use crate::finding::Statement;

    /// A client with one resource whose path, on line 11, names `{id}`.
    fn client(operation: &str) -> String {
        format!(
            "kind: rest-definition\nschema_version: 1\nrest:\n  version: v1\n  clients:\n    c:\n      \
             base_url: https://x\n      auth_ref: missing\n      resources:\n        r:\n          \
             path: /r/{{id}}\n          operations:\n            get: {operation}\n"
        )
    }

    #[test]
    fn a_resource_operation_declares_its_resource_paths_parameters() {
        let declared = client("{method: GET, params: {path: {id: {type: string}}}}");
        let files = [("r.yaml", declared.as_str())];
        assert_eq!(
            found(Statement::Rest001, "r.yaml", &files),
            ["r.yaml 8:17 /rest/clients/c/auth_ref"],
            "the path's parameter is declared, and the auth profile is not"
        );
        let undeclared = client("{method: GET}");
        let files = [("r.yaml", undeclared.as_str())];
        assert_eq!(
            found(Statement::Rest001, "r.yaml", &files),
            [
                "r.yaml 8:17 /rest/clients/c/auth_ref",
                "r.yaml 11:17 /rest/clients/c/resources/r/path"
            ]
        );
    }
}
