# Artifact `.md` file format — authoritative spec

The **on-disk contract** for every MD Artifacts vault file. The `mda` engine implements it; every
client (CLI, VS Code extension, TUI, MCP) sees vault content only through the engine.

> **Authority.** This file defines the format; the code implements it. If `mda-core` and this spec
> disagree, that is a bug to reconcile, never a judgement call, and the reconciliation is recorded
> (a fix, or a spec change in the same commit). `parse(serialize(x)) ≅ x` must hold within the
> ceilings stated here.

> **Provenance.** Ported 2026-10-09 from the VS Code extension's `ARTIFACT_FILE_FORMAT.md`
> (`md-artifacts-snippets_and_tools-vscode` @ `b368c20`). §1–§8 describe the same format the extension
> reads and writes today; only the implementation references changed. **§9 and §10 are new** (YAML
> variable bodies, structured values, directives); the decisions they cite (D-2…D-11) were **ruled at
> the engine-port plan's W1 Role A pass 1 (2026-10-09)**. Until the extension cuts over to the
> engine, parity with the extension's behaviour is measured by `conformance/`, not by reading code.
> **§7.6 (lossless layout) and the Obsidian-style frontmatter (§1.1, §1.4, §8.7) were ruled at engine
> W7c (2026-10-19)**: `create(read(f))` loses nothing the format defines, and a file in canonical layout
> is written back byte for byte. Recorded deviations from the extension: `deviates_from_ts` in
> `conformance/manifest.toml`.
> **The defaults fence is ```` ```yaml VKs ```` since engine W7d (2026-10-20, §9)**; ```` ```vks ```` is no
> longer read. **Protocol 3.0 reads no older layout**: no `KEY=value` dialect, no unfenced `vars:` section,
> no `type:` key, no bare body, no migration op (§7.5, §9.6, §11).

> Examples use `~~~` as the outer fence so inner ```` ``` ```` fences render literally. In a real file
> every fence is a standard triple backtick.

### Owners in the engine

| Concern | Module |
|---|---|
| Frontmatter, code fence, `##` blocks, flags, tokens | `mda-core/src/parse/` |
| The `vks` body (both dialects) | `mda-core/src/vks/` (codec) |
| Token substitution and directive resolution (§4.1, §10) | `mda-core/src/render/` |
| Emission | `mda-core/src/serialize/` (`mod.rs`; flags `payload.rs`; the round-trip guard `guard.rs`) |
| Artifact types, directories, per-type properties | `mda-core/src/registry.rs` |
| Language names, fence aliases, file extensions | `mda-core/src/language.rs` |
| Output file names (whole-file types), vault file-name stems, the typed-title stem (§14) | `mda-core/src/naming.rs` |
| Index links and vault-authored relative paths | `mda-core/src/index/` (`LinkResolver::safe_rel_path`, `WikiLink`) |
| Index members (the callout), output conflicts, link healing (§8.2, §8.5, §8.8) | `mda-core/src/index/` (`LinkResolver::members`, `ArtifactIndex::conflicts`, `LinkHealer`), `mda-core/src/edit/heal.rs` (`HealLinks`) |
| Destinations: SugDir candidates, the folder rule (§8.5) | `mda-core/src/delivery/destinations.rs` (`DestinationResolver`) |

Parse and validation failures are reported as **error codes with parameters** (e.g.
`vks.duplicate_key { key, line }`), never as prose. Every code is listed in `mda-ops/src/error.rs` (`ALL_CODES`); the `vks.*` constants
are defined in `mda-core/src/error.rs`, which cannot depend on the ops crate.

---

## 1. Canonical single-block structure

~~~md
---
MDArtifact_Type: Snippet
tags: [tag1, tag2]
---
# Human-readable title
Short explanation

```javascript
const x = <VK-variableName>;
```

vars:
```yaml VKs
VK-variableName: defaultValue
```
~~~

### 1.1 Frontmatter

YAML-*looking* lines between `---` fences at the very start of the file. **It is not parsed as YAML:**
each line is split on its **first** `:`; the key and value are trimmed. The type is resolved first
(the last valid `MDArtifact_Type` wins, else the directory, §5); then **only the keys of that type**
are read (the table below and §5): a key of another type is ignored like any unknown key, and a
model carrying a value the type has no key for is refused on write (`artifact.unrepresentable{field, reason: round_trip}`,
never dropped). Own keys are `<Prefix>_<Property>` (prefix per type, §5); `tags` is shared
and unprefixed. The title and the description are **not** frontmatter
keys: they live in the body (§1.5); a `title:` / `description:` line is an unknown key (LeetCode keeps
its own keys, `LEETCODE_FILE_FORMAT.md`).

| Key | Kind | Notes |
|---|---|---|
| `MDArtifact_Type` | string | **Required in spirit.** Exact, case-sensitive PascalCase match against the registry: `Snippet`, `AIAgentsInstructions`, `Command`, `Template`, `Variables`, `AIPrompt`. Missing or unrecognised → the type derived from the artifact's **directory** (§5). Never a hardcoded default, never a case-insensitive match |
| `Template_Extension`, `Template_FileName` | string | `Template` only (§5.1); single line |
| `AIAgentsIns_Provider`, `AIAgentsIns_Model`, `AIAgentsIns_Version`, `AIAgentsIns_Target` | string | `AIAgentsInstructions` only (§5.2); single line |
| `Command_Env` | string | `Command` only; single line |
| `tags` | inline array or block list | `[a, b]`; brackets optional; split on `,`, trimmed, empties dropped. Or, with an empty value, the following `- item` lines (any indent; one pair of matching quotes stripped; empties dropped) — the form Obsidian's property editor writes (engine only; the extension reads inline arrays). **Emitted as a block list** (W7c) |
| `MDArtifact_Index` | boolean | **only the exact value `true`** is true (§8) |
| `MDArtifact_SugDir` | block list | `Template` and `AIAgentsInstructions` only (and LeetCode, W11; protocol 3.0, W10): the folders a delivered file is suggested into, relative to the client's anchor, first entry = the default (§8.5); read like `tags`, written back unchanged by every rewrite (wire `sugDir`). Variable tokens are allowed in its entries (rendered before the rule, §8.5), never in a title or stem (`<` `>` are illegal stem characters, §14.1) |

There is **no `language` key**: the payload carries its language (the fence info string; `markdown`
for a flags or index payload, or the type's fixed language). A `language:` line is an unknown key.

- **`MDArtifact_Type` is the only type key.** A legacy `type: <lowercase>` line is **not read** — not as
  a fallback, not as a second key. It is an unrecognised line; the other keys still parse, and the type
  falls back to the directory default.
- **`MDArtifact_Index` is emitted** when the model sets it (§8.7). There is no `paths` key (protocol 3.0, W10): destinations come from each member's `MDArtifact_SugDir`.
- The line right after the closing `---` is the title line (§1.5); without a title, a blank line
  after the closing `---` is optional.

### 1.2 Code block

The **first fenced block** after the title and description that is not a ```` ```yaml VKs ```` fence. Its
info string may be a language (`javascript`), `code`, or **empty** (plain text). Trailing whitespace is
trimmed on parse; the emitter trims too. A file may instead delimit its payload with **flags** (§7).

**Fences** *(protocol 3.0, W7)*: one rule everywhere (payload, defaults, flag scanning, `##` sections). A
fence opens on a line of up to 3 spaces, a run of **3 or more backticks**, then the info string; it closes
on a line holding (after up to 3 spaces) a backtick run **at least as long** as the opener's, then only
spaces or tabs. A backtick run in the middle of a line never closes a fence; `~~~` is plain text. An
opener without a closer runs to the end of the file. The writer makes each code fence one backtick longer
than the longest backtick run inside the code (at least 3), so any code can be carried; the
```` ```yaml VKs ```` fence is always exactly three backticks (a vks body cannot hold a run of three). A code block whose
language is `yaml VKs` cannot be written (it would read back as the defaults section):
`artifact.unrepresentable{field: language, reason: round_trip}`. A line breaks only at `\n` (a CR before it is
dropped); a lone CR is not a line break.

**Markdown is flags, everything else is a fence** *(D-118)*: a payload whose language is Markdown (`markdown`, `md` and
their aliases) is always delimited by flags (§7), never by a fence; every other payload is a fenced code block with its
language. A type whose language is fixed to Markdown (`AIPrompt`) therefore always uses flags, whatever a fence's
info string says. The writer turns a model whose blocks are all Markdown into flags (one region, or one named region per block);
a model mixing Markdown and other blocks is refused `artifact.unrepresentable{field: language, reason: round_trip}`. A
note whose payload fence (the file's code fence or a block's, not the ```` ```yaml VKs ```` defaults and not a fence inside
flagged Markdown) carries a Markdown info string, or belongs to a type whose language is fixed to Markdown, is refused on every load and rewrite `artifact.markdown_fence{path}`
and reported as an error by `vault.validate`; it is never read or converted. The parser itself stays pure; the refusal
lives in the operations that load a note, as for `artifact.no_payload`.

### 1.3 Variable defaults

Optional. One form:

A ```` ```yaml VKs ```` fence. It may be preceded by a decorative label line (`vars:`, `vars`,
`### VKs:`, prose); the label is ignored and the fence binds. The fence body is **YAML** (§9). Nothing
else supplies defaults: the pre-W7e `KEY=value` dialect and the unfenced `vars:` section are gone (§9.6).

Keys use the full `VK-` prefix (`VK-host`). Variables are also **auto-detected** from the tokens in the
code (§4), so a defaults section is only needed to supply values. A var that appears only in the
defaults section is kept, after the detected ones.

**Scope** *(protocol 3.0, W9)*: a defaults fence binds by the note's kind (`ArtifactKind::var_scope`).

- **Fragment** kinds (`Snippet`, `Command`, `AIPrompt`) bind defaults **per block only**: a block's fence comes
  **after** its code (after the code fence; for a flag region, in the gap after its `%%MD:end%%`, before the next
  start flag or the end of the note). A one-block note's top-level `vars` are its block's vars; a multi-block note's
  top-level `vars` are `[]` (each block carries its own).
- **WholeFile** kinds (`Template`, `AIAgentsInstructions`) have **one** defaults fence, shared by every region. An index
  note (§8) also has one fence, bound to the member list.
- A fence that binds to no block is refused by every op that loads or rewrites the note, **code**
  `artifact.defaults_unbound{path}`: in a Fragment, a fence before the first `##`, before a single block's code fence, or
  before the first `%%MD:start%%`, and a `##` block (or a one-block note) whose **first** fence is `yaml VKs` followed by a code fence (with no code fence at all the note is `artifact.no_payload`, checked first). A second fence in one block's gap
  (Fragment), or anywhere in a WholeFile or index note, is **code** `artifact.defaults_duplicate{path}` (no first-wins).
  Both are `vault.validate` errors (§11). A `yaml VKs` fence **inside** a flag region is payload (regions are opaque).

