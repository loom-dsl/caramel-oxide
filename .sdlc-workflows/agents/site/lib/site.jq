# Copyright (c) 2026 Petar Djukic. All rights reserved.
# SPDX-License-Identifier: MIT
#
# The site's shared jq definitions (st018, sdlc-manager#96): what every
# site word's template reads its facts with. Each site word's sh glue runs
# jq -L on this folder and includes this module.

# opt(k; v): {k: v} unless v is null, empty, or an empty array, as Go's
# omitempty leaves a field out.
def opt($k; $v): if $v == null or $v == "" or $v == [] or $v == {} then {} else {($k): $v} end;

# uniq: the array's values in first-seen order, each once.
def uniq: reduce .[] as $x ([]; if index([$x]) then . else . + [$x] end);

# trim: the string without its leading and trailing white space.
def trim: sub("^[\\s]+"; "") | sub("[\\s]+$"; "");

# str: a scalar as the Markdown reader read it, a string; null is empty.
def str: if . == null then "" elif type == "string" then . else tostring end;

# state_text: a state as a page says it, "on hold" for on_hold.
def state_text: gsub("_"; " ");

# over: whether an item is neither to be done nor being done, as closed means
# in a list: done, or retired.
def over: .status == "done" or .status == "retired";

# names: a frontmatter or config list of people, a list or one string
# separated by commas (corpus.FrontNames, people.Names).
def names: if . == null then [] elif type == "array" then map(str | trim) | map(select(. != "")) else (str | split(",") | map(trim) | map(select(. != ""))) end;

# list: a context item that is one value or a list of them, as a list.
def list: if . == null then [] elif type == "array" then map(str) else [str] end;

# project_path: a repository URL or path as owner/name (checkout.ProjectPath).
def project_path:
  sub("/$"; "") | sub("\\.git$"; "")
  | if test("://") then (sub("^[^:]*://"; "") | if test("/") then sub("^[^/]*/"; "") else "" end)
    elif test("^[^/:]+:.") then sub("^[^/:]+:"; "")
    else . end
  | gsub("^/+|/+$"; "");

# base, dir: a slash path's last segment and what is before it (path.Base,
# path.Dir).
def base: if . == "" then "." else (sub("/+$"; "") | if . == "" then "/" else split("/") | last end) end;
def dir: if test("/") then (sub("/[^/]*$"; "") | if . == "" then "/" else . end) else "." end;

# repository_name(group): a repository's name as its documents carry it, its
# path below the program's group (program.RepositoryName).
def repository_name($group):
  . as $repo | ($repo | project_path) as $p
  | if $p == "" then ($repo | sub("\\.git$"; "") | base)
    elif $group == "" or $group == "." then ($p | base)
    elif ($p | startswith($group + "/")) then $p[($group | length) + 1:]
    else $p end;

# web_of: a repository's page on its forge from a URL an SRD writes, an
# https one as it is, an scp one rewritten, without .git; empty for one no
# browser opens.
def web_of:
  trim | sub("\\.git$"; "")
  | if startswith("git@") and (ltrimstr("git@") | test("^[^/:]+:")) then (ltrimstr("git@") | capture("^(?<h>[^:]+):(?<p>.*)$") | "https://\(.h)/\(.p)") else . end
  | if startswith("https://") or startswith("http://") then . else "" end;

# origin_web: a checkout's configured origin as its page on the forge, only
# https (originWeb).
def origin_web:
  trim | sub("\\.git$"; "")
  | if startswith("git@") and (ltrimstr("git@") | test(":")) then (ltrimstr("git@") | capture("^(?<h>[^:]*):(?<p>.*)$") | "https://\(.h)/\(.p)") else . end
  | if startswith("https://") then . else "" end;

