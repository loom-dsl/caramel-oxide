---
id: eng09-the-tree-audit
title: "The Tree Audit of caramel-oxide/v0.20261206.0"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: introduction -->
## Introduction

This is the audit that st043-the-tree-is-audited R1 and R2.1 ask for, over the tree of caramel-oxide/v0.20261206.0, the one release, tagged on 2026-12-06. It lists each private repository, person, customer, and path on a machine that a file names, and each link that a reader without access cannot open (R1.1). It lists each file that comes from elsewhere with its licence (R1.2). For each kind it recommends to reword the finding here or to leave the file out of the copy, and it says what becomes of the tests that read `.sprint-weaver/` and `status/` (R1.3). The owner decided on each kind on 2026-12-16 (R2.1), and the rewordings are #398 to #402, each closed before st044-the-public-copy begins. The check that keeps a decided name out of the copy is st043 R2.2, filed as caramel-oxide#382.

The audit reads the tree and not the history, which the copy does not carry. `status/` is left out of the copy, as in air-apparent's copy (in020 R3.4), and `.sprint-weaver/` is audited as a file from elsewhere. That leaves 740 of the tag's 1682 files, and the counts of the kinds are over those 740.

<!-- section: method -->
## Method

The audit was run on 2026-12-16 over the tag, with no checkout of it, by `git grep <pattern> caramel-oxide/v0.20261206.0 -- ':(exclude).sprint-weaver' ':(exclude)status'`. A count of files is `git grep -l`, and a count of lines is `git grep -h`. A repository's name is matched as a whole word, and case counts unless the kind says otherwise. The visibility and licence of each repository were read from the GitHub API that day by `gh api repos/<owner>/<repo>`. mesh-intelligence has 23 repositories, all private.

Each file is put in one of four areas:

- docs: under `docs/`.
- root: `README.md`, `AGENTS.md`, and `install.sh`.
- tests: under a `tests/` directory, a `tests.rs` file, or a fixture.
- code: the rest, mostly `chooser/src`, `crates/*/src`, and `xtask/src`.

A file can hold findings of more than one kind. The kinds overlap where a link names the organization (kinds 1 and 9) or a repository of a customer (kinds 3 and 4).

<!-- section: kind-1-the-organization -->
## Kind 1: the private organization `mesh-intelligence`: 82 files, 318 lines

Table 1: Where `mesh-intelligence` is named.

| area | files |
| --- | ---: |
| docs | 47 |
| root | 3 |
| code | 6 |
| tests | 26, of them 18 vendored Loom 2.0 files |

Table 2: The files with the most lines.

| file | lines | what |
| --- | ---: | --- |
| `crates/caramel-oxide/tests/rest_client/recorded.json` | 70 | each request target is `/repos/mesh-intelligence/caramel-oxide/...`; the replies already use `o/r` |
| `chooser/src/repository.rs` | 35 | unit tests of the parsing of a repository's URL, all over `mesh-intelligence/tpm` |
| `docs/specs/test-suites/test-rel99.0-fixture-sweep.md` | 14 | the suite's source repository, and the loom-specification issues of its gaps |
| `docs/engineering/eng04-two-engines-over-a-release.md` | 14 | the runs of both engines over a sprint-weaver release, and the issues they cite |
| `README.md` | 11 | the install commands, the canary list, the program's repositories |
| `chooser/src/commands/tests.rs` | 7 | tests whose origin is `git@github.com:mesh-intelligence/tpm.git` |
| `docs/ARCHITECTURE.md`, `docs/specs/software-requirements/srd024-the-tool-kinds.md`, `docs/engineering/eng05-two-engines-in-one-repository.md` | 6 each | issues and documents of tpm, loom-specification, and the Go engine |

The qualified names are, most first: `mesh-intelligence/tpm` (110 times, with its `.git` remotes), `mesh-intelligence/caramel-oxide` (93), `mesh-intelligence/loom-specification` (41), `mesh-intelligence/air-apparent` (26), `mesh-intelligence/declarative-agents` (23, air-apparent's former name), `mesh-intelligence/sdlc-manager` (14, sprint-weaver's former name), and `mesh-intelligence/tpm-reports` (9).

