<!-- Copyright (c) 2026 Nokia -->
<!-- SPDX-License-Identifier: BSD-3-Clause -->
# Semantic Navigation Tags

A semantic navigation tag is a short uppercase word at the start of a
comment that says what a reader will find there: the chapter a long file
opens, a decision the code must not undo, an invariant it must keep, the
boundary it may not cross. The tags are ordinary comments: no compiler
reads them, and they carry no schema, so the corpus gate takes one for a
comment and not for a marker. One editor preset turns them into a
navigable index of the repository: VS Code's
[Todo Tree](https://marketplace.visualstudio.com/items?itemName=Gruntfuggly.todo-tree)
lists every tag in the workspace by file and by tag, so a reader can walk
this process instead of searching for it.

This page is the standard. It gives the tag set, the syntax, where a tag
earns its place, and the Todo Tree preset that finds them.

## The tag set

Table 1: The standard tags.

| Tag | Use it for | Example |
|---|---|---|
| `BOOK` | A chapter marker: the file, or the part of it, a reader skips to | `// BOOK: the merge gate (srd045 R6.8)` |
| `INVARIANT` | Something the code below must never break, with the scope in parentheses when it is not the file | `// INVARIANT(parser): line numbers stay stable` |
| `DECISION` | A choice made here, and why, that a later reader would otherwise undo | `// DECISION: the schema is read once (eng06)` |
| `BOUNDARY` | The edge of what this code owns, so a reader knows not to reach past it | `// BOUNDARY: the critic is spec-corpus, never in-process` |
| `PERF` | A performance constraint the code was shaped for | `<!-- PERF: one pass over the corpus (GH-564) -->` |
| `EXTEND` | The seam a later change is expected to take | `// EXTEND: a new marker kind joins this table` |
| `TODO` | Work knowingly left undone, with what would finish it | `// TODO: drop the staging filter (GH-588)` |
| `FIXME` | A known defect, with the edge case it breaks on | `// FIXME(quotes): a marker inside a fence` |

A repository may add an uppercase tag of its own, in the same form, when
it marks something the standard set cannot: `RUST` and `GO` for language
specific notes, `MIGRATION` for a step of a move, `SECURITY` for a review
point. Declare the tag in the repository's own guide, or in the guide this
release ships, and add it to `todo-tree.general.tags` (below), or the
editor will not show it.

`QUESTION` is for a person, not for the repository: a question to the
owner that belongs to a conversation. It is uppercase, so the corpus gate
ignores it like any other tag, but it is never committed. Keep it out of
the repository's settings and out of a review; add it to your own user
settings if you want to see your own while you work. An agent never writes
one into a file.

## Syntax

A tag is one line, at the start of a comment of its own:

```text
// TAG: text                    a line comment in source code
// TAG(scope): text             a scope names what the tag applies to
<!-- TAG: text -->              an HTML comment in Markdown
<!-- TAG(scope): text -->       the same, with a scope
```

The tag is uppercase, and the word is followed by `:` directly, or by a
scope in parentheses and then `:`. A scope is free text with no `)` in it:
a component, a file, a requirement, a function, whatever bounds the claim.

Four rules decide where a tag may go:

1. A tag begins a line, after any indentation, with nothing before it. A
   tag after code on the same line is not found.
2. Only `//` in source code, and only `<!-- -->` in Markdown. A tag in a
   block comment (`/* */` or `/** */`) is not found.
3. Never in a doc comment: `///` in Rust, `//!` at the top of a module, and
   the `/** */` forms are published API documentation. They describe what
   the item is for the caller, and a `TODO` or a `DECISION` there becomes
   part of the public documentation of the API. Put the tag on the `//`
   line above it.
4. In Markdown, the comment is on a line of its own, and never inside a
   fenced code block: a tag inside a fence is an example, and the corpus
   gate and the editor both read it as text.

The standard tag set, as one regular expression for a tool that takes one:

```text
^\s*(//|<!--)\s*(BOOK|INVARIANT|DECISION|BOUNDARY|PERF|EXTEND|TODO|FIXME)(\([^)]*\))?:
```

The expression is case sensitive. The leading `^\s*` is what keeps the
doc comments out, and it is not optional: `///` holds `//` one character
in, so a pattern that may start at any position finds the tag in
`/// BOOK: ...` and in `//! BOOK: ...` alike, while one anchored to the
line's start finds `// BOOK:` and neither of those. A tool that finds a
repository's own tags as well replaces the tag group with its own.

## Markdown documents and the corpus gate

The corpus gate reads a `docs/` corpus with the reader and critic the
release ships, and it takes the uppercase tags of this page as navigation,
not as structure: `<!-- BOOK: ... -->`, `<!-- INVARIANT(scope): ... -->`,
and the rest, on a line of their own and outside a fence, pass the backlog
check and the corpus audit with no finding. They are not marker tags and
they carry no schema, so a tag of a repository's own passes the same way.

The marker tags of the corpus format are lowercase, and they are checked:
`<!-- field: ... -->`, `<!-- req: ... -->`, `<!-- ac: ... -->`, and the
rest must name a field or a record kind the document's schema declares. An
unknown lowercase marker, or a malformed one, still fails the gate. A
capitalized word is a navigation tag and a lowercase one is structure;
there is no third case, so never write a marker in capitals and never
invent a lowercase one.

Two things follow for Markdown. A tag goes on a line of its own, at the
start of the line, so the reader sees a comment and not a marker above a
heading. And a tag in prose is text the reader copies into the section's
body: it passes the gate, but it lands in what the document says, so keep
it out of a paragraph.

## Signal to noise

A tag is a promise that a reader will act on it, and a file full of
promises is a file nobody reads. Five rules keep the signal high:

1. Two to five tags in a major file. A file that wants twenty wants a
   `BOOK` chapter marker and a document under `docs/`.
2. Every tag cites its ground: an `ARCHITECTURE.md` decision, an
   `eng0X` document, a requirement item (`srd045 R6.8`), a story or issue
   (`GH-564`), or the section of the corpus it rests on. A tag with no
   citation is an opinion.
3. One line. If the note needs a paragraph, it belongs in the comment
   above or in the document the tag cites.
4. Never restate the code. `// TODO: fix the bug` and
   `// INVARIANT: the loop loops` say nothing the line below does not.
5. A `TODO` and a `FIXME` leave when the work does. They are not a
   changelog and not a wish list; a stale one teaches a reader to ignore
   the tree.

Table 2: A tag that earns its place, and one that does not.

| Tag | Why |
|---|---|
| `// DECISION: the archive is built from the tag, never the tree (eng03)` | Names a decision, its ground, and what a later reader would undo without it |
| `// TODO: improve performance` | Names no work, no ground, and no way to tell that it is done |

## The VS Code Todo Tree preset

Install `Gruntfuggly.todo-tree`, then put this in the repository's
`.vscode/settings.json`, so every clone of the repository reads the tags
the same way. It is the standard set, the standard expression, a codicon
and a theme colour per tag, and the directories whose files hold none:
build output, the vendored release, the tracking records, and data.

```json
{
  "todo-tree.general.tags": [
    "BOOK",
    "INVARIANT",
    "DECISION",
    "BOUNDARY",
    "PERF",
    "EXTEND",
    "TODO",
    "FIXME"
  ],
  "todo-tree.regex.regex": "^\\s*(//|<!--)\\s*($TAGS)(\\([^)]*\\))?:",
  "todo-tree.regex.regexCaseSensitive": true,
  "todo-tree.general.statusBar": "tags",
  "todo-tree.filtering.excludeGlobs": [
    "**/node_modules/**",
    "**/target/**",
    "**/.sdlc-workflows/**",
    "**/status/**",
    "**/data/**"
  ],
  "todo-tree.highlights.customHighlight": {
    "BOOK": { "icon": "$(book)", "iconColour": "charts.blue" },
    "INVARIANT": { "icon": "$(lock)", "iconColour": "charts.red" },
    "DECISION": { "icon": "$(law)", "iconColour": "charts.purple" },
    "BOUNDARY": { "icon": "$(stop)", "iconColour": "charts.orange" },
    "PERF": { "icon": "$(dashboard)", "iconColour": "charts.yellow" },
    "EXTEND": { "icon": "$(extensions)", "iconColour": "charts.green" },
    "TODO": { "icon": "$(checklist)", "iconColour": "charts.foreground" },
    "FIXME": { "icon": "$(bug)", "iconColour": "charts.red" }
  }
}
```

Table 3: What each setting does.

| Setting | Why |
|---|---|
| `todo-tree.general.tags` | The tag list the expression's `$TAGS` expands to; grouping by tag needs it |
| `todo-tree.regex.regex` | The standard expression, with `$TAGS` kept so the tags above fill it in |
| `todo-tree.regex.regexCaseSensitive` | Uppercase is the convention; a lowercase marker is corpus structure and no tag |
| `todo-tree.general.statusBar` | The status bar counts the tags by name, so a new `TODO` is visible before review |
| `todo-tree.filtering.excludeGlobs` | Build output and the ignored directories hold no tag a person wrote |
| `todo-tree.highlights.customHighlight` | A codicon and a theme colour per tag, so a tag reads at a glance in light and dark themes |

The icons are codicons; the colours are the VS Code theme colours
(`charts.*`), which a codicon supports in both themes. An octicon instead
of a codicon takes a hex colour, and loses the theme's.

### macOS

Todo Tree finds `ripgrep` itself, and on macOS a VS Code started from the
Dock does not inherit the shell's `PATH`, so it finds no Homebrew
`ripgrep` and the tree stays empty. Point it at the binary, `/opt/homebrew/bin/rg`
on Apple silicon and `/usr/local/bin/rg` on Intel:

```json
{
  "todo-tree.ripgrep.ripgrep": "/opt/homebrew/bin/rg"
}
```

`todo-tree.filtering.passGlobsToRipgrep` stays at its default of `true`,
so the excludes above reach `ripgrep` rather than filtering its output.
`ripgrep` honours `.gitignore`, which already covers the vendored release
and the tracking records in most repositories; the excludes above keep the
tree right where it does not.

## At review

A review reads the tags a change adds and keeps the ones it finds, and
refuses four things: a tag inside a `///`, `//!`, or `/** */` doc comment;
a committed `QUESTION`; a tag that cites nothing; and a `TODO` or a
`FIXME` whose work the change finished without removing it. A file whose
tags a change moves keeps them where they still tell the truth.