# blob_base(web_base): where a forge shows a checkout's files, from its
# origin, under the settings' web base when one is set (blobBase).
def blob_base($web_base):
  origin_web as $o
  | ($web_base | trim | sub("/$"; "")) as $b
  | (if $b != "" and $o != "" then $b + "/" + ($o | project_path) else $o end)
  | if . == "" then "" else . + "/blob/HEAD/" end;

# Days, as YYYY-MM-DD, and the seconds since the epoch.
def day_seconds: . + "T00:00:00Z" | fromdateiso8601;
def seconds_day: strftime("%Y-%m-%d");

# iso_weeks(y): how many ISO weeks a year has.
def iso_weeks($y): ("\($y)-12-28" | day_seconds | strftime("%V") | tonumber);

# week_monday(y; w): the Monday of ISO week w of year y.
def week_monday($y; $w):
  ("\($y)-01-04" | day_seconds) as $jan4
  | ($jan4 | gmtime | .[6]) as $wd
  | $jan4 - ((($wd + 6) % 7) * 86400) + (7 * ($w - 1) * 86400);

# parse_week(year): a week as 2026-W43, or W45 in year, as [y, w]; null
# when it reads as no week.
def parse_week($year):
  trim as $s
  | (($s | capture("^(?<y>[+-]?[0-9]+)-W(?<w>[+-]?[0-9]+)") | [(.y | tonumber), (.w | tonumber)])
     // (if $year == 0 then null else ($s | capture("^W(?<w>[+-]?[0-9]+)") | [$year, (.w | tonumber)]) end)) as $yw
  | if $yw == null then null
    elif $yw[1] < 1 or $yw[1] > iso_weeks($yw[0]) then null
    else $yw end;

# program_sprint: the program's sprint (GH-351) from what holds its sprint
# setting, control/policy.yaml or the timeline's facts: whether it sets one,
# its length, the weekday it and each week start on, start_offset, the days
# from Monday to that weekday, and whether a sprint is named by number or by
# date, its last day (GH-399); three weeks from Monday, by number, without one.
def program_sprint:
  ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"] as $weekdays
  | ((.sprint? // {}) | if type == "object" then . else {} end) as $s
  | ($s.start_weekday // "monday") as $d
  | {set: ($s != {}), length_days: ($s.length_days // 21), start_weekday: $d, start_offset: ($weekdays | index([$d]) // 0), naming: ($s.naming // "number")};

# is_day: whether a text is a day, YYYY-MM-DD.
def is_day: test("^[0-9]{4}-[0-9]{2}-[0-9]{2}$") and ((try (day_seconds | seconds_day) catch null) == .);

# week_first(sprint): the first day of the program's week a day is in, in
# seconds both.
def week_first($sprint): . - ((((gmtime | .[6]) + 13 - $sprint.start_offset) % 7) * 86400);

# week_close: the days from a week's first day to the one it closes on, its
# last, or the Friday before when that is a weekend's.
def week_close: 6 - ([(.start_offset + 6) % 7 - 4, 0] | max);

# week_name(sprint): the program's week a day is in, named for the ISO week
# its first day is in, YYYY-Www, or, by date, for the day it closes on, so a
# sprint's last week has the sprint's name.
def week_name($sprint):
  if $sprint.naming == "date" then day_seconds | week_first($sprint) + ($sprint | week_close) * 86400 | seconds_day
  else day_seconds - $sprint.start_offset * 86400 | strftime("%G-W%V") end;

# period_weeks(sprint): the weeks of a period {start, end}, as their names:
# where the program sets its sprint, the weeks that start in it, so one
# dated before the setting keeps the weeks it had.
def period_weeks($sprint):
  (.end | week_name($sprint)) as $to
  | (if $sprint.set then .start | day_seconds + 6 * 86400 | seconds_day | week_name($sprint) else .start | week_name($sprint) end) as $from
  | {from: ([$from, $to] | if $sprint.set then min else .[0] end), to: $to};

# last_workday: the day a period closes on, the Friday before when its last
# day is a weekend's.
def last_workday: (((gmtime | .[6]) + 6) % 7) as $d | if $d > 4 then . - ($d - 4) * 86400 else . end;

# day_range(sprint): a range with a day in it (GH-399), as {start, end}: a
# sprint named for its last day, 2026-12-08, which starts the set length
# before, or a horizon from one day to another, 2026-12-02..2027-01-26, either
# of which may be an ISO week instead. Where sprints are named by date, a first
# day that one closes on names that sprint, and the horizon starts with it.
def day_range($sprint):
  def week_first_day: parse_week(0) | if . == null then null else week_monday(.[0]; .[1]) + $sprint.start_offset * 86400 end;
  def sprint_first: week_first($sprint) - ($sprint.length_days - 7) * 86400;
  split("..") as $parts
  | (if ($parts | length) == 1 then $parts[0] | day_seconds | sprint_first
     elif ($parts[0] | is_day) then $parts[0] | day_seconds
       | if $sprint.naming == "date" and . == week_first($sprint) + ($sprint | week_close) * 86400 then sprint_first else . end
     else $parts[0] | week_first_day end) as $start
  | (if ($parts | last | is_day) then $parts | last | day_seconds
     else $parts[1] | week_first_day | if . == null then null else . + 6 * 86400 | last_workday end end) as $end
  | if $start == null or $end == null or $end < $start then null else {start: ($start | seconds_day), end: ($end | seconds_day)} end;

# week_range(sprint): a sprint's weeks, 2026-W43..W45, 2026-W52..2027-W02, or
# 2026-W43, as {start, end}, the first day of the first and the last working
# day of the last, Monday and Friday by default, or a range of days; null when
# it does not read (timeline.ParseWeekRange).
def week_range($sprint):
  (if type == "string" then . else "" end | trim) as $s
  | if any($s | split("..")[]; is_day) then $s | day_range($sprint) else
  ($s | index("..")) as $i
  | (if $i == null then [$s, null] else [$s[:$i], $s[$i + 2:]] end) as $parts
  | ($parts[0] | parse_week(0)) as $first
  | if $first == null then null
    else
      (if $parts[1] == null then $first
       else ($parts[1] | parse_week($first[0])) as $last
         | if $last == null then null
           elif ($parts[1] | contains("-W") | not) and $last[1] < $first[1] then
             (if $last[1] > iso_weeks($first[0] + 1) then null else [$first[0] + 1, $last[1]] end)
           else $last end
       end) as $last
      | if $last == null then null
        else (week_monday($first[0]; $first[1]) + $sprint.start_offset * 86400) as $start
          | (week_monday($last[0]; $last[1]) + ($sprint.start_offset + 6) * 86400 | last_workday) as $end
          | if $end < $start then null else {start: ($start | seconds_day), end: ($end | seconds_day)} end
        end
    end end;

# milestone_titles(policy): the milestones whose dates the releases need, each
# one named by a title, and, where the program sets its sprint, every one.
def milestone_titles($policy):
  ($policy | program_sprint) as $sprint
  | [(.releases // [])[] | .release.publication.milestone // "" | tostring | select(. != "" and ($sprint.set or week_range($sprint) == null))] | unique[];

# go_json: JSON text as Go's encoder writes it, <, >, and & escaped.
def go_escape: gsub("<"; "\\u003c") | gsub(">"; "\\u003e") | gsub("&"; "\\u0026");

# kind_of: the hierarchy kind a document id's prefix names; objNNN is an
# initiative (hierarchy.KindOf).
def kind_of:
  if startswith("obj") then "initiative"
  elif test("^th[0-9]") then "theme"
  elif test("^in[0-9]") then "initiative"
  elif test("^ep[0-9]") then "epic"
  elif test("^ft[0-9]") then "feature"
  elif test("^st[0-9]") then "story"
  else "" end;

# linked_id: the document id a pinned URL names, its file's base name
# without its fragment or extension.
def linked_id: sub("#.*$"; "") | base | sub("\\.(md|yaml)$"; "");

# url_ref: a pinned file URL's project, ref, path, and anchor; null when it
# is no OWNER/REPO/blob/ URL (links.Parse).
def url_ref:
  trim
  | (capture("^(?<scheme>[A-Za-z][A-Za-z0-9+.-]*)://(?<host>[^/?#]+)(?<path>[^?#]*)(\\?[^#]*)?(#(?<anchor>.*))?$") // null) as $u
  | if $u == null then null
    else ($u.path | ltrimstr("/") | split("/")) as $seg
      | if ($seg | length) < 4 or $seg[2] != "blob" then null
        else ($seg[3:] | join("/")) as $rest
          | (($rest | index("/docs/")) as $i
             | if $i != null and $i > 0 then [$rest[:$i], $rest[$i + 1:]]
               elif ($rest | index("/")) != null then [$rest[:($rest | index("/"))], $rest[($rest | index("/")) + 1:]]
               else [$rest, ""] end) as $rp
          | if $seg[0] + "/" + $seg[1] == "/" or $rp[0] == "" or $rp[1] == "" then null
            else {host: $u.host, project: ($seg[0] + "/" + $seg[1]), tag: $rp[0], path: $rp[1], anchor: ($u.anchor // "")} end
        end
    end;

# lines: a body's lines, as bufio.Scanner reads them.
def lines: split("\n") | map(sub("\r$"; "")) | if length > 0 and last == "" then .[:-1] else . end;

# links: the Blocked-by, Blocks, Depends-on, Relates-to, Duplicates, and
# Implements lines of an issue body, each {kind, target} (links.ParseLinks).
def links:
  [lines[] | trim as $l
   | first(("Blocked-by", "Blocks", "Depends-on", "Relates-to", "Duplicates", "Implements") as $k
           | select($l | startswith($k + ":")) | {kind: $k, target: ($l[($k | length) + 1:] | trim)})];

# sprint_goal: a Sprint Goal's marker as {release, serves}, null for an
# issue that is none (sprintgoal.Parse).
def sprint_goal:
  def fields: (split("-->")[0] | [splits("[ \t\n\r]+") | select(. != "") | select(contains("=")) | capture("^(?<k>[^=]*)=(?<v>.*)$") | {key: .k, value: .v}] | from_entries);
  gsub("<!-- (sdlc-manager|sprint-weaver|sdlc-workflows) goals "; "<!-- goals ")
  | if contains("<!-- goals sprint-goal ") then
    (split("<!-- goals sprint-goal ")[1] | fields) as $f
    | {release: ($f.release // ""), serves: (if ($f.serves // "") == "" then [] else ($f.serves | split(",")) end)}
  elif contains("<!-- goals objective=") then
    split("<!-- goals objective=")[1] as $rest
    | ($rest | (index(" ") // length)) as $sp
    | ($rest[$sp + 1:] | fields) as $f
    | {release: ($f.release // ""), serves: [$rest[:$sp]], legacy: true}
  else null end;

# sprint_backlog: the story ids a Sprint Goal's Sprint Backlog lists, the
# first word of each item (sprintgoal.SprintBacklog).
def sprint_backlog:
  if contains("## Sprint Backlog") | not then []
  else .[(index("## Sprint Backlog") + 17):] | split("\n")
    | reduce .[] as $line ({done: false, out: []};
        if .done then . else ($line | trim) as $l
          | if ($l | startswith("## ")) or ($l | startswith("<!--")) then .done = true
            elif ($l | startswith("- ")) then (($l[2:] | [splits("[ \t]+")] | map(select(. != ""))) as $f | if ($f | length) > 0 then .out += [$f[0]] else . end)
            else . end end)
    | .out
  end;

# version_key: a release's numbers, so 01.2 sorts before 01.10, and a number
# before a date.
def version_key: split(".") | map(tonumber? // .);