**Recommendation:** reword. Tests and fixtures name `o/r` or `owner/repo`, as the replies of recorded.json already do; recorded.json is recorded again rather than edited by hand. The code that runs against a repository is kind 2. The docs say "the program" or name the repository without its organization. A doc whose subject is the program's own work, such as eng04 to eng08, is a candidate for leaving out instead (kind 3).

**Owner's decision (2026-12-16):** reword. #398 rewords the code and its tests, and #399 the documents. The 18 vendored Loom 2.0 files are reworded in loom-specification and taken again at its next release, not edited here.

<!-- section: kind-2-code-that-runs-against-a-private-repository -->
## Kind 2: code that runs against a private repository: 6 files

These files do not only name a private repository: they fetch from it, publish to it, or write it into a host's configuration. A reader of the copy who runs them fails, or writes a name they cannot use.

Table 3: The code that runs against a private repository.

| file | what it does |
| --- | --- |
| `install.sh` | downloads the release from `REPOSITORY=mesh-intelligence/caramel-oxide`, writes `CANARY_LIST='["mesh-intelligence/tpm"]'` as the list where none was, and prints `gh api repos/mesh-intelligence/air-apparent/contents/install.sh` as the Go engine's installer |
| `xtask/src/release.rs` | publishes to `REPOSITORY: &str = "mesh-intelligence/caramel-oxide"`, and writes the release notes' install command for it |
| `xtask/src/vendor.rs` | re-vendors Loom 2.0 from `mesh-intelligence/loom-specification` at `loom-specification/v2.0.0`, from `../loom-specification` by default |
| `crates/caramel-oxide/tests/loom-specification/pin.yaml` | records that repository, tag, and commit; `cargo xtask ci` checks the vendored files against its SHA-256 sums with no access to the repository |
| `xtask/src/compare/mod.rs` | `cargo xtask compare` runs the suite of a sprint-weaver checkout, `../sprint-weaver` by default, and its release under `~/.local/share/sprint-weaver` |
| `xtask/src/compare/suite.rs` | names `github.com/mesh-intelligence/declarative-agents` in its refusals when that checkout or its cache is missing |

**Recommendation:** reword, each by its own rule. `install.sh` and `xtask/src/release.rs` name the repository of the copy and write no canary list by default. `vendor.rs`, `pin.yaml`, and `compare` are the maintainer's tools over sources a reader of the copy does not have: their names stay, their refusals say that the source is private, and the copy's README says the same.

**Owner's decision (2026-12-16):** reword, each by its rule: #398. Since the tag, `cargo xtask applications` reads the applications' checkouts too, and takes the rule of `compare`.

<!-- section: kind-3-the-other-private-repositories -->
## Kind 3: the program's other private repositories, by name: 181 files, 1096 lines

Table 4: Where each is named.