### 1.4 Emission rules (single block)

- **Frontmatter key order** (per type; `tags` last, where Obsidian's property editor keeps it):
  `MDArtifact_Type`, `MDArtifact_SugDir`, then the type's own keys (`Template_Extension`,
  `Template_FileName` · `AIAgentsIns_Provider`, `AIAgentsIns_Model`, `AIAgentsIns_Version`,
  `AIAgentsIns_Target` · `Command_Env`), then `MDArtifact_Index`, `tags`. Empty values are
  omitted (`MDArtifact_Type` is always emitted); `MDArtifact_Index` only as `MDArtifact_Index: true`
  (§8.7). `MDArtifact_SugDir` and `tags` are YAML block lists (`tags:` then one `  - item` line each).
  `initialize.types` reports each type's list as `propertyKeys`.
- **Single-line values.** Every string key: every `\r\n` / `\r` / `\n` becomes one space, runs of spaces collapse. A newline would
  otherwise inject a sibling key on re-parse. (Title and description are body text, §1.5, and are never
  collapsed.) A `tags` / `MDArtifact_SugDir` item must not contain `\n` or `\r`
  and must not be wrapped in one pair of matching quotes (the reader strips them); the round-trip guard
  refuses such an item (`artifact.unrepresentable`). A `,` is fine in a block list (W7c).
- **Language on the fence only:** the block's language is written as the fence info string and read
  back from it; the frontmatter never carries it (W6).
- **Plain text** (language empty): a bare ```` ``` ```` fence (longer when the code holds a backtick run, §1.2).
- **Title and description** (§1.5) right after the frontmatter, then a blank line, then the payload;
  without a title the frontmatter is followed by a blank line and the payload.
- **Defaults:** a `vars:` label then a ```` ```yaml VKs ```` fence, emitted **only if** at least one var has
  a non-empty value or a structured value (§9.3). Body per §9.5.
- **Empty whole-file body:** a `Template` / `AIAgentsInstructions` model with empty code is written with an
  **empty fence** (```` ``` ```` then ```` ``` ````, no language), which reads back as one empty block. *(Protocol 3.0;
  was frontmatter only, which §7.5 now refuses as having no payload.)*

### 1.5 Title and description *(protocol 3.0, W7)*

- **Title:** the first line after the closing `---`, when it is `# <text>` (one `#`, one space, non-empty
  text), is the title, verbatim. No blank line may come between: if the first body line is not such an H1,
  the note has no title and no description.
- **Title = file stem** *(W8)*: the title must equal the file's stem (§14.1), compared literally. Reading a
  note whose title differs, or that has none, answers with the warning `artifact.title_mismatch{h1, stem}`
  (`h1` is `""` when absent) in `artifact.read`'s `warnings` and in `vault.validate`. Every write whose outgoing
  H1 is not the target stem is refused `artifact.title_mismatch{h1, stem}` before anything is written — also a
  Variables edit on such a file. `artifact.repair_title {path, expectedHash}` sets the H1 to `# <stem>`: an existing H1 is
  replaced (the description is kept); a note with no H1 gets one right after the frontmatter, followed by a blank line
  when the next line would otherwise become its description, so the rest of the note reads as before. LeetCode exercises follow the same H1 rule (W11; `leetcode.write` refuses, `vault.validate` warns) but `artifact.repair_title` answers them `artifact.unsupported_type`: their H1 is written through `leetcode.write`.
- **Description:** the lines right after the H1 up to, not including, the first blank line, flag line,
  fence opener, or line starting `#` (`##` included), `>`, `-` or `---`; joined with `\n`; may be empty or
  multi-line; opaque text. These lines are never payload, flag-region notes or block text.
- **Writing:** `# <title>`, the description lines, a blank line, the payload. A title with a line break or
  any control character, a description without a title, and a description line that would end the
  description early (blank, or starting with `#`, `>`, `-`, `---`, a fence or a flag) are refused
  `artifact.unrepresentable{field: title|description, reason: round_trip}` — never collapsed. On the wire
  they stay `frontmatter.title` / `frontmatter.description` (read) and `title` / `description` (model).
- `artifact.patch` with `description` edits these body lines. **A title patch is a rename** *(W8)*: the typed
  title's stem (§14.1) must pass the stem rule; equal to the current stem it rewrites the H1 only, otherwise the note
  moves to `<same dir>/<stem>.md` with H1 `# <stem>` in one publish (no clobber, case collisions refused, index links
  warned, never rewritten — §14.2, §14.3). Removing the title while a description exists is refused
  (`artifact.unrepresentable{field: description}`).

---

## 2. Multi-block structure

A file with one or more `## ` (h2) headings each followed by a fenced code block is a **multi-block
file**. Each section is a block.

- Sections split on `## ` **only**; `###`+ stays inside a block. An emitter never writes `## ` inside code.
- The text between a `## Heading` line and the section's code fence is that block's **description**.
  The note's description (§1.5, under the H1) is the file-level description; both may coexist.
- A `## ` line inside a fence is code, never a heading.
- A section may carry its own defaults: a ```` ```yaml VKs ```` fence **anywhere after** its code fence
  (blank lines, a `### VKs:` marker, prose in between are ignored). Per-block vars = tokens detected in
  that block's code, overlaid with that fence's values (code order kept; vks-only keys appended). In a
  Fragment this is the **only** place defaults live (§1.3 Scope): the note's top-level `vars` are `[]`; a fence
  before the first `##` is `artifact.defaults_unbound`, a second fence in one section `artifact.defaults_duplicate`.
- A section whose **first** fence is ```` ```yaml VKs ```` is a pure **sub-set** (Variables files, §3).
- **The same token in two blocks is two separate vars** — block-scoped.

- **Adding and deleting blocks** *(W8)*: `artifact.block.add` appends `## <heading>` + the code fence (a one-block
  note becomes multi-block: its block gets `## <title>` and a copy of the note's description); headings stay unique
  and non-empty. `artifact.block.delete` removes block `index`; deleting down to one block **promotes** it: the note is
  renamed to the remaining heading's stem (§14.1; no rename when it equals the current stem), its heading becomes the
  H1, its description the note's description, and it is written as a one-block note. The rename and the rewrite are one
  step sequence: if the rewrite fails the rename is undone, so the old name and bytes are kept. Only multi-block types
  take block edits.

### 2.1 Emission rules (multi-block)

- **Nothing before the first `##`**: no top-level code fence and no top-level vks fence. The parser
  reads the first fence and first vks fence of the file unconditionally, so emitting one would hoist a
  block's content to file level on re-parse.
- Each block's fence carries its own language (no frontmatter `language`, §1.1).
- **Per block:** `## <heading>`, optional one-line description, blank line, the code fence, then the
  optional defaults fence (same emit-when rule as §1.4).

~~~md
---
MDArtifact_Type: Snippet
---
# API URLs

## Development
Local dev server.

```bash
http://localhost:<VK-port>
```

### VKs:

```yaml VKs
VK-port: "3000"
```

## Production

```bash
https://api.example.com
```
~~~

---

## 3. `MDArtifact_Type: Variables` files

The content **is** the ```` ```yaml VKs ```` fence; there is no code fence. Used for environment variables
and for **variable sets** (§6).

~~~md
---
MDArtifact_Type: Variables
---
# Local services

```yaml VKs
VK-api_url: http://localhost:3000
VK-db_url: mongodb://localhost:27017
```
~~~

- **Shapes**, classified from structure (never from a count):

| Shape | On disk |
|---|---|
| `blank` | frontmatter only (an H1 and description may follow) |
| `flat` | one **untitled** ```` ```yaml VKs ```` fence |
| `sets` | one or more `## Title` + fence — **even one** titled section is `sets` |

- In a Variables file, vars are emitted **unfiltered**: an empty value is a key the user asked to
  record. A `## ` sub-set with no vars still gets an **empty** fence (```` ```yaml VKs ```` + ```` ``` ````),
  or the heading would be dropped on re-parse.
- Top-level keys in a Variables file **may** omit the `VK-` prefix (`API_URL: …`); such a key cannot
  be referenced by a token and is kept as written.

---

## 4. Variable tokens — `<VK-…>`

### 4.1 Plain tokens

- **Grammar:** `<` `/`? `VK-` *hint* `>`, where *hint* is `[A-Za-z][A-Za-z0-9_]*`.
- **The token is the variable name:** `<VK-host>` → `VK-host`. Matching, deduplication and var-set
  matching use the full name, case-sensitive.
- **Closing form `</VK-host>` is the same variable.** Both spellings detect, deduplicate and substitute
  identically.
