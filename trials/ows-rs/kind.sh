#!/usr/bin/env bash
# Copyright (c) 2026 Petar Djukic. All rights reserved.
# SPDX-License-Identifier: MIT
#
# Runs the trial on a kind cluster beside air-apparent's agent operator
# (st011-an-agents-lifecycle, st012-two-agents-on-kind).
#
#   kind.sh up         bring up the cluster and the operator
#   kind.sh lifecycle  create, await, and delete one agent from a document
#   kind.sh runs ..    move requests through two agents, each run by its name:
#                      passing     one request, printed
#                      failing     one request, undone when the printer jams
#                      concurrent  two requests at once
#                      deleted     the runner's pod deleted during the print
#                      missed      the same, with the reply due while it is away
#                      limits      what the operator does not do for a runner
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

# The same, for the background: the process to end is kubectl itself.
kb() { exec kubectl --context "$context" "$@"; }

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

# Pushes the image the local registry knows as <name>, and prints its reference
# by digest as the cluster names it.
push() {
    docker push --quiet "$pushed/$1" >/dev/null
    docker inspect --format '{{index .RepoDigests 0}}' "$pushed/$1" | sed "s|^$pushed|$pulled|"
}

# The image <target> of the runner, around the binary trial.sh builds.
runner_image() {
    local target=$1 from
    from=$(mktemp -d)
    ./trial.sh binary >"$from/ows-trial"
    docker build --quiet --provenance=false --file Containerfile.runner --target "$target" \
        --tag "$pushed/$target" "$from" >/dev/null
    rm -r "$from"
    push "$target"
}

# The package <name> with the files of a directory, as the operator mounts it.
package_image() {
    local name=$1 from=$2
    docker build --quiet --provenance=false --file Containerfile.package --build-arg "NAME=$name" \
        --tag "$pushed/$name" "$from" >/dev/null
    push "$name"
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

ready() {
    checkout
    k get deployment agent-operator --namespace agent-operator >/dev/null ||
        fail "the cluster is not up; kind.sh up brings it up"
}

lifecycle() {
    local namespace=ows-trial-lifecycle evidence image run
    ready
    evidence=$PWD/evidence/lifecycle
    rm -rf "$evidence"
    mkdir -p "$evidence"
    image=$(runner_image runner)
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
    k apply --namespace "$namespace" --filename kind/account.yaml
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
    kb get agents --namespace "$namespace" --watch --output-watch-events --output json \
        >"$evidence/$run.agents.json" &
    watches=$!
    kb get events --namespace "$namespace" --watch --no-headers >"$evidence/$run.events.txt" &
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

# The names a namespace has of what an Agent's deletion takes with it, without
# the runner's own, as a JSON list.
owned() {
    k get services,configmaps,deployments,jobs,pods --namespace "$1" --output json |
        jq -c '[.items[] | select(any(.metadata.ownerReferences[]?;
                (.kind == "Agent" or .kind == "Job") and .name != "workflow-runner"))
            | "\(.kind)/\(.metadata.name)"]'
}