| repository | files | docs | root | code | tests |
| --- | ---: | ---: | ---: | ---: | ---: |
| `air-apparent` | 70 | 48 | 3 | 11 | 8 |
| `sprint-weaver` | 63 | 39 | 2 | 5 | 17 |
| `loom-specification` | 61 | 43 | 2 | 7 | 9 |
| `tpm` | 54 | 37 | 3 | 7 | 7 |
| `sdlc-manager` (sprint-weaver before 2026-12-05) | 51 | 32 | 2 | 12 | 5 |
| `declarative-agents` (air-apparent's former name, and the public Nokia-Bell-Labs repository) | 31 | 11 | 1 | 1 | 18 |
| `coding-agent-demo` (gone: the API answers 404) | 27 | 0 | 1 | 0 | 26 |
| `kernel-of-truth` | 11 | 10 | 1 | 0 | 0 |
| `writing-manager` | 10 | 10 | 0 | 0 | 0 |
| `loom-examples` | 10 | 10 | 0 | 0 | 0 |
| `loom-dsl` (an organization, private, holding a private air-apparent) | 10 | 9 | 1 | 0 | 0 |
| `tpm-reports` | 6 | 2 | 0 | 1 | 3 |
| `sdlc-manager-rig`, `paperkit`, `substack` | 3 each | 2 or 3 | 0 or 1 | 0 | 0 |
| `performance-optimization`, `software-factory` | 2 each | 2 | 0 | 0 | 0 |
| `petar-djukic/autogenic-systems` (the API cannot resolve it) | 2 | 0 | 0 | 0 | 2 |
| `agentic-applications-book`, `agentic-coding-book` | 1 each | 1 | 0 | 0 | 0 |

The repositories of a customer are kinds 4 and 5. `agent-kernel`, named in 140 files, is the command whose contract caramel-oxide keeps, not a repository, and is not counted.

The names fall in two groups. `air-apparent`, `sprint-weaver`, `sdlc-manager`, `loom-specification`, and `tpm` name what the engine is compared with, runs, and is specified by. The code names them in its interface: the choosing program starts `air-apparent` and writes that name into the canary's log (`chooser/src/engine.rs`), and it moves `.sprint-weaver` and `.sdlc-manager`. A change of such a name is a change of the interface. The rest are named only in docs about the program's work, such as the roll of eng06 and the list of the other repositories in eng05. In tests, 28 of the 64 files are the vendored Loom 2.0 files, where `coding-agent-demo` is the name of an application in 25 fixtures.

**Recommendation:** reword the first group with judgement and leave the second out. The first group's names stay as the names of programs, and lose their organization and their links (kinds 1 and 9). The vendored fixtures are not edited here, since they are checked against their pin, and `coding-agent-demo` stays in them as an application's name. The second group's names are in eng04 to eng08, the records of the program's work, which the copy can leave out. They are also in 26 epics, stories, and features and in four other documents (ARCHITECTURE, srd018, README, and AGENTS), which the corpus needs, so those are reworded rather than left out. `tpm-reports` is in the choosing program's tests too.

**Owner's decision (2026-12-16):** keep the five programs' names, without their organization and their links. Leave eng04 to eng08 out of the copy, and reword the rest: #399 for the documents, and #398 for `tpm-reports` in the choosing program's tests. The epics, stories, and features that name the second group stay, since the corpus needs them, among them ep007, st044, and ft001. They are reworded rather than left out.

<!-- section: kind-4-cohere-and-its-demo -->
## Kind 4: Cohere and the program's demo for it: 16 files

All 16 are docs, and none is code. Case is ignored here.

- `cohere-demo-private`, the private repository of the demo, in 13 files: eng05, eng06, eng08, ep006, ep008, st041, st046, st047, st048, st050, st051, st052, and st053. eng08 shortens it to `CO` in its tables.
- `cohere-demo-data`, its data, in 2 files: eng05 and eng06.
- `Cohere` as the provider whose chat dialect the engine speaks, in 6 files: eng08, ep008, st043, st045, st049, and st052. st052-the-request-words-and-cohere names it in its id and title.

The dialect is public: it is Cohere's published API. The demo is not. The two repository names say that the program builds a demo for Cohere, and what it holds. Whether Cohere is a customer is the owner's to say, and this audit does not decide it.

**Recommendation:** reword `cohere-demo-private` and `cohere-demo-data` to "the chatbot example" and its data, or leave the records that name them out with kind 3's second group. Leave `Cohere` where it names the dialect, unless the owner holds the relationship itself private. Then st052's id and title change too, and so does every reference to it.

**Owner's decision (2026-12-16):** the relationship is private. `cohere-demo-private`, `CO`, `cohere-demo-data`, and the word Cohere leave the files the copy holds, and st052 is renamed: #400. Since the tag, `xtask/src/applications` and the tests of `data_words` name `cohere-demo-private`, and a test names the dialect `provider: cohere`, a value of the applications' format that air-apparent reads too. That value stays until loom-specification names it otherwise.

<!-- section: kind-5-the-defense-repository -->
## Kind 5: `mesh-intelligence-defense`: 3 files

It is named in `README.md`, `docs/engineering/eng05-two-engines-in-one-repository.md`, and `docs/engineering/eng06-the-roll.md`, each in a list of the program's repositories. The name tells a reader that the program has work for defense. No file says more of it: `defense` appears in no other file, and no armed service or government is named.

**Recommendation:** reword: the README drops the name from its list, and eng05 and eng06 drop it or are left out with kind 3's second group.

**Owner's decision (2026-12-16):** reword: #399.

<!-- section: kind-6-nokia -->
## Kind 6: Nokia: 6 files

Table 5: Where Nokia is named.

| file | what |
| --- | --- |
| `docs/constitutions/design.md` | line 5, `Copyright (c) 2026 Nokia`, with `SPDX-License-Identifier: BSD-3-Clause`: a copy of sprint-weaver's template (see "Files from elsewhere") |
| `docs/external-pins.yaml` | `github.com/Nokia-Bell-Labs/declarative-agents: v0.20261121.0`, the release of the format the corpus follows; that repository is public, under BSD-3-Clause |
| `docs/engineering/eng05-two-engines-in-one-repository.md` | line 74, "kernel-of-truth does not move. It changes by Nokia's releases alone." |
| `docs/specs/epics/ep006-every-repository-on-caramel-oxide.md` | line 73, the same |
| `docs/specs/epics/ep009-the-engine-is-released.md` | line 82, the same |
| `docs/specs/stories/st043-the-tree-is-audited.md` | line 28, the problem this audit answers |

The pin and the copyright line name Nokia as the owner of public, licensed work, and the copy has to carry that copyright line (see "Files from elsewhere"). The three prose lines say what kernel-of-truth, a private repository, follows.

**Recommendation:** leave the pin and the copyright line. Reword the three prose lines with kind 3's `kernel-of-truth`, or leave them out with their records. st043 names Nokia only in a problem that this audit closes, and can be left as it is or reworded with the rest.

**Owner's decision (2026-12-16):** leave the pin and the copyright line, and reword the prose lines that the copy keeps, in ep006 and ep009: #399. eng05 is left out with kind 3.

<!-- section: kind-7-persons -->
## Kind 7: persons: 1 person, in 640 files

The only person the tree names is the owner, Petar Djukic, in four ways:

- `Copyright (c) 2026 Petar Djukic. All rights reserved.` with `SPDX-License-Identifier: MIT`, in the header of 639 files, and `Copyright (c) 2026 Petar Djukic` in LICENSE.
- `authors: petar-djukic` in the front matter of 75 docs.
- The account `petar-djukic` in 3 repositories' names: `petar-djukic/go-unix-utils` (public) in eng05, eng06, ep006, ep009, st041, and st042; `petar-djukic/caramel-oxide`, the copy that st044 makes, in ep007 and st044; and `petar-djukic/autogenic-systems`, which a reader cannot open, in two of the vendored Loom 2.0 files (kind 3).

No other person's name, account, or address is in the tree. The e-mail addresses are `git@github.com` in SSH remotes and placeholders under `example.org` and `example.invalid`. Roles such as "Product Owner, Loom engines" name no one.

"All rights reserved" beside an MIT identifier says two things: that no right is given, and that MIT's rights are. LICENSE grants MIT, and the 639 headers are where the two disagree.

**Recommendation:** leave the name, the account, and the authors. Reword the headers to `Copyright (c) 2026 Petar Djukic`, without "All rights reserved", across the repository, as one issue. The 286 vendored Loom 2.0 files keep theirs until loom-specification changes them.

**Owner's decision (2026-12-16):** leave the name, the account, and the authors, and drop "All rights reserved" from the headers: #401.

<!-- section: kind-8-paths-on-a-machine -->
## Kind 8: paths on a machine: 1 file names one person's

`docs/specs/stories/st001-moves-to-loom-dsl.md` line 41 says that the local checkout moves to `~/GITHUB/loom-dsl/caramel-oxide`, the owner's own layout. It is the one path in the tree that belongs to one person's machine.

The rest are no one's:

- `~/.local`, `~/.local/bin`, and `~/.local/share/...` in 11 files: the install prefix that install.sh and sprint-weaver's installer use.
- `/tmp/`, `/opt/`, and `/private/var/...` in 23 files: fixtures of tests, eight of them unit tests under `src/`, and examples in five docs.
- `/home/agents/...` in `xtask/src/compare/tests.rs`: a fixture.

No path names a user's home, such as `/Users/<name>` or `/home/<name>`. No file names a host.

**Recommendation:** reword st001 line 41 to "its local checkout moves with it", or leave st001 out, since it is retired with ep002-move-to-loom-dsl. Leave the rest.

**Owner's decision (2026-12-16):** reword st001 line 41, and leave the rest: #399.

<!-- section: kind-9-links-a-reader-cannot-open -->
## Kind 9: links a reader without access cannot open: 32 files, 154 links

A link here is a `github.com` URL, an SSH remote, or a `gh api repos/...` path to a repository of `mesh-intelligence` or `loom-dsl`.

Table 6: Where the links are.

| area | files | where |
| --- | ---: | --- |
| docs | 23 | 22 of them link tpm's corpus at one of its tags, `corpus/v0.11.0` to `corpus/v0.20261205.0`, 20 times as the `parent:` of an epic or story; ARCHITECTURE links tpm's ARCHITECTURE and srd070 |
| root | 2 | `README.md` (6): the install commands, sprint-weaver's and air-apparent's installers, and `mesh-intelligence/coding-agent-demo/tree/archive/spindle`; `install.sh` (1) |
| code | 3 | `chooser/src/repository.rs` (18, in its unit tests), `xtask/src/compare/suite.rs` (2), `xtask/src/release.rs` (1) |
| tests | 4 | `recorded.json` (70), `chooser/src/commands/tests.rs` (1), `chooser/tests/install.rs` (1), `chooser/tests/starts/home.rs` (2) |

`mesh-intelligence/coding-agent-demo` and `mesh-intelligence/tpm.github.io` do not open even with access: the first is gone, and the second has no site. `loom-dsl/air-apparent` in README line 284 is private, and `loom-dsl` went dark on 2026-11-28.

**Recommendation:** reword. The README's install commands name the copy and say that the Go engine and sprint-weaver are not public. The `parent:` of an epic and the source of a requirement are references the corpus format asks for, so the copy keeps the reference and drops the link: `in020-loom-dsl (tpm)` rather than a URL. Code and tests are kind 1's rewording. The link to the archived spindle branch goes.

**Owner's decision (2026-12-16):** reword: #399 for the documents and the README, and #398 for the code and its tests. A field that the corpus format requires as a pinned URL keeps its link here. #399 lists each such field, and st044's command writes the copy without the links.

<!-- section: files-from-elsewhere -->
## Files from elsewhere, with their licences

Table 7: What the tree holds that it did not write.

| files | from | licence | a copy may carry it |
| --- | --- | --- | --- |
| `.sprint-weaver/`, 894 files | sprint-weaver/v0.20261205.0, from `mesh-intelligence/sprint-weaver`, private | the repository has no LICENSE; 491 files carry `Copyright (c) 2026 Petar Djukic`, MIT; 352 carry `Copyright (c) 2026 Nokia`, BSD-3-Clause, the licence of the public `Nokia-Bell-Labs/declarative-agents`; 51 carry none | not until sprint-weaver has a licence (tpm's in020 R3.4) |
| 6 files outside it, byte for byte sprint-weaver's templates | `.sprint-weaver/templates/`, laid down by its init | `docs/constitutions/design.md` carries Nokia's BSD-3-Clause header; `docs/corpus-charter.yaml`, `docs/engineering/README.md`, and the READMEs of `docs/specs/epics`, `features`, and `stories` carry none | design.md: yes, with BSD-3-Clause's notice; the other five: as `.sprint-weaver/` |
| the managed blocks of `README.md` (lines 268 to 362) and `AGENTS.md` (lines 1 to 16) | sprint-weaver's init and onboard profiles | as `.sprint-weaver/` | as `.sprint-weaver/` |
| `crates/caramel-oxide/tests/loom-specification/v2.0/`, 286 files, and their `pin.yaml` | `mesh-intelligence/loom-specification` at `loom-specification/v2.0.0`, commit 00d15d1, private | the repository has no LICENSE; each of the 286 files carries `Copyright (c) 2026 Petar Djukic. All rights reserved.` and `SPDX-License-Identifier: MIT` | yes, if the owner confirms that MIT is loom-specification's licence: the holder is the owner, and the files carry the notice already |
| `trials/` | outside code, on 2026-12-04 | none to audit | it is not in the release: it left with caramel-oxide#307 on 2026-12-05 |

Nothing else in the tree came from elsewhere. Of the 100 files with no SPDX header, 53 are snapshots of tests, 9 are the Cargo manifests and `Cargo.lock`, and the rest are fixtures the tests here wrote, configuration, and the six template copies above. recorded.json is a recording of agent-kernel against a local server. The model replies of ft002 are scripted here. The crates that `Cargo.lock` names are fetched from crates.io, and the tree holds none of their source. Their licences bind the binaries a release publishes, and not this copy, so they are left to st044.

BSD-3-Clause lets a copy carry a file if the copy keeps the file's copyright notice, the licence's conditions, and its disclaimer. design.md's header names the licence and its holder, and the copy adds BSD-3-Clause's text beside LICENSE, as `LICENSES/BSD-3-Clause.txt`. MIT asks that the notice and the permission travel with the file. LICENSE gives them for the repository's own files and for the vendored Loom 2.0 files, whose holder is the same.

**Recommendation:** leave `.sprint-weaver/`, the five unlicensed template copies, and the two managed blocks out of the copy until sprint-weaver has a licence. The corpus gate runs from `.sprint-weaver/` and reads `docs/corpus-charter.yaml`, so the copy has no corpus gate until then. The copy's README and AGENTS.md keep only their own text. Keep design.md with its notice and BSD-3-Clause's text. Keep Loom 2.0 once the owner confirms its licence.

**Owner's decision (2026-12-16):** leave `.sprint-weaver/`, the five unlicensed template copies, and the two managed blocks out of the copy until sprint-weaver has a licence. Keep design.md, with BSD-3-Clause's text beside it: #401. Loom 2.0 is the owner's to license under MIT, as its headers say, and the copy keeps it.

<!-- section: the-tests-that-read-what-the-copy-leaves-out -->
## The tests that read what the copy leaves out

caramel-oxide#310 decided that a gate fails rather than skips when what it reads is missing. So a test of the copy cannot skip over a missing `.sprint-weaver/`: it either passes without it or is not in the copy.

Table 8: The 18 Rust files of the tag that name `.sprint-weaver`.

| how | files | in the copy |
| --- | --- | --- |
| read the repository's own vendored release | `crates/caramel-oxide/tests/vendored_words.rs`, `rest_client/documents.rs`, `rest_client/program.rs`, `ft002_the_scripted_run/helpers.rs`; `crates/caramel-oxide-cli/tests/ft001_the_verdict/release.rs`, `ft003_the_first_real_tool/words.rs`, `ft004_the_declared_wire/runs.rs`, `ft004_the_declared_wire/talk.rs`, `file_tools/desk.rs`, `install.rs` | fail without it: left out with it, and with the test targets and modules that hold them |
| make a `.sprint-weaver` of their own in a temporary checkout | `chooser/tests/commands.rs`, `chooser/tests/install.rs`, `chooser/src/commands/tests.rs`, `chooser/src/commands/tests/moves.rs` | pass without it: kept |
| name it in a comment only | `crates/caramel-oxide/tests/rest_client/main.rs`, `ft002_the_scripted_run/words.rs`, `crates/caramel-oxide-cli/tests/ft004_the_declared_wire/main.rs` | kept, unless their module is left out |
| the choosing program, which moves a checkout's `.sprint-weaver` when it runs | `chooser/src/commands/moves.rs` | kept: it reads the checkout it runs in, not this tree |

Main has moved since the tag. `crates/caramel-oxide/src/check/names.rs` now holds three `include_str!` reads of `.sprint-weaver/agent-core/tools/machines/` in its unit tests, so a copy without `.sprint-weaver/` fails to compile those tests, not only to run them. A copy made from a later release is audited again for its reads of `.sprint-weaver`. Each such read either moves to a fixture written here or is left out.

`crates/caramel-oxide-cli/tests/ft003_the_first_real_tool/words.rs` line 27 reads `status/reports/2026-12-08-po-1.yaml`, which the copy leaves out with `status/`.

**Recommendation:** one issue makes the suite of the copy pass without `.sprint-weaver/` and `status/`. It moves what the ten readers need into fixtures written here, or names those tests the ones the copy leaves out, and the copy's `cargo xtask ci` runs what remains. The ft003 test reads a report kept as a fixture of its own, rather than one under `status/`.

**Owner's decision (2026-12-16):** one issue makes the copy's suite pass without them: #402.

<!-- section: summary -->
## Summary

Table 9: The kinds, their counts, the recommendations, and the decisions.

| kind | count | recommendation | decision |
| --- | --- | --- | --- |
| 1. the organization `mesh-intelligence` | 82 files, 318 lines | reword | reword: #398, #399 |
| 2. code that runs against a private repository | 6 files | reword each by its rule; the maintainer's tools keep their sources | reword: #398 |
| 3. the other private repositories, by name | 181 files, 1096 lines | keep the five programs' names without links; leave out or reword the records of the program's work | keep the names; leave eng04 to eng08 out; reword the rest: #398, #399 |
| 4. Cohere and its demo | 16 files | reword the demo's repositories; leave the dialect unless the owner holds the relationship private | private: reword all, the format's value aside: #400 |
| 5. `mesh-intelligence-defense` | 3 files | reword | reword: #399 |
| 6. Nokia | 6 files | leave the pin and the copyright; reword the 3 prose lines | as recommended: #399 |
| 7. persons: the owner | 640 files | leave; drop "All rights reserved" from the headers | as recommended: #401 |
| 8. paths on a machine | 1 file | reword st001 or leave it out; leave the standard paths | reword st001: #399 |
| 9. links a reader cannot open | 32 files, 154 links | reword | reword: #398, #399 |
| `.sprint-weaver/`, 5 template copies, 2 managed blocks | 894 files and 7 more | leave out until sprint-weaver has a licence | leave out |
| design.md | 1 file, BSD-3-Clause, Nokia | keep with BSD-3-Clause's text | keep: #401 |
| Loom 2.0 | 286 files, MIT by header | keep once the owner confirms its licence | keep, MIT confirmed |
| `trials/` | not in the release | nothing | nothing |
| `status/` | the tracker | leave out | leave out |
| the tests that read `.sprint-weaver/` or `status/` | 10 and 1 | make the copy's suite pass without them | one issue: #402 |

<!-- section: the-owners-decision -->
## The owner's decision

The owner decided on each kind on 2026-12-16, as each kind's last line records, and took each recommendation but one: the relationship with Cohere is private, so the word Cohere goes as well as its demo's repositories. The owner confirmed that Loom 2.0 is the owner's to license under MIT. eng04 to eng08 are left out of the copy, and the other documents are reworded.

Table 10: The issues of the rewordings.

| issue | kinds |
| --- | --- |
| #398 | 1, 2, 3, and 9 in the code and its tests |
| #399 | 1, 3, 5, 6, 8, and 9 in the documents |
| #400 | 4 |
| #401 | 7, and design.md's BSD-3-Clause |
| #402 | the tests that read `.sprint-weaver/` and `status/` |

Each is closed before st044-the-public-copy begins. The names decided against are those that #382's check looks for, with the format's value `cohere` allowed where the format puts it.

<!-- field: references -->
## References

- st043-the-tree-is-audited, ep007-a-public-copy, and st044-the-public-copy (this repository)
- caramel-oxide#307 (`trials/` leaves), caramel-oxide#310 (the gates fail rather than skip), caramel-oxide#382 (the check of st043 R2.2), caramel-oxide#398 to #402 (the rewordings)
- in020-loom-dsl R3.1 and R3.4 (tpm)
