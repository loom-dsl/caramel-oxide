#!/usr/bin/env bash
# Copyright (c) 2026 Petar Djukic. All rights reserved.
# SPDX-License-Identifier: MIT
#
# Runs the trial on a kind cluster beside air-apparent's agent operator
# (st011-an-agents-lifecycle, st012-two-agents-on-kind).
#
#   kind.sh up         bring up the cluster and the operator
#   kind.sh lifecycle  create, await, and delete one agent from a document
#   kind.sh down       delete the cluster
#
# AIR_APPARENT names a checkout of air-apparent at the commit below. The
# operator's own commands there bring the cluster up, and every checkout on
# this host shares the one cluster. Each run leaves its evidence under
# trials/ows-rs/evidence, and deletes what it made in the cluster.
set -euo pipefail
cd "$(dirname "$0")"

operator_commit=7b66333cbe12d444648d1cdb73f11bbd0150d609
context=kind-agent-operator
# The local registry, as this host and as the cluster's nodes name it.
pushed=localhost:5001/ows-trial
pulled=kind-registry:5000/ows-trial

fail() {
    echo "kind.sh: $*" >&2
    exit 1
}

k() { kubectl --context "$context" "$@"; }

# The checkout of air-apparent, which has to be the commit that was read.
checkout() {
    local at
    [ -n "${AIR_APPARENT:-}" ] || fail "AIR_APPARENT names no checkout of air-apparent"
    at=$(git -C "$AIR_APPARENT" rev-parse HEAD)
    [ "$at" = "$operator_commit" ] || fail "$AIR_APPARENT is at $at and not at $operator_commit"
    [ -z "$(git -C "$AIR_APPARENT" status --porcelain)" ] || fail "$AIR_APPARENT has changes"
}

up() {
    checkout
    (cd "$AIR_APPARENT/operator" && mage kind:up && mage kind:deploy)
}

down() {
    checkout
    (cd "$AIR_APPARENT/operator" && mage kind:down)
}

# Builds the runner's image around the binary trial.sh builds, pushes it, and
# prints its reference by digest.
runner_image() {
    local context_dir
    context_dir=$(mktemp -d)
    ./trial.sh binary >"$context_dir/ows-trial"
    docker build --quiet --file Containerfile.runner --tag "$pushed/runner" "$context_dir" >/dev/null
    rm -r "$context_dir"
    docker push --quiet "$pushed/runner" >/dev/null
    docker inspect --format '{{index .RepoDigests 0}}' "$pushed/runner" |
        sed "s|^$pushed|$pulled|"
}

# A value of the record the operator's bring-up leaves of what it staged.
staged() {
    python3 - "$AIR_APPARENT/operator/build/kind/release.yaml" "$1" <<'PY'
import re, sys
text = open(sys.argv[1]).read()
def value(key):
    return re.search(rf"^\s*{re.escape(key)}: (.+)$", text, re.M).group(1)
name = sys.argv[2]
print(value(name) if name == "runtime" else f"{value('prefix')}/{name}@{value(name)}")
PY
}

lifecycle() {
    local namespace=ows-trial-lifecycle evidence image run
    checkout
    k get deployment agent-operator --namespace agent-operator >/dev/null ||
        fail "the cluster is not up; kind.sh up brings it up"
    evidence=$PWD/evidence/lifecycle
    rm -rf "$evidence"
    mkdir -p "$evidence"
    image=$(runner_image)
    echo "the runner is $image"

    k delete namespace "$namespace" --ignore-not-found --wait
    k create namespace "$namespace"
    # shellcheck disable=SC2064
    trap "kill \$(jobs -p) 2>/dev/null || true
        kubectl --context $context delete namespace $namespace --wait=false" EXIT

    for run in used failed; do
        jq -n --arg namespace "$namespace" --arg runtime "$(staged runtime)" \
            --arg task "$(staged conformance-task)" \
            --arg shared "$(staged conformance-shared)" \
            --arg tools "$(staged agent-core-tools)" \
            --argjson fail "$([ "$run" = failed ] && echo true || echo false)" '{
                api: "https://kubernetes.default.svc", namespace: $namespace,
                name: "one", fail: $fail,
                images: {runtime: $runtime, "conformance-task": $task,
                         "conformance-shared": $shared, "agent-core-tools": $tools},
            }' >"$evidence/$run.json"
    done
    k create configmap document --namespace "$namespace" \
        --from-file documents/agent-lifecycle.yaml \
        --from-file "$evidence/used.json" --from-file "$evidence/failed.json"

    for run in used failed; do
        lifecycle_run "$namespace" "$evidence" "$image" "$run"
    done
    [ "$(jq -r .result "$evidence/used.output.json")" = used ] || fail "the run did not use its agent"
    [ "$(jq -r .result "$evidence/failed.output.json")" = failed ] || fail "the failing run did not fail"

    may "$evidence" "$namespace"
    echo "both runs created one agent, awaited it, and deleted it; the evidence is in $evidence"
}