# Keeps the log of each pod of the namespace from its start, since a pod is gone
# with its Agent. It reads the pods' names.
follow() {
    local namespace=$1 evidence=$2 pod log
    while read -r pod; do
        log=$evidence/${pod#pod/}.log
        [ ! -e "$log" ] || continue
        : >"$log"
        followed "$namespace" "$pod" "$log" &
    done
}

followed() {
    local namespace=$1 pod=$2 log=$3 phase
    while phase=$(k get "$pod" --namespace "$namespace" --output 'jsonpath={.status.phase}' 2>/dev/null); do
        # The log of a pod that is on no node yet is empty and no error.
        if [ "$phase" != Pending ] && k logs "$pod" --namespace "$namespace" \
            --all-containers --prefix --timestamps --follow >"$log" 2>/dev/null; then
            return
        fi
        sleep 0.1
    done
}

# Sends a request from a pod of its own. Its input is the rest, as jq takes it.
request() {
    local namespace=$1 name=$2
    shift 2
    k create configmap "$name" --namespace "$namespace" --from-literal "input=$(jq -nc "$@")"
    sed -e "s|REQUEST_NAME|$name|" -e "s|RUNTIME_IMAGE|$(staged runtime)|" kind/request.yaml |
        k apply --namespace "$namespace" --filename -
}

# Waits for a request's pod, and keeps the instance it read last.
answered() {
    local namespace=$1 evidence=$2 name=$3
    k wait "pod/$name" --namespace "$namespace" --for 'jsonpath={.status.phase}=Succeeded' \
        --timeout 10m || fail "$name: $(k logs "pod/$name" --namespace "$namespace")"
    k get "pod/$name" --namespace "$namespace" --output \
        'jsonpath={.status.containerStatuses[0].state.terminated.message}' | jq . >"$evidence/$name.json"
}

# Creates an agent <name> of a root, which replies to the runner or to <peer>.
agent() {
    local namespace=$1 agents=$2 name=$3 root=$4 channel=$5 peer=${6:-workflow-runner}
    sed -e "s|AGENT_NAME|$name|" -e "s|AGENT_ROOT|$root|" -e "s|AGENT_CHANNEL|$channel|" \
        -e "s|peer: workflow-runner|peer: $peer|" \
        -e "s|RUNTIME_IMAGE|$(staged runtime)|" -e "s|AGENTS_IMAGE|$agents|" kind/agent.yaml |
        k apply --namespace "$namespace" --filename -
}

both_agents() {
    agent "$1" "$2" drafter drafter drafts
    agent "$1" "$2" printer printer prints
    k wait agent/drafter agent/printer --namespace "$1" --for condition=Ready --timeout 2m
}

# Waits until a tool ran with the arguments of a pattern.
tool_ran() {
    for _ in $(seq 600); do
        if k exec workshop --namespace "$1" -- cat /workshop/tools.log 2>/dev/null | grep -q "$2"; then
            return
        fi
        sleep 0.1
    done
    fail "no tool ran with $2"
}

# What the runner and the agents said, in the order of their clocks, which are
# the one node's.
timeline() {
    sed -nE 's|^\[pod/([^/]+)/([^]]+)\] ([^ ]+) (.*)|\3 \1/\2 \4|p' "$1"/*.log |
        grep -E 'ows-trial: |ows_trial::|deliver|run complete|final machine state|caller' |
        sed -E 's/ [0-9T:.-]+Z +(INFO|WARN) ows_trial::[a-z]+:/ /' | sort
}

# Each Job as it was when it was last seen.
jobs_seen() {
    jq -rs 'group_by(.object.metadata.name)[] | last
        | "\(.object.metadata.ownerReferences[0].name) \(.object.metadata.name): \(
            if (.object.status.succeeded // 0) > 0 then "succeeded"
            elif any(.object.status.conditions[]?; .type == "Failed") then "failed"
            else "\(.object.status.active // 0) at work" end
          ), \(.object.status.failed // 0) attempts failed, last seen \(.type)"' "$1/jobs.json"
}

# How many Jobs an Agent had, as the watch saw them.
jobs_of() {
    jq -r --arg agent "$2" 'select(any(.object.metadata.ownerReferences[]; .name == $agent))
        | .object.metadata.name' "$1/jobs.json" | sort -u | wc -l | tr -d ' '
}

# How often the agents' tools ran with the arguments of a pattern.
ran() { grep -c " $2\$" "$1/tools.log" || true; }

expect() {
    local what=$1 wanted=$2 got=$3
    [ "$got" = "$wanted" ] || fail "$what: $got and not $wanted"
    echo "    $what: $got"
}

# One run in a namespace of its own: the runner as a service, the two agents as
# its document makes them, and the requests of the run <name>.
run() {
    local name=$1 agents=$2 service=$3
    local namespace=ows-trial-$name evidence=$PWD/evidence/runs/$name from workflow
    rm -rf "$evidence"
    mkdir -p "$evidence"
    echo "== $name"

    k delete namespace "$namespace" --ignore-not-found --wait
    k create namespace "$namespace"
    # shellcheck disable=SC2064
    trap "kill \$(jobs -p) 2>/dev/null || true
        kubectl --context $context delete namespace $namespace --wait=false" EXIT

    from=$(mktemp -d)
    sed -e "s|NAMESPACE|$namespace|" -e "s|RUNTIME_IMAGE|$(staged runtime)|" \
        -e "s|AGENTS_IMAGE|$agents|" documents/two-agents.yaml >"$from/two-agents.yaml"
    cp -R agents "$from/agents"
    workflow=$(package_image ows-trial-workflow "$from")
    cp "$from/two-agents.yaml" "$evidence"
    rm -r "$from"

    kb get agents --namespace "$namespace" --watch --output-watch-events --output json \
        >"$evidence/agents.json" &
    kb get jobs --namespace "$namespace" --watch --output-watch-events --output json \
        >"$evidence/jobs.json" &
    kb get events --namespace "$namespace" --watch --no-headers >"$evidence/events.txt" &
    kb get pods --namespace "$namespace" --watch --output name | follow "$namespace" "$evidence" &

    k apply --namespace "$namespace" --filename kind/account.yaml
    sed -e "s|SERVICE_IMAGE|$service|" -e "s|WORKFLOW_IMAGE|$workflow|" kind/runner.yaml |
        k apply --namespace "$namespace" --filename -
    sed "s|RUNTIME_IMAGE|$(staged runtime)|" kind/workshop.yaml |
        k apply --namespace "$namespace" --filename -
    k wait agent/workflow-runner --namespace "$namespace" --for condition=Ready --timeout 5m
    k wait pod/workshop --namespace "$namespace" --for condition=Ready --timeout 5m
    k get agents,deployments,services,pods --namespace "$namespace" --output yaml \
        >"$evidence/runner.yaml"

    "run_$name" "$namespace" "$evidence" "$agents"

    k exec workshop --namespace "$namespace" -- \
        sh -c 'cat /workshop/tools.log || true' >"$evidence/tools.log"
    k exec workshop --namespace "$namespace" -- \
        sh -c 'ls /workshop/drafts || true' >"$evidence/drafts.txt"
    timeline "$evidence" >"$evidence/timeline.txt"
    "saw_$name" "$evidence"

    # Neither Agent is left, nor anything of theirs.
    expect "Agents left" agent.declarative-agents.meshintelligence.ca/workflow-runner \
        "$(k get agents --namespace "$namespace" --output name)"
    for _ in $(seq 60); do
        [ "$(owned "$namespace")" != '[]' ] || break
        sleep 1
    done
    expect "left of the two agents" '[]' "$(owned "$namespace")"
    # The pods' logs end with the namespace.
    k delete namespace "$namespace" --wait=false
    # shellcheck disable=SC2046
    kill $(jobs -p) || true
    wait 2>/dev/null || true
    trap - EXIT
    echo "$name is done; its evidence is in $evidence"
}

run_passing() {
    request "$1" caller '{text: "hello", seconds: "2"}'
    answered "$1" "$2" caller
}

saw_passing() {
    local id
    id=$(jq -r .id "$1/caller.json")
    expect "the instance's output" '{"result":"printed","text":"*** HELLO ***"}' \
        "$(jq -c .output "$1/caller.json")"
    expect "times it was drafted" 1 "$(ran "$1" "draft write $id")"
    expect "times it was printed" 1 "$(ran "$1" "print HELLO")"
    expect "the drafter's Jobs" 1 "$(jobs_of "$1" drafter)"
    expect "the printer's Jobs" 1 "$(jobs_of "$1" printer)"
    expect "the drafts there are" "$id" "$(cat "$1/drafts.txt")"
}

run_failing() {
    request "$1" caller '{text: "jam", seconds: "2"}'
    answered "$1" "$2" caller
}

saw_failing() {
    local id
    id=$(jq -r .id "$1/caller.json")
    expect "the instance's output" \
        "$(jq -nc --arg id "$id" '{output: {withdrawn: $id}, result: "undone",
            undo: "Withdrawn", why: "The printer jammed"}')" "$(jq -cS .output "$1/caller.json")"
    expect "times it was drafted" 1 "$(ran "$1" "draft write $id")"
    expect "times the printer jammed on it" 1 "$(ran "$1" "print JAM")"
    expect "times it was withdrawn" 1 "$(ran "$1" "draft withdraw $id")"
    expect "the drafter's Jobs" 2 "$(jobs_of "$1" drafter)"
    expect "the printer's Jobs" 1 "$(jobs_of "$1" printer)"
    expect "the drafts there are" "" "$(cat "$1/drafts.txt")"
}

run_concurrent() {
    both_agents "$1" "$3"
    request "$1" one '{text: "one", seconds: "8", there: true}'
    request "$1" two '{text: "two", seconds: "4", there: true}'
    answered "$1" "$2" one
    answered "$1" "$2" two
    k delete agents drafter printer --namespace "$1"
}

saw_concurrent() {
    local name id waited
    for name in one two; do
        expect "the output of $name" "*** $(echo "$name" | tr '[:lower:]' '[:upper:]') ***" \
            "$(jq -r .output.text "$1/$name.json")"
        id=$(jq -r .id "$1/$name.json")
        grep -E "(step waits|has its reply) id=\"$id" "$1/timeline.txt" |
            sed "s/$id/$name/; s/ url=.*//; s/^/    /"
    done
    # Both waited for the printer before either had its reply.
    waited=$(grep -E '(step waits|has its reply) id="[^"]*#print"' "$1/timeline.txt" |
        sed -E 's/.*(waits|reply) id.*/\1/' | tr '\n' ' ')
    expect "the printer's waits and replies" "waits waits reply reply " "$waited"
    expect "the runner's pods" 1 "$(find "$1" -name 'workflow-runner-*.log' | wc -l | tr -d ' ')"
}

# Deletes the runner's pod while the printer works.
delete_runner() {
    tool_ran "$1" 'print HELLO'
    k delete pod --namespace "$1" --selector "$(runner_label)" --wait=false
}

runner_label() { echo declarative-agents.meshintelligence.ca/agent=workflow-runner; }

# What became of an instance whose runner was deleted. It is recorded and not
# expected, but for the instance's end.
saw_restart() {
    local id
    id=$(jq -r .id "$1/caller.json")
    expect "the instance's output" '{"result":"printed","text":"*** HELLO ***"}' \
        "$(jq -c .output "$1/caller.json")"
    {
        echo "the runner's pods: $(find "$1" -name 'workflow-runner-*.log' | wc -l | tr -d ' ')"
        echo "times it was drafted: $(ran "$1" "draft write $id")"
        echo "times it was printed: $(ran "$1" "print HELLO")"
        jobs_seen "$1"
        grep -E '^[^ ]+ workflow-runner|run complete|final machine state' "$1/timeline.txt" |
            sed "s/$id/ID/; s/ url=.*//"
    } | tee "$1/restart.txt" | sed 's/^/    /'
}

run_deleted() {
    request "$1" caller '{text: "hello", seconds: "20"}'
    delete_runner "$1"
    answered "$1" "$2" caller
}

saw_deleted() { saw_restart "$1"; }

run_missed() {
    both_agents "$1" "$3"
    request "$1" caller '{text: "hello", seconds: "1", there: true}'
    delete_runner "$1"
    answered "$1" "$2" caller
    # The replies to both items come, one of them after the instance's end.
    k wait jobs --all --namespace "$1" --for condition=Complete --timeout 2m
    k delete agents drafter printer --namespace "$1"
}

saw_missed() { saw_restart "$1"; }

# An Agent's conditions that are not as they should be.
conditions() {
    k get agent "$2" --namespace "$1" --output json | jq -r '.status.conditions[]
        | select((.type == "Ready") != (.status == "True"))
        | "\(.type)=\(.status) \(.reason): \(.message)"'
}

# What the operator does where the trial's runner would need something else. It
# is recorded and not expected.
run_limits() {
    local namespace=$1 evidence=$2 agents=$3 job
    agent "$namespace" "$agents" drafter drafter drafts
    k wait agent/drafter --namespace "$namespace" --for condition=Ready --timeout 2m
    {
        echo "== an item from a root the manifest does not name"
        k run stranger --namespace "$namespace" --image "$(staged runtime)" --restart Never --command -- \
            wget -S -O- --header 'Loom-Root: stranger' \
            --post-data '{"id": "i#draft", "input": {"do": "write", "key": "k", "text": "t"}}' \
            "http://drafter-drafts.$namespace.svc:8080/channels/drafts"
        k wait pod/stranger --namespace "$namespace" --for 'jsonpath={.status.phase}=Succeeded'
        k logs stranger --namespace "$namespace" | grep -E 'HTTP/|item'
        job=$(k get jobs --namespace "$namespace" --output name)
        k wait "$job" --namespace "$namespace" --for condition=Failed --timeout 5m
        sed -n 's/^.*deliver\] [^ ]* //p' "$evidence"/drafter-*.log
        conditions "$namespace" drafter

        echo "== a second Agent of a root in the namespace"
        agent "$namespace" "$agents" another-drafter drafter drafts
        sleep 10
        conditions "$namespace" another-drafter

        echo "== an Agent whose replies go to a root no Agent has"
        agent "$namespace" "$agents" printer printer prints nobody
        sleep 10
        k get agent printer --namespace "$namespace" --output json |
            jq -r '.status.conditions[] | "\(.type)=\(.status) \(.reason): \(.message)"'

        echo "== an update of the runner's Agent"
        k patch agent workflow-runner --namespace "$namespace" --type json --patch \
            '[{"op": "add", "path": "/spec/env/-", "value": {"name": "UPDATED", "value": "yes"}}]'
        sleep 60
        k get pods --namespace "$namespace" --selector "$(runner_label)"
        k logs --namespace "$namespace" --selector "$(runner_label)" --prefix | grep ows-trial:
        conditions "$namespace" workflow-runner
    } >"$evidence/limits.txt" 2>&1
    k delete agents drafter printer another-drafter --namespace "$namespace"
}

saw_limits() { sed 's/^/    /' "$1/limits.txt"; }

runs() {
    local name agents service from
    [ $# != 0 ] || fail "name a run: passing, failing, concurrent, deleted, missed, limits"
    for name in "$@"; do
        [ "$(type -t "run_$name")" = function ] || fail "there is no run $name"
    done
    ready
    from=$(mktemp -d)
    cp -R agents "$from/agents"
    agents=$(package_image ows-trial-agents "$from")
    rm -r "$from"
    service=$(runner_image service)
    echo "the runner is $service"
    echo "the agents are $agents on $(staged runtime)"
    for name in "$@"; do
        run "$name" "$agents" "$service"
    done
}

case "${1:-}" in
up) up ;;
lifecycle) lifecycle ;;
runs)
    shift
    runs "$@"
    ;;
down) down ;;
*)
    sed -n '/^#   kind.sh/s/^#   //p' "$0" >&2
    exit 2
    ;;
esac