- **Substitution is one left-to-right pass:** an **adjacent** pair `<VK-x></VK-x>` is one unit and
  resolves to the value **once**; every other opening or closing token resolves individually.
  `<VK-a></VK-b>` is two tokens; `<VK-x> text </VK-x>` is two tokens. **Inserted values are never
  re-scanned**: a value containing `<VK-y>` is output as those characters. *(Engine-port W3 R-11; the
  extension's two-pass `resolveVars` re-scans values placed by an adjacent pair — recorded deviation.)*
- **What is a variable when rendering:** every default (§1.3 / §9) **plus every token detected in the
  code being rendered**, in every layout (fenced, flagged). *(W3 R-25(1); the extension's
  fenced reader knows declared defaults only, so a fenced token without a default could never be
  filled — recorded deviation. `artifact.read` still reports a fenced file's defaults only.)*
- **Unknown variables stay literal**, so partial substitution is safe. Supplied values whose name matches
  no variable are ignored.
- **Value resolution, in order:** the value the client supplies → the default from §1.3 / §9 → otherwise
  the token stays literal. **An empty string counts as not supplied**: an empty client value falls back
  to the default, and an empty default leaves the token literal (W3 R-12, extension parity).
- Collision-free by design: `<VK-` does not occur in JS/TS generics, JSX, HTML, CSS, Vue, Python, shell,
  Jinja or Handlebars syntax. Never use `{{name}}`.

### 4.2 Render-safety in markdown payloads

Inside a fence nothing is parsed as HTML. In a **flagged payload** (§7), the note body *is* markdown,
and `<VK-repo>` is a legal HTML open tag (tag names allow letters, digits and hyphens): Obsidian treats
it as an unclosed element and swallows every block after it.

| Spelling | Obsidian renders | Resolves to |
|---|---|---|
| `<VK-repo>` | ✗ swallows the rest of the note | value |
| `<VK-repo></VK-repo>` | ✓ empty element | value **once** |
| `</VK-repo>` | ✓ stray end tag | value |
| `<VK-repo_name>` | ✓ `_` is illegal in a tag name → text | value |
| `<VK-users.name>`, `<VK-each:users>`, `<VK-join:tags>` (§10) | ✓ `.` / `:` directly after the name → not a tag → text | per §10 |

This is a **rendering** concern only: the engine resolves every spelling identically.

### 4.3 Joining a Command into one line *(ruled — engine client-requests plan W3, 2026-10-30; ER-7)*

A render request may carry **`join`**: `and` (` && `), `seq` (` ; `), `continuation` (` \` + LF between lines), `pwsh`
(` ; `) or `cmd` (` & `). PowerShell 7+ and `cmd.exe` stop-at-failure use `and` (the same bytes). The join runs on the
**rendered output**, after directives and loops: split into lines (LF; one `\r` before LF dropped), each line trimmed,
blank lines dropped, every kept line checked, then joined. A bare CR inside a line is not a separator and stays
(`containsEscape` flags it). One line comes back unchanged; only blank lines give `""`. The response then carries
`joined: true` (absent when `join` was not sent), and `containsEscape` is computed on the joined text.

The engine **never guesses**: a line it cannot prove joinable refuses the whole render with
`render.unjoinable{line, reason}`. `line` is the 1-based line of the **rendered output**, blank lines counted (unlike
render warnings, which cite template lines). Reasons, first match per line:

| Reason | The line… |
|---|---|
| `heredoc` | holds an unquoted `<<`, or ends `@'` / `@"` (a PowerShell here-string) |
| `comment` | has an unquoted `#` at its start, after whitespace, or after one of `; & \| ( ) { } < >`; or starts with `rem` / `::` (any case; also `rem.`, `rem/`, `rem:`), has `rem` right after `&`, `&&`, `\|`, `\|\|` or `(`, or starts with `:` (a `cmd` label) |
| `open_quote` | ends inside `'…'`, `"…"` or an unquoted backtick; or holds an odd number of `"` as `cmd` counts them (`cmd` quotes end with the line, `\` and `'` do not quote, `^` escapes the next character outside a quote) |
| `trailing_operator` | ends with `\`, `` ` ``, `^`, `&&`, `\|\|`, `\|`, `&` or `;` |
| `block_keyword` | starts with one of `if then else elif fi for while until do done case esac select function foreach try catch finally switch` (its leading letters, any case), or starts or ends with `{ } ( )` |

Quotes follow POSIX rules (`'…'` has no escapes; `"…"` honours `\`; a bare `\` escapes the next character); the
scanner stops at the first unquoted comment. Before rendering, a used variable whose effective value holds a line
feed anywhere (a string, a list item, a record field) is refused as `render.unjoinable{line: "0", reason:
"multiline_value", name}`: it would silently become two commands. The rules are one set for every technique and
over-refuse on purpose — the scanner is a line scanner, not a shell parser (PowerShell backtick escapes, `cmd`'s `'`,
`'it''s'` and a POSIX `\"` are refused). A joined output over the output-size limit (§10, 1 MiB) is `render.limit{limit:
"output_bytes"}`.

---

## 5. Artifact types

Each type lives in a fixed vault directory (directory names are not configurable, decision E-10). The
registry (`registry.rs`) is the single source for these properties.

| `MDArtifact_Type` | Directory | Language | Payload | Multi-block | Whole-file | Notes |
|---|---|---|---|---|---|---|
| `Snippet` | `Snippets/` | free (or plain text) | code fence | yes | no | Prefix `Snippet` (no own keys) |
| `Command` | `Commands/` | **locked to `bash`** | code fence | yes | no | Prefix `Command`, own key `Command_Env`. The emitter writes `bash` on every fence; `sh` or an empty fence still parses and is normalised on write |
| `Template` | `Templates/` | free | code fence or flags | **no** | **yes** | §5.1. Prefix `Template`. May be an index (§8) |
| `AIAgentsInstructions` | `AIAgentsInstructions/` | optional | flags or code fence | yes (authoring) / one region to write | **yes** | §5.2. Prefix `AIAgentsIns`. May be an index (§8) |
| `Variables` | `Variables/` | n/a | the vks fence | yes (sub-sets) | no | §3, §6. Prefix `Variables` (no own keys) |
| `AIPrompt` | `AIPrompts/` | always `markdown` | **flags** | yes (named regions) | no | §5.3. Prefix `AIPrompt` (no own keys) |
| `LeetCode` | `LeetCode/` | n/a | its own format | n/a | no | Exercises: `spec/LEETCODE_FILE_FORMAT.md` (registry `format: leetcode`, disabled by default). Own keys `LeetCode_Type`, `LeetCode_Difficulty`, `LeetCode_Status`, `LeetCode_Algorithm` (+ `MDArtifact_SugDir`, `tags`); the H1 is the stem as for every note (§1.5; W11); `##` sections. Generic content ops answer `artifact.unsupported_type`; tree, rename (without a model), delete and `naming.check` accept it |

**Whole-file types** produce a file in a workspace folder instead of text for insertion. Only these
two types may be indexes. The engine performs that write (decision E-1), contained to a root the client
supplies.

### 5.1 `Template`

- **Single block only.** A 2+ block template is a validation error at write time; nothing is written.
- **Payload form** *(protocol 3.0, W7)*: a Template whose output is Markdown (`Template_Extension` a Markdown language id —
  `md`, `markdown`, any case — or `Template_FileName` ending in `.md`) is written with **flags** (§7, one unnamed region), and its block
  language must be empty or Markdown (`artifact.unrepresentable{field: language}` otherwise); every other
  Template with **one code fence** in its own language (D-118). A non-Markdown Template model in the flags
  layout is refused (`artifact.unrepresentable{field: layout, reason: round_trip}`), and one whose block language is
  Markdown is refused (`{field: language}`): a `markdown` fence is never written. A flagged Template refuses `artifact.patch` code edits
  (`artifact.not_serializable{reason: flagged}`), as every flagged note does.
- **Output file name — precedence (protocol 3.0, W10):** the name the user typed (if it carries an extension it
  wins whole; without one it gets the extension below appended) → `Template_FileName` (wire `outputFileName`), used
  as written → the vault file's **stem** + `Template_Extension:` (leading dot optional) → the stem + the extension of
  the **payload language** (`language.rs`; the fence info string). The H1 is never used (it equals the stem, §1.5);
  trailing dots stripped, never slugified. `vault.validate` warns `template.extension_mismatch{extension, language}`
  when `Template_Extension` and the fence language name different extensions (compared normalised: `ts` and
  `typescript` agree).
- **Every input is a path-injection surface** — the typed name, `Template_FileName`, `Template_Extension:` and the stem: a
  value containing `/`, `\`, `..` or NUL is **rejected, never sanitised** (`naming.path_injection`).
  The final name is also validated, first failure wins: more than 255 bytes; empty; a leading or trailing
  space; a **trailing** dot (or all dots — a leading dot is allowed: `.env`, `.cursorrules`); any of
  `\ / : * ? " < > |`; a control character (C0, DEL or C1 — C1 since engine 0.12.0); a Windows reserved name (the full list in §14.1, since engine 0.14.0), also as the stem before the first
  dot with trailing spaces removed (`CON.txt`, `CON .txt`), case-insensitive (W3 R-6, R-7, R-16, R-25(3, 21); the reserved-stem and leading-dot
  rules differ from the extension's input box).

### 5.2 `AIAgentsInstructions`

~~~md
---
MDArtifact_Type: AIAgentsInstructions
AIAgentsIns_Provider: Claude
AIAgentsIns_Model: Opus
AIAgentsIns_Version: "4.8"
AIAgentsIns_Target: CLAUDE.md
---
# Code reviewer
~~~

- `AIAgentsIns_Provider` / `AIAgentsIns_Model` / `AIAgentsIns_Version`: optional, free text, single line, metadata only (they change no
  behaviour). Empty values are omitted. They round-trip.
- **Output file name (protocol 3.0, W10):** a typed name, verbatim → `AIAgentsIns_Target:` **verbatim** (e.g.
  `CLAUDE.md`, `.cursorrules`), never extension-appended → the vault file's **stem** (trailing dots stripped, not
  slugified) + `.md` unless it already carries an extension. The H1 is never used. The typed name, `AIAgentsIns_Target:` and the fallback are path-injection surfaces (same rejection and
  validation rules as §5.1).
- Writing requires a single block/region, even though authoring may use several.
- Usually authored with flags (§7); a fence also works (§7.5).

### 5.3 `AIPrompt`

Authored with flags exactly like an agent config's markdown payload; language is always `markdown`. A prompt is a
Fragment: each region's defaults fence follows its own `%%MD:end%%` (§1.3, §7.3).
A prompt with **no flags and no fence** has no payload and is refused on read (`artifact.no_payload`,
§7.5). It is the only
type whose rendered output may be delivered to either an editor or a terminal (clients decide which;
the engine only renders).

---

## 6. Variable sets — storage shape

Variable sets are `MDArtifact_Type: Variables` files in `Variables/` (any depth). A flat file is one set;
a `sets` file holds one independent sub-set per `## Heading`. Matching against an artifact uses the
full `VK-…` name, exact and case-sensitive. Scoring, apply, save and the shape transitions are engine
behaviour, specified in §13.

---

## 7. Flags — plain-markdown payloads

When the payload is itself markdown (agent configs, prompts) it **must** use flags (§1.2, D-118); a fence is wrong (the payload may contain
fences) and a `##` heading would swallow the author's notes. **Flags** delimit it, using Obsidian's
comment syntax so they are invisible in reading view:

~~~md
---
MDArtifact_Type: AIAgentsInstructions
AIAgentsIns_Target: CLAUDE.md
---
# Code reviewer
One-line description of the agent.

Scratch notes — not part of the artifact.

%%MD:start%%
# Reviewer

Review <VK-repo_name> and report findings.

```bash
npm test
```
%%MD:end%%
~~~

### 7.1 Syntax

| Flag | Form |
|---|---|
| Start | `%%MD:start%%` or `%%MD:start Some name%%` |
| End | `%%MD:end%%` |
| Visual rule | `***` alone on a line **inside** a region — dropped from the payload |

- *(protocol 3.0, W7)* A flag is a **whole line at column 0**, spelled exactly: `%%MD:start%%`,
  `%%MD:start <name>%%` (one space, then a name without `%` or a line break) or `%%MD:end%%`. Uppercase
  `MD`, case-sensitive; no surrounding whitespace, no spaces inside `%%…%%`. Anything else (`%%md:start%%`,
  ` %%MD:start%%`, the pre-3.0 lowercase marker) is plain text. Flags are recognised only outside code fences.
- One module spells the marker: `mda-core/src/payload/read/flags.rs`.

### 7.2 Parsing rules

- **Flags beat fences.** A file with at least one start flag takes the flagged path; its fences and
  `##` headings are payload. A file without flags parses exactly as §1–§2.
- **Text outside the flags is not payload.** It never reaches render or insert; `artifact.read` reports
  it as **notes** (§7.6) so that writing the file back keeps it.
- **Content is verbatim**, inner fences included; only blank lines at the two ends are trimmed.
- **Fenced regions are skipped while scanning** (the one fence rule of §1.2: backtick fences, closed by a
  run at least as long), so a payload documenting the flag syntax inside a sample fence does not end
  itself — also inside an open region: an end flag inside a fence inside a region is content.
- **A region is opaque:** `##` headings, fences and ```` ```yaml VKs ```` fences inside it are content,
  never blocks or defaults.
- **One region → single-block file** (its name is decorative). **Two or more → one block per region**,
  the flag name as the block heading.
- The payload language is `markdown`, or the type's fixed language (there is no frontmatter `language`, §1.1).
- **Lenient:** an unterminated start runs to end of file; a second start inside an open region is content.
- **`***` inside a region is chrome:** every line consisting only of asterisks (`***`, `*****`, padded)
  between a start and an end is dropped. `**`, `* * *`, `***text***` are content. Outside regions, in
  flag-less files and inside fenced code, `***` is content. `---` is never special.

### 7.3 Variables in flagged payloads

Tokens in the payload are auto-detected. A ```` ```yaml VKs ```` defaults fence goes **outside** the flags
(anything between the flags is payload). Where it goes depends on the kind (§1.3 Scope):

- **Fragment** (`AIPrompt`, a flagged `Snippet` / `Command`): each region's fence sits in the gap **after its
  `%%MD:end%%`** (before the next start flag or the end of the note) and binds to that region only; the writer emits it
  there. A fence before the first `%%MD:start%%` is `artifact.defaults_unbound`.
- **WholeFile** (`AIAgentsInstructions`, a Markdown `Template`): one fence, after the last region, shared by every region;
  the writer merges the blocks' defaults into it (blocks that disagree do not round-trip and are refused on write). A
  second fence is `artifact.defaults_duplicate`.

Use a render-safe token spelling (§4.2).

### 7.4 Whole-file types

The region content is the payload, so the single-block rule (§5.1/§5.2) and output naming apply to a
flagged file exactly as to a fenced one. **Flags are written back** (W7c, §7.6): a model whose layout is
`flags` is emitted with its flags, notes and `***` wrapping, so a payload holding fences or `## ` lines
survives a rewrite.

### 7.5 Every note has a payload *(protocol 3.0)*

Payload precedence, strictly ordered:

1. **Flags** — if any region exists, that is the payload.
2. **Code fence** — a ```` ```yaml VKs ```` fence does not count (it is the defaults section).

There is **no bare body**: a note that is not an index (§8) and not a Variables file, with neither
flags nor a code fence, has no payload. The parser reads it as `fence` with no blocks, and **every op
that loads it refuses it** with `artifact.no_payload{path}` (nothing is written). A Variables file
needs no payload (a blank one is valid, §8.1 of the sets shape); an index note's layout is `index` and
its body is the member list (§8).


### 7.6 Layout — writing a file back losslessly *(ruled — engine W7c, 2026-10-19)*

`artifact.read` reports how the payload sits in the file; the model (`artifact.create|update`) carries
the same object back. Absent (the default) means **fenced** (§1–§2).

```json
"layout": {
  "payload": "flags",
  "regions": [ { "name": "Scope", "notes": "Text before this start flag.", "rule": true } ],
  "notes": "Text after the last region."
}
```

| Field | Meaning |
|---|---|
| `payload` | `fence` (default, omitted) · `flags` (§7) · `index` (an index note, §8: the body is the member list) |
| `regions[i].name` | the flag name; with two or more regions it is block `i`'s heading |
| `regions[i].notes` | the text between the previous region (or the frontmatter) and this start flag, **minus** the first ```` ```yaml VKs ```` fence in it and a `vars:` label just above that fence (a Fragment's region i−1 fence, §7.3); omitted when empty |
| `regions[i].rule` | the region's first and last lines are `***` visual rules (chrome); omitted when false |
| `notes` | the text after the last region, **minus** the first ```` ```yaml VKs ```` fence in it and a `vars:` label just above that fence (a WholeFile note's one defaults fence; a Fragment's last region's fence, §7.3) |

- **Notes** are verbatim text with whole blank lines trimmed at both ends; they are never payload.
- **Canonical flagged layout**, written by the emitter:

~~~md
---
<frontmatter (no `language`, §1.1)>
---
# <title>
<description>

<regions[0].notes>

%%MD:start <name>%%
***
<payload>
***
%%MD:end%%

```yaml VKs
<Fragment only: region 0's valued defaults>
```

<regions[1].notes, then region 1 and (Fragment) its fence …>

<notes>

vars:
```yaml VKs
<WholeFile only: every valued default>
```
~~~

  The title and description (§1.5) are written only with a title; without one the frontmatter is
  followed by a blank line. Blank lines separate the parts; an empty part is left out with its blank line; `***` lines only
  when `rule` is true. Defaults follow §7.3: a **Fragment** region's fence is written right after its
  `%%MD:end%%`, with no `vars:` label, and holds that region's valued vars; a **WholeFile** note has one fence after
  `<notes>`, below a `vars:` label, holding **every valued var of every block** (the reader gives every region every
  default, so blocks that disagree on a value are refused).
- **Normalisations** (the round-trip guard applies them to both sides, nothing else): notes and
  payload trimmed as the reader trims them; missing `regions` entries are default; with several
  regions the name is the heading; the payload language defaults to `markdown`.
- **Refused, never written lossy** (`artifact.unrepresentable{field, reason: round_trip}`): notes holding
  a start flag, a defaults fence or an unclosed fence; a payload holding an end flag, an all-asterisk
  line or an unclosed fence; `flags` on a Variables file; regions or notes on a fenced model.
- **Byte for byte:** for a file already in canonical layout, `serialize(from_parsed(parse(f))) == f`.
  A hand-written file converges in one rewrite; what changes is spacing, key order, list style, the
  defaults fence's position and key order, and a missing end flag — never text the reader saw.
- **Ceilings:** an all-asterisk line in the **middle** of a region is chrome and is dropped (§7.2); only
  the wrapping pair is recorded. A fence-less `## ` section of a multi-block file is not a block (§2) and
  is not carried; neither is prose around the fence of a fenced file (§1.2).
- **Data-loss protection:** `artifact.update` (and every `vars.*` edit) on a flagged file whose model
  is not `flags`, or on an index whose model drops its `index` layout, is refused
  `artifact.not_serializable{reason: flagged | index}` with the file unchanged — the engine cannot
  represent the request without erasing notes, regions or members. A flagged **Variables** file is
  always refused (`flagged`). A title / description `artifact.patch` (§1.5) is byte-surgical and allowed on a
  flagged file; a code patch there stays refused.
---

## 8. Template indexes — `MDArtifact_Index: true`

A whole-file artifact carrying `MDArtifact_Index: true` whose body **links** sibling artifacts; running it writes
**every linked file** in one run. No new type, directory or command is involved.

~~~md
---
MDArtifact_Type: Template
MDArtifact_Index: true
---
# React component scaffold
One run scaffolds the component, its test and the barrel.

Prose links such as [[notes]] are not members.

> [!example] Index:
> - [[dir_2/subdir1/Button]]
> - [[dir_2/subdir1/Button.test|Button test]]
> - [[dir_1/barrel]]
~~~

### 8.1 Keys

| Key | Meaning |
|---|---|
| `MDArtifact_Index` | Only the exact value `true` marks an index. Valid only on whole-file types; elsewhere it is ignored |

An index is **never written verbatim**: running it writes the linked files, not itself.

### 8.2 Members: the `Index` callout *(protocol 3.0, W10)*

- **Members are the links of the first callout whose header line is exactly `> [!example] Index:`** (no fold
  marker, no title after the colon; trailing white space ignored). The callout runs from that line to the first
  line not starting with `>`. Links anywhere else (the description, prose, other callouts) are not members.
  A second `> [!example] Index:` callout is ignored and `vault.validate` warns `index.second_callout{path}`.
- One member per line is the written form (`> - [[path]]`, a checkbox `> - [ ] [[path]]` is decoration); every
  link inside the callout is a step, in document order. **Duplicates are preserved** (a link written twice is two steps).
- **Only `[[path]]` and `[[path|display]]` are members.** Inside the callout a heading link `[[path#Heading]]`, a
  block link `[[path#^id]]`, an embed `![[path]]` and a Markdown link `[text](path)` are steps that are **skipped**
  with `index.link_form{form}` (`heading`, `block`, `embed`, `markdown`). The display text after `|` is ignored
  when resolving.
- Grammar (one pass, linear): wikilink inner text `[^\[\]\n]+`, Markdown text `[^\[\]\n]*`, Markdown target
  `[^()\n]+`; targets are trimmed. A hostile line of unclosed `[[[[…` costs linear time; such a target is
  unlinkable, never truncated into a different path.
- `.md` is appended when absent (checked case-insensitively: `Note.MD` stays as written).
- **Limits:** at most **1 000 links** per index (`index.plan`, `index.heal`), **1 000 steps** per `index.run` and
  **1 000 paths** per `index.create`, checked before any read; at most **64** `MDArtifact_SugDir` entries per member
  → `index.limit{limit: links|steps|sug_dir, max}` (W3b, #26; W10).
- **Renames** (§14.3) still rewrite every link to the renamed file anywhere in an index's body, any form.

### 8.3 Resolution and the rejection list

A link resolves **relative to the index file's own directory only**; there is no vault-wide search.
Every vault-authored string that becomes a path (link targets and `MDArtifact_SugDir` entries) goes through
**`safe_rel_path`**, which **rejects and never sanitises**:

Checks run **in this order**; the first that matches decides the code (W3 R-20, extension parity):

| # | Rejected | Error code |
|---|---|---|
| 1 | `''` | `path.empty` |
| 2 | any C0, DEL or C1 control character | `path.control_char` |
| 3 | `C:\tmp`, `file:///etc` (any `:`) | `path.drive_or_scheme` |
| 4 | `dir\sub\file` | `path.backslash` |
| 5 | `/etc/passwd`, `/` | `path.absolute` |
| 6 | `../escape`, `a/../../b` | `path.parent_segment` |
| 7 | `.`, `./`, empty after dropping `.` and empty segments | `path.empty` |

Accepted paths are normalised to POSIX (doubled separators and `.` segments collapse); segment
content is **never decoded**, so `%2e%2e%2f` stays one inert segment. After `safe_rel_path`, the
**resolved** path is still containment-checked (canonicalized, component-wise) immediately before any
read or write.

### 8.4 What a linked file must be

Read and parsed as an ordinary artifact, then checked: a **whole-file type**, **single-block**, **not an index**
and **readable**. A failure **skips that step** with its reason; the rest of the run continues. An index member is
never an index, a Fragment or a Variables file, so nesting and cycles cannot happen.

### 8.5 Destinations and output names *(protocol 3.0, W10)*

- **Candidates** per step, in order, deduplicated (first wins): the member's `MDArtifact_SugDir` entries, then the
  **mirrored folder** (the folder the run started from plus the link's own directory relative to the index). A
  standalone write (`naming.output`) ends with the anchor (`""`) instead. The first candidate is the default.
- **An entry** has its variable tokens rendered first (the request's `values`, then the member's own defaults);
  then `.` (or `./`) is the anchor, a trailing `/` is fine, and every other form goes through `safe_rel_path`
  (§8.3) and the cross-platform output-name rules per segment (§5.1: length, empty, edge space or dot,
  `< > : " | ? *`, controls, Windows reserved names; spaces, `[ ]`, `#`, `^` and `_` are fine: a workspace folder
  is not a vault note). A client's `destDir` gets the same rule. One refused entry refuses the member's whole list:
  its step is skipped with the entry's code and **param** `entry` (the rendered text). `vault.validate` warns
  `sugdir.duplicate{entry}` for an entry that repeats an earlier one after normalisation (`a` and `a/`).
- **Output name:** §5.1 / §5.2 (typed → `Template_FileName` / `AIAgentsIns_Target` → stem + extension).
- **Output conflicts:** two steps whose destinations name one workspace path (compared case-folded) are an
  `index.output_conflict{path, members}` (`members`: the steps' `relPath`s, one per line): `index.plan` reports it
  on each such step (`conflict`, using each step's first candidate and its own output name); `index.run`
  refuses the whole run before any write.
- **Folders:** missing folders are created one level at a time, each contained against the workspace root right
  before its creation; a file in the way is `path.not_dir{path}`, a link out of the root `path.outside_root`.
  Responses list the folders a write created, outermost first (`createdDirs`, absent when none); a step that fails
  after creating folders keeps them and lists them. An existing target file is `file.exists`, never overwritten
  (unless the client sends its hash).
- A skipped step continues the run. A run ends with one summary: written / skipped counts and the reasons.

### 8.6 Variable carry-over

Values supplied for one step pre-fill the **same-named** var (full `VK-…` name, exact) in later steps
of the same run. A carried value replaces that file's default; the user can still change it. Carry-over
is in-memory and per run; nothing is written to the vault.

### 8.7 Emission

`MDArtifact_Index` is an ordinary frontmatter property (wire field `index`, W3b Q4): a model with
`index: true` emits `MDArtifact_Index: true` (unquoted) and `false` is never written. `tags` follows
(§1.4). `index.create` and `artifact.create` both use it. The index note's title and description are body lines
(§1.5) written before the member callout.

`index.create` (protocol 3.0, W10) names the index **`MDA_Index.md`** (`MDA_Index-2.md`, … when a sibling link has
that name, case-folded as in §14.1b), writes the `> [!example] Index:` callout with one `> - [[link]]` line per sibling (no
display text), and gives each sibling one `MDArtifact_SugDir` entry: the folder of the path it stands for
(`src/Button.tsx` → `src`, `CLAUDE.md` → `.`). Each sibling's link is its source path with the names kept (§14.1, W13:
`claude/CLAUDE.md` → `[[claude/CLAUDE]]`), its H1 the link's last segment; links are unique within one call **case-folded**
(NFC, lower case, §14.1b) by a `-2`, `-3`, … suffix (`a.ts, A.md` → `a`, `A-2`; `a.ts, a.md, a-2.ts` → `a`, `a-2`, `a-2-2`).

### 8.8 Healing broken member links *(protocol 3.0, W10)*

When a member's file is missing (it was moved or renamed outside Obsidian), the engine looks for a `.md` file of
the **same file name** (ASCII case-insensitive) under the **index's folder and its subfolders** (a bounded walk that
reads no file; a name a link cannot spell, holding `# | [ ] ( )`, is never a candidate):

- `index.plan` reports, on that step, `heal`: `{status: relocated, to}` (one match), `{status: ambiguous,
  candidates}` (several: no guess) or `{status: missing}` (none). The walk runs only on a miss.
- `index.heal {path, expectedHash, removeMissing}` applies it (hash-checked, through the one rewrite path):
  every relocated member's link target is rewritten (the display text and a written `.md` kept); with
  `removeMissing: true` the line of each member found nowhere is deleted (a moment of absence, a sync or a
  branch switch, must not delete a line, so removal needs the client's confirmation). Ambiguous members are left
  alone. Only callout wikilinks change. Nothing to change writes nothing (the hash is still checked).

---

## 9. The `vks` body *(ruled — engine-port W1 Role A pass 1, 2026-10-09)*

The body of a ```` ```yaml VKs ```` fence. Decision references (D-n) point to the design record in the
engine-port plan.

**The info string is exactly `yaml VKs`** *(ruled — engine W7d, 2026-10-20; was `vks`)*. Markdown takes the
first word as the language, so Obsidian and GitHub highlight the body as YAML; the second word `VKs`
keeps a defaults fence apart from a YAML **code** fence (a docker-compose or Kubernetes snippet), which
a bare ```` ```yaml ```` would collide with. It is case-sensitive and the only info string with a space
that opens a fence (§1.2: any other ```` ```lang words ```` opener is not a fence). The pre-W7d
```` ```vks ```` spelling is **no longer read**: such a fence is an ordinary code fence with language
`vks`. A read reports a
defaults fence's `fenceLang` (and a Variables file's hoisted `language`) as `yaml VKs`.

### 9.1 Grammar — a strict YAML subset (D-1, closed: hand-rolled, no YAML library)

```
body       := map(0)                                   ; the top level is always a map
map(n)     := entry(n)+                                ; every key at exactly indent n
entry(n)   := ind(n) key ':' ( ' '+ scalar
                             | ' []'                    ; empty list
                             | ' |' | ' |-'             ; block scalar, lines at indent n+2
                             | EOL ( map(n+2) | seq(n+2) ) )
seq(n)     := item(n)+
item(n)    := ind(n) '- ' scalar                       ; string item
            | ind(n) '- ' key ':' rest                 ; compact record item; further entries at n+2
key        := top level: [A-Za-z][A-Za-z0-9_-]*
              nested:    [A-Za-z][A-Za-z0-9_]*         ; must be usable as a path segment (§10)
scalar     := plain | single-quoted | double-quoted
plain      := does not start with any of  [ ] { } & * ! | > ' " % @ ` # , ? -␠
              contains no ': ' and no ' #', does not end with ':'; trimmed
single     := ' … '   with '' as the only escape
double     := " … "   with \\ \" \n \t as the only escapes
comment    := a whole line whose first non-space character is '#'
```

Indentation is **exactly two spaces per level**; a sequence item's nested lines sit two spaces past
its dash. CRLF is read as LF.

**Rejected.** The whole fence yields no defaults; tokens detected in the code are still reported, with
`""`. The error is `varsError: { code, params }`, on the **file** for its top fence and on the **block**
for a trailing fence or sub-set. Every code carries `params.line` (1-based within the fence body; `0`
for `vks.limit` on the body size). The first violation in line order is the one reported. Param values
in `code font` are the fixed vocabulary, part of the protocol like the codes themselves.

| Code | Extra params | Rejected |
|---|---|---|
| `vks.syntax` | `rule`: `dash_at_column_0` · `value_and_children` · `unclosed_quote` · `bad_escape` · `bad_plain` · `expected_entry` | `- ` at column 0; a key with both an inline value and children; an unterminated `'…'`/`"…"`; a `"…"` escape other than `\\ \" \n \t`; a plain scalar that starts with a reserved indicator not listed under `vks.unsupported`, contains `: `, or ends with `:`; text after a closing quote (other than ` #…`, which is `vks.inline_comment`); a bare `-`; any other line that is not an entry, item or comment |
| `vks.indent` | — | a tab in indentation; indentation not a multiple of two; an entry or item not at the indent its parent requires |
| `vks.bad_key` | `key` | a key outside the §9.1 key grammar (top level vs nested); includes `__proto__` |
| `vks.duplicate_key` | `key` | the same key twice in one map, at any level |
| `vks.unsupported` | `construct`: `flow_map` · `flow_list` · `anchor` · `alias` · `tag` · `merge_key` · `folded` · `block_indicator` · `block_in_list` · `nested_list` · `document_marker` · `directive` · `complex_key` | `{…}` and `{}`; non-empty `[a, b]`; `&`; `*`; `!`; `<<`; `>`; `\|+` or an indentation indicator (`\|2`); a block scalar as a list item; a sequence directly inside a sequence; `---` / `...`; a `%` line; a `?` key |
| `vks.mixed_list` | — | one list holding both strings and records |
| `vks.inline_comment` | — | ` #` after a value on the same line (`name: a # note`, `color: #fff`); never truncated |
| `vks.control_char` | — | a C0 control character or DEL other than tab; a newline is legal only as a line break or `"\n"` |
| `vks.limit` | `limit`: `body_bytes` · `depth` · `nodes` · `list_items` · `map_keys` · `block_defaults`; `max` | any §9.7 limit, checked before the work it bounds |

Emission has one more code, `vks.unrepresentable` (§9.5).

### 9.2 Typing (D-2)

**Every scalar is a string**, at every depth: `1`, `99.95`, `true`, `yes`, `null`, `~` are the strings
`"1"`, `"99.95"`, … . `key:` with nothing after it and no children is `""`. YAML quoting applies:
`name: "Alice"` is `Alice`.

### 9.3 Values (D-3)

A var's value is a **string**, a **list** (of strings, or of records — never mixed), or a **record**
(string keys → values), nested to the depth limit. The model stores the value only; the scalar
default is **derived** from it whenever it is emitted (so the two can never disagree): a string is itself; a list of strings → its first item (or `""` if empty); a list of
records or a record → `""`.

~~~md
```yaml VKs
VK-env:
  - dev
  - prod
VK-users:
  - id: 1
    name: Alice Smith
    tags:
      - core
      - ops
  - id: 2
    name: Bob Jones
    tags: []
VK-db:
  host: localhost
  port: "5432"
```
~~~

### 9.4 Multi-line values, comments, keys (D-5)

- **Multi-line strings:** `|` (keeps exactly one trailing newline) and `|-` (none), on map values only.
  Inside a list, a newline is expressible only as `"\n"` in a double-quoted item. Inside a block scalar
  at indent n, **every** line indented ≥ n+2, or blank, is content (a `#` line included); the block's
  indent (n+2) is removed. Trailing blank lines are stripped, then `|` adds one `\n`. An empty block is `""`.
- **Comments:** whole lines only, outside block scalars. `name: a # note` and `color: #fff` are **errors**, never truncated.
- **Keys:** see §9.1. A top-level key with `-` after `VK-` is legal but cannot be referenced by a token.
  **Duplicate keys** at any level reject the body.

### 9.5 Emission (D-7)

Strings, first rule that applies: `""` → nothing after the colon (`key:`; `- ''` as a list item);
contains a newline → `|-` / `|` on a map value, double-quoted with `\n` on a list item; fits `plain` and
is not a YAML-special word (`true false yes no on off null ~`, numerals, leading or trailing spaces) →
plain; otherwise single-quoted with `'` doubled. Structures: `key: []` for an empty list; `- item` lines;
records in **compact form** (`- first: v`, then the rest two spaces in); maps indented; two spaces per
level; key and field order preserved. The emitter **refuses** (`vks.unrepresentable`): any string
containing three backticks (it would close the fence) and a string with two or more trailing newlines.
An empty list is one value: `[]` reads as an empty list of strings and compares equal to an empty list
of records.

**Pinned at engine-port W2 (2026-10-10, B-RISK 4 + Role A pass 2):**
- *Numerals* are strings that parse as a floating-point number (`1`, `-2.5`, `1e3`, `inf`, `NaN`); *special
  words* match ASCII case-insensitively (`True`, `NULL`). Both are single-quoted.
- `|` / `|-` is used only when no non-empty line of the value is whitespace-only (the reader would turn it
  into an empty line) and the value is not all newlines; otherwise the value is double-quoted with `\n`
  escapes. So the rule order for a map value is: refusals → `""` → block (when it can carry the value) →
  double-quoted (multi-line) → plain → single-quoted.
- A **list item** is plain only if it is also not read as an item construct (`-`, `- …`, `<<…`, `%…`, `?`,
  `---`, `...`, `|…`, `#…`); otherwise it is quoted.
- An **empty record** (as a value or an item) is refused: `vks.unrepresentable{var, reason: empty_record}`.
  `vks.unrepresentable` params are `{var, reason}`, reason `backticks` · `trailing_newlines` · `empty_record`.
- Model-side checks (create/update, before emission) apply the §9.1 key grammar, §9.7 limits and the control
  rule to client values; U+2028 and U+2029 are rejected as `vks.control_char` (line splitting treats them as
  line breaks, so they cannot round-trip).

### 9.6 The `KEY=value` dialect is gone *(ruled — engine W7e, 2026-10-20; was D-6 dual-read)*

A defaults body is read as YAML (§9.1) only. There is no per-fence classifier and no unfenced `vars:`
section: a `KEY=value` line is an ordinary syntax error, `vks.syntax{rule: expected_entry}`, and `vars:`
followed by bare `KEY=value` lines after the code is plain text. An empty or comment-only body still reads
as no vars. The engine reads no older layout (protocol 3.0).

### 9.7 Limits (checked before the work they bound)

| Limit | Value |
|---|---|
| fence body | 64 KiB |
| nesting depth (containers) | 6 |
| nodes (strings + containers) per body | 10 000 |
| items per list / keys per map (top-level vars included) | 1 000 / 255 |
| flagged regions × file defaults, per WholeFile note (`block_defaults`) | 100 000 |

Counting: **depth** = containers inside one var's value (the top-level map is depth 0, so a var holding a
record is depth 1); **nodes** = every value (strings, lists, records), not keys and not the top-level map.
Each limit is checked before the push it bounds.
On emission, a body over 64 KiB is refused (`vks.limit{limit: body_bytes}`) by every writer (§13.1).

**`block_defaults`** bounds the parser, not the codec: every block of a flagged multi-block **WholeFile** note (§7.3)
receives every file default (a Fragment's regions bind their own fences and are not counted), so the output grows with regions × defaults. The product is checked
before any per-block overlay; past it, the **file** carries `vks.limit{limit: block_defaults, max,
line: 0}` and the flagged payload falls back exactly as for a rejected defaults fence (§7.3: detected
tokens kept with `""`, no error on the blocks).

### 9.8 Round-trip (D-9)

`parse → serialize → parse` preserves strings (quotes, `=`, `:`, `#` mid-value, unicode), empty
strings and lists, one-item lists, records, nesting to the limit, key and field order, multi-line
values, sub-set headings and descriptions, untitled blocks. **Ceilings:** comments are dropped on write;
strings with two or more trailing newlines are refused at emission.

---

## 10. Structured values in code — paths, loops, implode *(ruled — W1; detection in W1, rendering in W3)*

Tokens beyond §4.1, all starting `<VK-`. The hint grammar can never contain `.` or `:`, so none of
these collides with a plain token, and **no variable name is reserved** (`<VK-each>` is still a plain
variable named `VK-each`).

```
path   := '<VK-' name ( '.' seg )+ '>'                     ; seg := [A-Za-z][A-Za-z0-9_]*
each   := '<VK-each:' name ( '.' seg )* ( ':' sep )? '>'
end    := '<VK-end:'  name ( '.' seg )* '>'
join   := '<VK-join:' name ( '.' seg )* ( ':' sep )? '>'
sep    := '"' ( any char except " \ > CR LF  |  \\ | \" | \n | \t )* '"'
```

The closing form `</VK-…>` and the adjacent pair exist **only** for plain tokens.

| Construct | Meaning |
|---|---|
| **Choice** — a plain token on a list of strings, outside any loop | resolves to the value the client supplies (any string, not only a listed item — W3 R-8), defaulting to the first item. Empty list → the token stays literal |
| `<VK-db.host>` (path through records only) | that string |
| `<VK-each:P>` … `<VK-end:P>` | repeats the body once per item of list `P`. Inside, a path **starting with `P`** resolves against the **current item**: `<VK-users.name>` in `each:users` is this user's name; `<VK-tags>` in `each:tags` is this tag |
| `<VK-each:P:", ">` | the separator goes **between** iterations, never after the last |
| nested `<VK-each:users.tags>` inside `each:users` | iterates **this user's** tags |
| `<VK-join:P>` / `<VK-join:P:" \| ">` | every string reached by `P`, **flattening every list on the way**, joined with `", "` (default) or the separator. Inside a loop, the loop prefix is the current item |
| **Block mode** | when **both** markers of a pair are alone on their lines (whitespace only), both lines are removed with their line terminators; the body is the text between them minus its final terminator (`\r\n` or `\n`); iterations are joined by separator + that terminator, followed by one terminator if there was at least one iteration (zero iterations remove the lines entirely). Otherwise inline: markers removed, iterations joined by the separator only. Default separator: `""` for `each`, `", "` for `join` |

~~~md
```js
const users = [
<VK-each:users:",">
  { id: <VK-users.id>, name: "<VK-users.name>", tags: [<VK-each:users.tags:", ">"<VK-users.tags>"<VK-end:users.tags>] }
<VK-end:users>
];
// all tags: <VK-join:users.tags:" | ">
```
~~~
with §9.3's `VK-users` renders:
```js
const users = [
  { id: 1, name: "Alice Smith", tags: ["core", "ops"] },
  { id: 2, name: "Bob Jones", tags: [] }
];
// all tags: core | ops
```

- **Failures never guess.** These leave the offending token(s) **literal** and add a warning
  (code + params) to the render result: an unknown variable; `each` on a non-list; an unterminated
  `each`; an `end` with no matching or a different `each` (markers must nest); a loop over a path it is
  already inside; a path or plain token reaching a list or record outside a loop (except Choice);
  `join` reaching a record; `join` with an empty result.
- **Failure scope:** a failed marker stays literal and the text between it and its partner renders
  once in the enclosing scope. Choice is a plain token resolved globally, also inside an unrelated loop.
  A loop over a path it is already inside means exact path equality with an open loop.
- **Warning params:** `name` = the full `VK-x` for plain tokens, `path` = the full `VK-a.b` for paths and
  directives (no `each:` prefix), `line` = 1-based line of the token (string). One warning per (code,
  name|path); warnings sorted by (line, code, name|path) (W3 R-25(7–10)).
- **Values are inserted raw** — no per-language quoting or escaping; the author writes the quotes.
- **Expansion limits** (checked during expansion, each before the work it bounds — W3 R-10):

  | Limit (`limit` param) | Max | Checked |
  |---|---|---|
  | `output_bytes` | 1 MiB | before every append, plain tokens included |
  | `iterations` | 100 000 loop iterations per render | before each iteration |
  | `steps` | 1 000 000 template nodes + value nodes visited | before each visit (bounds empty loops and repeated `join` walks that emit nothing) |
  | `depth` | 64 nested loops | while matching markers, before any recursion |

  Exceeding any **refuses** the whole render (`render.limit{limit, max}`), never truncates.
- **Warning codes** (each with `line` and `name` or `path`; one per code and token): `render.unknown_var`,
  `render.each_not_list`, `render.unterminated`, `render.unmatched_end`, `render.self_nested`,
  `render.not_scalar`, `render.join_record`, `render.join_empty`.
- The render result also reports whether the output contains a terminal control (`containsEscape`: any C0
  control except TAB and LF — a CR directly before LF is exempt — DEL, or any C1 control U+0080–U+009F), so
  terminal clients can refuse it uniformly.

---

## 11. Validation — `vault.validate` *(protocol 3.0: the migrations are gone)*

The engine reads, detects and converts no older layout; there is no migration op. `vault.validate`
checks the current format only.

- **Scope:** every type's directory (`Snippets/`, `Commands/`, `Templates/`, `AIAgentsInstructions/`,
  `AIPrompts/`, `Variables/`, `LeetCode/`; each at its location, §15), walked once with one shared
  budget (depth 32, 10 000 entries, 64 MiB read; past it → `walk.limit{limit, max}`). Symlinked
  directories are **never descended**; a symlinked `.md` file inside the vault is read through.
  `.obsidian/`, `.mda/`, `.git/`, `.trash/` are out of scope by construction.
- **Response** `{files, errors, warnings, truncated, issues[{path, code, params, severity}]}`, listing
  only files with issues; at most 10 000 issues are listed (`truncated: true` past that; the counts
  stay exact). A block's `varsError` carries `block` in its params and is not repeated when it equals
  the file-level one.
- **Errors:** a read failure (`file.too_large`, `file.not_regular`, `io.failed`, `path.outside_root`), a note the
  loaders refuse (`artifact.no_payload`, `artifact.markdown_fence`, `artifact.defaults_unbound`, `artifact.defaults_duplicate`;
  W12: exactly the one refusal the loaders give, in that order, and **nothing else** for that file),
  a file/block `varsError`, and the LeetCode structural rules (`leetcode.rule.key_order`,
  `leetcode.rule.discriminator`). **Warnings:** a mixed Variables file (§13.1), a `LeetCode/` note that
  is not an exercise (`leetcode.not_exercise`), the LeetCode parse warnings, a note whose H1 is not its stem
  (`artifact.title_mismatch{h1, stem}`, §1.5; LeetCode exercises included, W11), a note whose stem breaks the stem rule (the
  `naming.*` code of §14.1), a Template whose `Template_Extension` and fence language disagree
  (`template.extension_mismatch{extension, language}`, §5.1), a repeated SugDir entry (`sugdir.duplicate{entry}`,
  §8.5), an index with a second member callout (`index.second_callout{path}`, §8.2), and (W12) a payload the writer
  would emit in another form (`artifact.payload_shape{path, expected}`: a Command fence other than `bash` or a flagged
  Command → `bash`; a Template with more than one block → `one_block`; a Variables fence other than ```` ```yaml VKs ```` →
  `yaml_vks`; never for Snippets, AIPrompts, AIAgentsInstructions or index notes, §1 table), a note whose `MDArtifact_Type`
  is not its folder's type (`artifact.type_mismatch{path, type, dir}`) and a `MDArtifact_Type` value that names no type
  (`artifact.unknown_type{path, found}`; the note is read as its folder's type).
- **The checks** are `ValidationRule`s run in a fixed order per file (`mda-core/src/validate/`): variable errors, the load
  refusal, mixed Variables file, Template extension, second index callout, SugDir repeats, payload shape, type vs folder,
  unknown type, title, stem; a `LeetCode/` file gets only the LeetCode rules. Issues are listed in walk order, then rule order.
- `mda vault validate` exits 1 when `errors > 0`, else 0.

## 12. Engine configuration files *(ruled — engine-port W4 Role A pass 1, 2026-10-11)*

Two TOML files, read and written only by the engine (owner: `mda-vault/src/config.rs`). Both are untrusted input: each is capped at
**64 KiB** before parsing; a file that is not valid UTF-8 TOML, or breaks a rule below, is **`config.invalid{path}`** and is never
overwritten. Unknown keys are ignored on read and **preserved** on write; comments are not preserved.

### 12.1 Machine file — `<config dir>/config.toml`

`<config dir>` = `MDA_CONFIG_DIR` (absolute) if set, else macOS `$HOME/Library/Application Support/mda`, Windows `%APPDATA%\mda`,
otherwise `$XDG_CONFIG_HOME/mda` (absolute) or `$HOME/.config/mda`.

```toml
default = "/abs/path/to/vault"          # optional; must be one of `vaults`
vaults  = ["/abs/path/to/vault", "…"]   # known vaults: absolute, deduplicated by canonical path, at most 64
```

Optional per-type **locations** (§15), one table per type name (`MDArtifact_Type` value):

```toml
[types.Snippet]
vault = "/abs/path/to/other/vault"      # optional; absent = the session vault
dir   = "Lib"                           # optional; one segment, never `.`-prefixed; or:
# root = true                           # the vault root (the type has that vault to itself)
```

If no config dir can be determined (no `HOME`, or a relative `MDA_CONFIG_DIR`, which never falls back to the OS dir), operations that need the machine file return `config.invalid{path:""}`. The engine writes keys in alphabetical order; comments are not kept.

**Precedence:** `--vault <path>` (one process, never persisted; the machine file is then not read at startup) > a valid `default` > none. Stored paths are canonical. A `default` that no longer validates
does not stop the engine: operations that need a vault return `vault.unavailable{path}`.

**Vault validation** (`--vault`, `vault.select`, `vault.use`, the stored default): absolute → exists (`path.not_found`) → a directory
(`path.not_dir`) → contains a **directory** `.obsidian` (a symlink to one is accepted) else `vault.not_obsidian{path}`.

### 12.2 Vault file — `<vault>/.mda/config.toml`

Travels with the vault. Created on first write (`.mda/` included); contained to the vault root.

```toml
[types.Snippet]
enabled = false
```

Table names are `MDArtifact_Type` values (§5); a table under any other name (such as a type's pre-FT-01 name) is not a type and is ignored — no alias is read. A type is **enabled** when its entry says so; with no entry, when its directory
(§5) exists. Enabling creates the directory; disabling never deletes it (directories are create-only). Whether a type is enabled
changes no engine operation — it is client UI state.

---

## 13. Variable sets behaviour *(ruled — engine-port W5 Role A pass 1, 2026-10-14)*

Engine behaviour over the §3 / §6 format (owners: `mda-core/src/variables.rs` mutations, `mda-core/src/varset.rs` scoring /
apply / save, `mda-vault/src/listing.rs` the walk).

### 13.1 Edits and shape transitions

Every edit rewrites the file through the §1.4 emitter (unknown frontmatter keys are not kept).
A sub-set is addressed by its index **and** heading; both must match. With no sub-set, an edit targets the flat (untitled) vars.

| From | Edit | To |
|---|---|---|
| `blank` | add a var (no sub-set) | `flat` |
| `blank` / `sets` | add a sub-set | `sets` |
| `flat` | add a sub-set | `sets`; the untitled block is titled `Default` (`Default 2`, … if taken) |
| `sets` | delete down to one sub-set | `sets` (one titled section stays `sets`) |
| `flat` / `sets` | delete the last var / sub-set | `blank` |

The flat (untitled) block is addressed as sub-set index 0 with an empty heading; renaming it gives a `sets` file, deleting it a
`blank` one. It takes no description. A file with an untitled fence **before** its first `## ` section cannot be edited this way
(`artifact.not_serializable{reason: variables}`): an edit would drop those vars. A `## ` section with **no** `vks` fence is not part of the
model (the parser skips it, §2) and is dropped by any rewrite (`artifact.update` and every Variables edit alike). The emitted fence body is capped at 64 KiB (§9.7)
for every writer. Var names follow the token grammar (§4.1, `VK-` + identifier, no dots); a prefix-less
key (`API_URL`) may be set, renamed or deleted, never added. Names are unique per sub-set; headings are trimmed, non-empty and
unique per file.

### 13.2 Listing and search

Variables files are found under `Variables/` at any depth. Symlinked directories are not followed. A call stops at depth 32,
10 000 entries (`.md` files and directories entered) or 64 MiB read (`walk.limit`, renamed from `vars.limit` in W6, M-2). A file that fails to read or parse is listed with its error; other `.md` files are
skipped; a missing `Variables/` lists nothing. Search is case-insensitive over file title, description and tags, sub-set heading
and description, var name and every string inside its value; a match keeps its ancestors and everything below it.

### 13.3 Scoring, apply, save

- **Score** of a non-empty sub-set against an artifact's variables (the render variable rule) and tags:
  `matchRatio × 0.7 + tagRatio × 0.3`. Results are ordered by score (descending), then path, then sub-set index.
  The response lists each file path once (matches refer to it by index) and the artifact's variables once; a
  sub-set's unmatched variables are the artifact's minus its matched ones.
- **Apply** returns the new values and one change per var: `filled` (old value absent or `""`), `overridden`, `kept`.
  Structured values are applied whole. Nothing is written.
- **Save** creates `Variables/<stem>.md` (or under a given `Variables/` subdirectory); the stem is the typed title's stem
  (§14.1: trimmed, white-space runs → `_`, case kept) and must pass the vault stem rule (§14.1); the H1 is that stem. An existing file is never overwritten. Empty values are kept (§3).
- **Render text** fills `<VK-…>` tokens in free text with values: the same response, rules and limits as rendering an
  artifact (§4.1, §10), with no file and no vault.

## 14. Vault file names and renames *(ruled — engine client-requests plan W2, 2026-10-29; ER-4, ER-6)*

### 14.1 The stem rule

A vault file is `<dir>/<stem>.md`. Every write that **creates a name** checks the **stem** of the last segment (the
`.md` excluded): `artifact.create`, the `newPath` of `artifact.rename`, the files `index.create` derives, and the
Variables files `vars.file.new` / `varsets.save` create. New directory segments are checked too (§14.1a). Updating, patching or deleting an existing file never checks its name, so no file a user already has
is stranded. The rule **rejects, never fixes**. Checks run **in this order**; the first failure decides the code:

| # | Rejected | Code |
|---|---|---|
| 1 | `<stem>.md` longer than 255 bytes (a stem over 252 bytes) | `naming.too_long{max: 255}` |
| 2 | empty after trimming | `naming.empty` |
| 3 | leading or trailing Unicode white space (space, TAB, NBSP, …) | `naming.edge_space` |
| 4 | a **leading or trailing** dot (`.hidden`, `trail.`) | `naming.edge_dot` |
| 5 | a **leading or trailing** underscore (`_x`, `__init__`) *(W8)* | `naming.edge_underscore` |
| 6 | any of `\ / : * ? " < > \|`; Obsidian's link characters `# ^ [ ]` *(W8)*; any inner Unicode white space (`a b`; also NEL, U+2028, U+2029) *(W8)* | `naming.illegal_char` |
| 7 | a control character: C0, DEL or C1; or an invisible format character U+200B, U+200E, U+200F, U+202A–U+202E, U+2066–U+2069, U+FEFF (ZWNJ U+200C and ZWJ U+200D are allowed) | `naming.control_char` |
| 8 | not in Unicode NFC form | `naming.not_nfc` |
| 9 | a Windows reserved name, whole or before the first dot with trailing spaces removed (`CON`, `con.txt`, `CON .txt`), ASCII case-insensitive: `CON PRN AUX NUL CONIN$ CONOUT$`, `COM0`–`COM9`, `LPT0`–`LPT9`, `COM¹ COM² COM³ LPT¹ LPT² LPT³` (`COM10` is allowed) | `naming.reserved` |
| 10 | ends in `.md`, ASCII case-insensitive (`x.md` would be `x.md.md`) | `naming.md_extension` |

Unicode letters are allowed in a typed stem (`café`, `日本語`); clients send names in **NFC** (`s.normalize("NFC")`). Since W8
a stem is a linkable, space-free name: `# ^ [ ]`, inner white space and edge `_` are refused, so every note's name works as an
Obsidian link and as its title (§1.5). The rule differs from the output-name rule (§5.1) in the leading dot, the 252-byte stem,
the format characters, NFC, `naming.md_extension` and these W8 rules (output names still accept `# ^ [ ]`, inner spaces and edge `_`).
A reserved name with a space before its dot (`CON .txt`) is now refused as `naming.illegal_char` (rule 6 runs first); it stays
refused. The
reserved list follows Microsoft's "Naming Files, Paths, and Namespaces" and applies on every OS, so a vault stays portable.

**Typed title → stem** *(W8)*: `StemTitle::from_typed(title)` — the title trimmed, every run of Unicode white space replaced by
one `_`; nothing else changes (case kept, no slugging, no truncation, no fallback): `Button Group` → `Button_Group`, `Café notes` →
`Café_notes`, `!!!` → `!!!`. The stem must then pass the rule; a failure is reported, never altered (`Con` →
`naming.reserved`, an empty title → `naming.empty`, over 252 bytes → `naming.too_long`). `vars.file.new` and `varsets.save` name
their file this way and write that stem as the H1. `index.create` *(W13)* names what it derives the same way, case kept: each
directory segment of a source path, and the file's name minus its extension, is `from_typed(segment)` with its **leading dots
dropped** (a dot only hides a name, and Obsidian ignores hidden files and folders: `.github` → `github`, `.cursorrules` →
`cursorrules`, `.env.example` → `env`); `claude/CLAUDE.md` → `claude/CLAUDE.md` with H1 `CLAUDE`. A segment left empty is
refused `naming.empty{segment}` (`segment` the source segment as given: `" .."`, `.`), a stem left empty `naming.empty`; then
§14.1a judges the directories and this rule the stem, rejecting, never fixing (`__init__.py` → `naming.edge_underscore`,
`Cafe\u0301.ts` (NFD) → `naming.not_nfc`). The member's `MDArtifact_SugDir` keeps the source folder as given (`.github`). `naming.check` answers both questions without a vault: a
given `fileName` is checked as given; without one the stem of `title` is derived and checked.

### 14.1a Directory segments

Each **new** directory segment below the type directory of a name-creating write — the path of `artifact.create`, the `newPath`
of `artifact.rename`, the `dir` of `index.create` and the directories it derives, the `dir` of `vars.file.new` /
`varsets.save` — passes the stem rule without `md_extension` and with a leading dot allowed (a typed segment; the directories
`index.create` derives have lost theirs already, §14.1): `too_long` (255 bytes), `empty`,
`edge_space`, `edge_dot` (trailing only), `edge_underscore`, `illegal_char`, `control_char`, `not_nfc`, `reserved`. A refusal carries the param
`segment`; the W8 rules (edge `_`, `# ^ [ ]`, inner white space) apply to new segments too; the check runs before anything is created, so a refusal creates no directory. A segment whose directory **already
exists** is accepted even if it fails a rule (a Finder-made NFD folder keeps working) — except a **reserved** name, which is
always refused. `index.create` therefore refuses a source path with a directory named like a device (`aux/x.ts`). Directory
segments are checked before the stem. A segment that is not already a folder under exactly its name is also judged by the
case rule of §14.1b (W13).

### 14.1b Across operating systems

The rules are the union of what Windows, macOS and Linux refuse, so a vault that passes them can be opened on any of the three.
NTFS and APFS fold case (`Café.md` and `CAFÉ.md` are one file there). Since W8 the engine refuses on **every** OS a new
name that folds equal (NFC, then lower case) to another entry in its folder: `file.exists{path, actual}`, `path` naming the
existing file — for `artifact.create`, `artifact.rename`, a title patch, a block promotion, `vars.file.new`, `varsets.save`,
`index.create`, `leetcode.create` and `leetcode.write`; never an overwrite. Since W13 the same holds for every **new directory
segment** of those writes (§14.1a): a segment that is not a folder under exactly its name and folds equal to another entry of
its parent (`Snippets/Claude/x.md` beside `Snippets/claude/`) is `file.exists{path}`, `path` the existing folder (no `actual`:
a folder has no hash), nothing created. The comparison is on exact names, not the file system's lookup, so the answer is the
same on every OS. A folder already present under its exact name is used, never judged (a vault that holds both `a/` and `A/`
keeps working). For a type located at the vault root (§15) the parent's entries include other types' folders; `path` is then
the colliding entry re-rooted under the type folder. Clients send folder names exactly as `artifact.tree` lists them (a
`Gen/` request beside `gen/` is refused on macOS and Windows too). Within one `index.create` the folders it derives are folded against each other too: `claude/x.md` and
`Claude/y.md` in one request are refused `file.exists{path}`, `path` the first spelling's folder under `dir`; never rewritten,
nothing written. Every accepted name in the engine's test list (`a_b`, Unicode, a 252-byte stem) is created and read
back on each OS in CI.

### 14.2 Rename

`artifact.rename` moves `path` to `newPath` **in the same type directory** (sub-folders allowed). `newPath` obeys
the artifact path rules and the stem rule; a target outside the type directory, also through an in-vault symlink,
is `artifact.bad_path`; `newPath == path` is `op.bad_request`. Every path rule is checked before the content hash
(`file.conflict`). An existing target is never overwritten (`file.exists`). Without a model the bytes move
verbatim (the hash is unchanged, the file is never parsed); with a model the moved file is written from it with
exactly the guards of `artifact.update`. The new file is published by hard link before the old one is removed, so
a crash leaves the old file, or both, never neither. A rename that changes only letter case renames in place (the source is
not a collision with itself, §14.1b). With a model the new H1 must be the new stem (§1.5).

### 14.3 Links on rename

- **Template-index links** to the old path, in every link form and anywhere in an index's body (not only its member
  callout, §8.2; protocol 3.0, W10), are found in the old path's type directory (a link resolves only below its
  index's own directory, §8.3) with the bounded walk (§13.2 caps); the comparison is ASCII case-insensitive and byte-exact
  otherwise, so an NFD link does not match an NFC name. A walk that stops early adds one `rename.links_unchecked` (`limit`,
  `max` when a cap stopped it); the rename itself has succeeded.
- **By default they are reported, never rewritten:** one warning `rename.index_link{index, link}` per (index, link) — `index`
  the index's vault path, `link` the raw link target (alias and anchor stripped).
- **With `updateLinks: true`**, after the move, each linking index gets only its link targets rewritten: anchors, aliases, labels
  and every other byte stay (a BOM and CRLF included). A wikilink target is the text before the first `|`, then before the first
  `#`, trimmed; a markdown target is the trimmed `(…)` content, so `[x](a.md "t")` and `[x](a.md#h)` never match and stay
  untouched. The whole target becomes the new path relative to the index (`./sub//a` is normalised), with `.md` only if the link
  had one (any case, written `.md`). Each index is all-or-nothing: on success it is listed in `updatedIndexes: [{path, hash}]`;
  on failure it stays byte-identical and gets `rename.link_update_failed{index, reason}` followed by its `rename.index_link`
  warnings. Reasons: `unreachable` (the new path is not below the index's directory), `unlinkable` (the new path holds `#`, `|`,
  `[`, `]`, `(`, `)` or does not survive a round trip through §8.2), `not_patchable` (not valid UTF-8, the body cannot be located
  exactly, a guard refused, over the size limit, or the index resolves outside the type directory), `conflict` (the file changed
  or vanished after it was read), `write_failed` (any other write error). Several indexes are not one atomic write, and the rename
  is never undone. Spaces and `%` in a new name are accepted; Obsidian may not resolve such a markdown link.
- **Not touched:** the moved file's own links. A moved index keeps its text and its links now resolve from the new directory; in
  update mode a self-link of the moved index is neither rewritten nor warned about (default mode warns).
- **Obsidian wikilinks** in other notes are neither scanned, rewritten nor reported. Obsidian resolves them by
  name and rewrites them only for renames made inside Obsidian.

---

## 15. Type locations and virtual paths *(ruled — type-locations plan W1, 2026-11-04)*

Every path on the wire is **virtual**: `<TypeDir>/<rel>`, where `<TypeDir>` is the type's fixed directory name (§5). The engine
maps it to a physical file through the type's **location** (machine file §12.1, `[types.<T>]`). Clients never see, build or
store a physical path; the location is the only place a user names one.

| Keys in `[types.<T>]` | Physical path of `<TypeDir>/<rel>` |
|---|---|
| none (no table) | `<session vault>/<TypeDir>/<rel>` — today's layout, identity mapping |
| `vault` only | `<vault>/<TypeDir>/<rel>` |
| `dir = "D"` (± `vault`) | `<vault or session vault>/D/<rel>` — `D` pinned: its canonical path must stay `D` |
| `root = true` (± `vault`) | `<vault or session vault>/<rel>` |

- **Shape rules** (else `config.location_invalid{type, reason}`): `vault` absolute (`vault`); `dir` one valid directory
  segment (§14.1b), no `/` or `\`, not `.`-prefixed (`dir`); not both `dir` and `root` (`both`); a table with `root = false`
  and no `dir` (`neither`); a non-table entry (`shape`).
- **No overlap** (else `config.location_conflict{type, other}`, checked over every type's effective location, defaults
  included): no two types share one canonical vault + directory; a type at `root = true` has its vault to itself.
- **Session vault** (`--vault`, `vault.use`, the default) applies to types without their own `vault`.
- **Root locations** hide `.`-prefixed entries from listings and walks, and refuse any path with a `.`-prefixed segment.
- Index links (§8) are relative inside a type, so they are unaffected by its location.
- The machine file is read per operation: a hand edit takes effect on the next call; a corrupt file makes type-scoped
  operations return `config.invalid`, also under `--vault`.

**Setting a location** (`types.set_location`, W2) changes where a type's files are read and written; it never moves a file. The
request names `vault?`, `dir?`, `root?` and maps to the keys above: nothing → the table is removed (default layout); `vault`
alone → `vault` only; `dir` → `dir` (pinned, even when it equals `<TypeDir>`, unlike the default); `root: true` → `root = true`;
`dir` with `root: true` is `both`, `root: false` without `dir` is `neither`. A location without `vault` follows the session
vault. The type dir is created at the new location only when that vault's own `.mda/config.toml` says `enabled = true`.

**Moving a type** is two calls. `types.move.plan` writes nothing and lists the `.md` files at the current location with their
hashes, every target that already exists, and the bytes to copy. `types.move.apply` takes that `files` list and: walks the source
again (a different file set is `move.plan_stale`, a changed file `file.conflict`), copies each file to the target without
clobbering (`move.target_exists`), verifies each copy, **switches the location**, then deletes each source. Any failure before the
switch removes this call's copies and leaves the location and the sources as they were. A crash between the switch and the deletes
leaves the sources at the old location, reachable by no operation: delete leftovers by hand (an undeletable source is the warning
`move.source_kept`). The move creates the target dir even when the type is not enabled in the target vault. Only `.md` files move:
other entries and symlinks stay, warned as `move.left_behind{count}`. Refused before any copy: a file that would land on a
`.`-segment path at a root location (`move.bad_path`), and a target dir inside a root source in the same vault (`move.overlap`).
A `to` equal to the current location needs no special case: every file is `move.target_exists`. A copy the undo cannot remove
(edited meanwhile, or an I/O failure) stays; the next `plan` lists it in `conflicts`.