# One run in a pod: what the cluster saw of its Agent, and what is left of it.
lifecycle_run() {
    local namespace=$1 evidence=$2 image=$3 run=$4 watches left
    local owned=services,configmaps,deployments,jobs,horizontalpodautoscalers,pods
    k get agents --namespace "$namespace" --watch --output-watch-events --output json \
        >"$evidence/$run.agents.json" &
    watches=$!
    k get events --namespace "$namespace" --watch --no-headers >"$evidence/$run.events.txt" &
    watches="$watches $!"

    sed -e "s|RUNNER_IMAGE|$image|" -e "s|RUN_NAME|$run|" kind/lifecycle.yaml |
        k apply --namespace "$namespace" --filename -
    # What the operator made for the Agent, seen while it is there.
    k wait agent/one --namespace "$namespace" --for create --timeout 60s
    k get "$owned" --namespace "$namespace" --output json |
        jq '[.items[] | select(any(.metadata.ownerReferences[]?; .kind == "Agent"))
             | "\(.kind)/\(.metadata.name)"]' >"$evidence/$run.owned.json" || true
    k wait "pod/$run" --namespace "$namespace" --timeout 120s \
        --for 'jsonpath={.status.containerStatuses[0].state.terminated}' || true
    left=$(k get "pod/$run" --namespace "$namespace" \
        --output 'jsonpath={.status.containerStatuses[0].state.terminated.exitCode}')
    k logs "pod/$run" --namespace "$namespace" >"$evidence/$run.log"
    # shellcheck disable=SC2086
    kill $watches
    # shellcheck disable=SC2086
    wait $watches 2>/dev/null || true
    [ "$left" = 0 ] || fail "the run $run left with ${left:-nothing}: $(cat "$evidence/$run.log")"
    grep '^{' "$evidence/$run.log" | tail -n 1 >"$evidence/$run.output.json"

    # The Agent is gone, and so is everything it owned.
    [ -z "$(k get agents --namespace "$namespace" --output name)" ] || fail "an Agent is left after $run"
    for _ in $(seq 60); do
        k get "$owned" --namespace "$namespace" --output json |
            jq '[.items[] | select(any(.metadata.ownerReferences[]?; .kind == "Agent"))
                 | "\(.kind)/\(.metadata.name)"]' >"$evidence/$run.left.json"
        [ "$(jq length "$evidence/$run.left.json")" != 0 ] || break
        sleep 1
    done
    [ "$(jq length "$evidence/$run.left.json")" = 0 ] || fail "$run left $(cat "$evidence/$run.left.json")"
    echo "$run: $(cat "$evidence/$run.output.json")"
    jq -r --unbuffered '"\(.type) generation \(.object.metadata.generation) Ready \(
        [.object.status.conditions[]? | select(.type == "Ready")
         | "\(.status) of \(.observedGeneration), \(.reason)"] | first // "absent")"' \
        "$evidence/$run.agents.json" | sed 's/^/    /'
}

# What the runner's account may do, as the API says it.
may() {
    local evidence=$1 namespace=$2 account
    account=system:serviceaccount:$2:runner
    k auth can-i --list --as "$account" --namespace "$namespace" >"$evidence/may.txt"
    for verb in create get delete; do
        k auth can-i "$verb" agents --as "$account" --namespace "$namespace" --quiet ||
            fail "the runner may not $verb Agents"
    done
    for other in "list agents" "patch agents" "get pods" "get secrets" "create jobs"; do
        # shellcheck disable=SC2086
        ! k auth can-i $other --as "$account" --namespace "$namespace" --quiet ||
            fail "the runner may $other"
    done
    ! k auth can-i create agents --as "$account" --namespace default --quiet ||
        fail "the runner may create Agents outside its namespace"
}

case "${1:-}" in
up) up ;;
lifecycle) lifecycle ;;
down) down ;;
*)
    sed -n '/^#   kind.sh/s/^#   //p' "$0" >&2
    exit 2
    ;;
esac
