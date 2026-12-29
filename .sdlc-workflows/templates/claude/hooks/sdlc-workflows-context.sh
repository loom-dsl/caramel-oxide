#!/bin/sh
# claude-hook: event=PostToolUse matcher=* timeout=10
# sdlc-workflows's context-size hook (GH-224, from GH-200's measurements).
#
# Claude Code runs it after every tool call (PostToolUse), with the call as
# JSON on stdin. It reads the session's context at its latest request from the
# transcript the input names: input tokens, cache reads and cache writes. Only
# at GH-200's reset points does it tell the model the size and the rule's
# advice, as the hook's additionalContext:
#   - a merge word just ended Done, with the context over the boundary threshold;
#   - a pop word just ended Done, with the context over the boundary threshold;
#   - the context passed the mid-issue threshold, and each further 100k after.
# A session that started others and has no pop still open coordinates them, and
# is told a coordinator's rule, since it has no issue to hand off (GH-381).
# It only reports. It never ends, clears or compacts a session, never blocks a
# tool call, and exits 0 whatever happens.
#
#   SDLC_WORKFLOWS_RESET_AFTER_MERGE  the loop-boundary threshold, default 300000
#   SDLC_WORKFLOWS_RESET_MID_ISSUE    the mid-issue threshold, default 400000
#   SDLC_WORKFLOWS_HOOK_STATE         where it remembers what it reported mid-issue,
#                                     default $TMPDIR/sdlc-workflows-context
# Each is read under its old names, SPRINT_WEAVER_... and SDLC_MANAGER_...,
# where the new one is not set (st029 R1.1).
trap 'exit 0' EXIT
command -v jq > /dev/null 2>&1 || exit 0

boundary=$SDLC_WORKFLOWS_RESET_AFTER_MERGE
[ -n "$boundary" ] || boundary=$SPRINT_WEAVER_RESET_AFTER_MERGE
[ -n "$boundary" ] || boundary=$SDLC_MANAGER_RESET_AFTER_MERGE
mid=$SDLC_WORKFLOWS_RESET_MID_ISSUE
[ -n "$mid" ] || mid=$SPRINT_WEAVER_RESET_MID_ISSUE
[ -n "$mid" ] || mid=$SDLC_MANAGER_RESET_MID_ISSUE
state=$SDLC_WORKFLOWS_HOOK_STATE
[ -n "$state" ] || state=$SPRINT_WEAVER_HOOK_STATE
[ -n "$state" ] || state=$SDLC_MANAGER_HOOK_STATE
case $boundary in '' | *[!0-9]*) boundary=300000 ;; esac
case $mid in '' | *[!0-9]*) mid=400000 ;; esac
if [ -z "$state" ]; then
  tmp=$TMPDIR
  [ -n "$tmp" ] || tmp=/tmp
  state=$tmp/sdlc-workflows-context
fi

input=$(cat) || exit 0
fields=$(printf '%s' "$input" | jq -r '
  (.tool_input.command // "" | tostring) as $c
  | (.tool_response | if type == "object" then ((.stdout // "") + "\n" + (.stderr // "")) else tostring end) as $o
  | ([$c | scan("agents/(pop|merge)/profile\\.yaml") | .[0]] | last // "") as $w
  | (if $w != "" and ($o | test("final machine state: Done")) then $w else "-" end) as $done
  | ([$o | scan("\"worktree\":\"([^\"]*)\"") | .[0]] | last // "-") as $worktree
  | [(.transcript_path // "" | tostring), (.session_id // "" | tostring), (.agent_id // "" | tostring), $done, $worktree]
  | map(if . == "" then "-" else . end) | @tsv' 2> /dev/null) || exit 0
tab=$(printf '\t')
IFS=$tab read -r transcript session agent done worktree <<EOF
$fields
EOF
# A subagent's tool call says nothing of the session's own context.
[ "$agent" = - ] || exit 0
[ -f "$transcript" ] || exit 0

ctx=$(tail -c 4000000 "$transcript" | jq -R -r 'fromjson?
  | select(.type == "assistant" and (.isSidechain | not) and (.message.model // "") != "<synthetic>")
  | .message.usage // empty
  | (.input_tokens // 0) + (.cache_read_input_tokens // 0) + (.cache_creation_input_tokens // 0)' 2> /dev/null | tail -n 1)
case $ctx in '' | *[!0-9]*) exit 0 ;; esac
size=$((ctx / 1000))k

# coordinates: whether the transcript shows that the session started others,
# and no worktree that a pop of its own reported is still there. It reads the
# whole transcript, so it runs only before a report.
coordinates() {
  grep -Eq '"name": ?"[A-Za-z0-9_]*(start_session|hand_off_to_session)"' "$transcript" || return 1
  grep -oE '\\"worktree\\": ?\\"[^"\\]+' "$transcript" | sed 's/^.*"//' | sort -u | {
    while IFS= read -r w; do if [ -d "$w" ]; then exit 1; fi; done
    exit 0
  }
}
# coordinator WHEN: what a coordinator is told, in place of an issue's advice.
coordinator() {
  printf '%s' "sdlc-workflows: this session's context is $size tokens $1, and it coordinates other sessions, with no issue of its own. It hands off at the sprint's end or when its subject changes, and where automatic compaction is off also past $((mid / 1000))k. It does so only when no session it started is working, no background job of its own is running, and no approval waits to be used. The hand-off is one comment, with the comment word, on the open sprint's issue of the system repository: decisions not answered, approvals and whether each was used, sessions running, jobs that outlive the chat, and the next three steps. The guide sdlc-playbook, which the backlog-guide profile prints, has its form."
}

message=
if [ "$done" = merge ] && [ "$ctx" -gt "$boundary" ]; then
  message="sdlc-workflows: this session's context is $size tokens after the merge, over the $((boundary / 1000))k past which GH-200 measured a fresh session as cheaper. End this issue's session here: tell the person to start the next issue in a fresh session, from that issue, its story and AGENTS.md."
  if coordinates; then message=$(coordinator "after the merge"); fi
elif [ "$done" = pop ] && [ "$ctx" -gt "$boundary" ]; then
  where="the worktree pop reported"
  [ "$worktree" = - ] || where=$worktree
  message="sdlc-workflows: this session's context is $size tokens at the pop, over the $((boundary / 1000))k past which GH-200 measured a fresh session as cheaper. Tell the person to continue this issue in a fresh session started in $where, from the issue."
elif [ "$done" = - ]; then
  key=$(printf '%s' "$session" | tr -cd 'A-Za-z0-9_-')
  [ -n "$key" ] || exit 0
  file=$state/$key
  if [ "$ctx" -le "$mid" ]; then
    rm -f "$file"
    exit 0
  fi
  step=$((ctx / 100000))
  last=$(cat "$file" 2> /dev/null)
  case $last in '' | *[!0-9]*) last=0 ;; esac
  [ "$step" -gt "$last" ] || exit 0
  mkdir -p "$state" && printf '%s\n' "$step" > "$file"
  message="sdlc-workflows: this session's context is $size tokens mid-issue, past the $((mid / 1000))k at which GH-200's rule starts over. Comment a hand-off on the issue with the comment word (what was done and tried, what is left, the next step, the branch and anything uncommitted), then tell the person to continue in a fresh session from the issue."
  if coordinates; then message=$(coordinator "now"); fi
fi
[ -n "$message" ] || exit 0
jq -cn --arg m "$message" '{hookSpecificOutput: {hookEventName: "PostToolUse", additionalContext: $m}}'
