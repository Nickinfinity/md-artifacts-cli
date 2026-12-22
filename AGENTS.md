# AGENTS.md

Guidance for AI agents working in this repository. **Trust the tree over this file** where they
disagree, and fix this file in the same change.

> **Status (2026-12-22): W13 of plan `refactoring-reformat` (MAC-45) — CLI recreation trials, done**: 19 real notes (every type, an index, LeetCode)
> rebuilt through `mda` CLI subcommands only in an empty vault, judged by a local oracle (bytes, else equal read / render / naming): 11 byte-exact,
> 8 functional (canonical form), 0 open; no CLI gap; gate 2361 / 0 / 3; parity and real-vault validate unchanged; fixes:
> `leetcode write` over a `leetcode new` skeleton fills the skeleton's empty config fence instead of leaving it (`emit/assemble/cfg.rs`, LEETCODE §3.9);
> `mda index create --dir` help: vault-relative, type folder included (`Templates/gen`); ARTIFACT §7.6
> reconciled with §7.3 (a Fragment's defaults fence after each `%%MD:end%%`, a WholeFile's one fence under `vars:`).
> CLI gaps (D-185): `index.create` names members with case kept (`StemTitle::from_typed`, every derived segment's leading dots dropped, links
> unique case-folded; `slugify` and `index.unsluggable` gone; `IndexBuilder::member_link`); `--model` help lists every model field (`MODEL_HELP`),
> `leetcode write --file` points at LEETCODE §10 / §10.5, `artifact prefill --source file` needs `--file-name` (`tests/cli_help.rs`).
> D-186: a new directory segment folding equal to a sibling entry is refused `file.exists{path}` on every OS (`CaseCollisionRule::judge_dir_at` from
> `check_dirs`; `index.create` also folds its derived folders within one call).
> **Status (2026-12-21): engine `0.17.0` — plan `refactoring-reformat` complete (W1–W12, MAC-33…MAC-44)**: the release is engine
> **0.17.0** with protocol **3.0** (user ruling: not 1.0.0; D-8 amended, D-182); PR `feature/refactoring-reformat` → `develop`, tag
> `v0.17.0` after the merge; the extension cutovers (D-6) follow in their repos.
> **Status (2026-12-21): W12 format of plan `refactoring-reformat` (MAC-44) — breaking**: `vault.validate` reports a refused note with
> exactly the loaders' one refusal (`LoadRefusalRule` = `LoadRefusal::first`, `artifact.no_payload` now an error; spec `IsRefused` gates every
> other generic rule, D-181) and warns `artifact.payload_shape{path, expected: bash|one_block|yaml_vks}` (`PayloadShapeRule`, `ShapeVisitor`
> over `DocumentMapper::model_of`), `artifact.type_mismatch{path, type, dir}` (`TypeFolderRule`), `artifact.unknown_type{path, found}`
> (`UnknownTypeRule`, raw `MDArtifact_Type`); `rename.link_update_failed{reason: unlinkable}` kept and pinned (D-171); fixture
> `vault_validate_w12/`; `CREATING_A_PLAN.md` Block B / §4 carry the OOP rules (D-175); release (engine 1.0.0, tag) is W12r, gated on the
> extension cutovers (D-6, D-172); protocol 3.0 (unreleased).
> **Status (2026-12-21): W12 seam of plan `refactoring-reformat` (MAC-44) — behaviour-neutral**: `vault.validate`'s checks are
> `ValidationRule`s (Strategy) in a `RuleSet` (Composite) gated by `ValidationSpec`s (Specification; `AndSpec` / `OrSpec` / `NotSpec`,
> `SpecExt`, `IsKind`, `IsLeetCode`, `HasParsed`) — `mda-core/src/validate/` (pure rules) + ops `validate/rules.rs` (`TitleRule`, `StemRule`,
> `LeetCodeRule`); `validate` is a shell (R0 read errors, one `RuleSet` per call); `LoadRefusal` the one owner of the load refusals
> (`refuse_no_payload` = `first`, `LoadRefusalRule` = `all` minus `no_payload`); `Severity` and 8 codes moved to core (`error/validate.rs`,
> ops re-exports); `crates/mda/tests/architecture.rs` (every `pub struct` / `pub trait` names its `Pattern:` — 152 docs added; dependency
> direction; no interior-mutable statics but `TMP_COUNTER`, D-173) over `tests/source_scan/` (the three scanner copies merged); protocol 3.0 (unreleased).
> **Status (2026-12-21): W11 format of plan `refactoring-reformat` (MAC-43) — breaking**: LeetCode exercises on the
> design note's format: own keys `LeetCode_Type|Difficulty|Status|Algorithm` (+ `MDArtifact_SugDir`, `tags`; `LeetCodeProperties::KEYS`,
> read only from the frontmatter, a fence-set one warned `leetcode.config.key_in_frontmatter` and ignored, D-159); title = the H1 = the
> stem (`TitleCheck` now runs for LeetCode: `leetcode.write` refuses `artifact.title_mismatch`, `vault.validate` warns; `artifact.repair_title`
> still `artifact.unsupported_type`); statement to the first heading of any level; every section `##` (languages `###`, labels `####`);
> `## Rules` first-class (`rules?` on the exercise, `sections::extract_rules`, emitted after the config fences); `leetcode.create` without
> `title` (stem from `path`, optional `rules`; `SkeletonBuilder`); `leetcode/guard.rs` → `guard/{mod,outcome,tests}.rs`; specs LEETCODE §1–§3,
> §10, ARTIFACT LeetCode row / §1.5 / §11, PROTOCOL 3.0 row + §7.3; D-159…D-164; protocol 3.0 (unreleased).
> **Status (2026-12-20): W11 seam of plan `refactoring-reformat` (MAC-43) — behaviour-neutral**: the LeetCode exercise behind
> classes: `LeetCodeSectionsPayload` (`payload/leetcode_sections.rs`, Adapter over `leetcode/` parse / emit / patch; the LeetCode kind's
> payload, `UnsupportedPayload` deleted), `LeetCodeProperties::head` → `LeetCodeHead` (the frontmatter scalars; the `fm.rs` config
> accumulator stays), `LeetCodeRoundTripGuard` + `SkeletonBuilder` (free `write_guard` / `outcome_guard` / `skeleton` gone), edits
> `RecordOutcome` / `ReplaceExercise` (`edit/leetcode.rs`), `Edited::Unchanged` (no write, no event), `EditError::LeetCode` →
> `leetcode.not_serializable` (`error.rs` `leetcode_refused`), `RewritePolicy` (`services/artifact/policy.rs`: pre-refusals + title check
> per kind) in `ArtifactRewriter`, `LeetCodeService` (`Services.leetcode`; the four `leetcode.*` ops, tree summaries and validate rules
> are shells over it; `record_outcome` and `write` replace through the rewriter); `leetcode_write.rs` → `leetcode_outcome.rs`; protocol 3.0 (unreleased).
> **Status (2026-12-11): W10 format of plan `refactoring-reformat` (MAC-42) — breaking**: `paths` gone (model, key, limit);
> `MDArtifact_SugDir` only on Template / AIAgentsInstructions (D-135): candidates = entries (tokens rendered with the request's
> `values`) then the mirrored folder / anchor, one folder rule for entries and `destDir` (`DestinationResolver::folder`:
> `safe_rel_path` + `OUTPUT_RULES`, D-149), `naming.output` `candidates`, `sugdir.duplicate`; output name typed →
> `Template_FileName` → stem + extension (`template.extension_mismatch`); folders via `PathProvisioner::ensure_dirs`
> (`createdDirs`, `path.not_dir`); index members only in the first `> [!example] Index:` callout (`LinkResolver::members`,
> `INDEX_CALLOUT` in `names/`; other forms skip `index.link_form{form}`, `index.second_callout` warning), `ArtifactIndex::conflicts`
> (`index.output_conflict{path, members}`: plan per step, run refuses before any write), `index.create` writes `MDA_Index.md` +
> members' SugDir; healing `LinkHealer` (`Heal`) + `HealLinks` + op `index.heal` (`index/heal.rs`, `mda index heal`); protocol 3.0 (unreleased).
> **Status (2026-12-10): W10 seam of plan `refactoring-reformat` (MAC-42) — behaviour-neutral**: delivery is a `Delivery` Strategy per
> kind (`WholeFileDelivery`, `FragmentDelivery`, `NoDelivery`; `ArtifactKind::delivery()`, `writesFile` derived from it) planned by
> `DeliveryPlanBuilder` + `DestinationResolver` (`mda-core/src/delivery/`) and written by `DeliveryService` (`Services.delivery`);
> `PathProvisioner::ensure_dirs` (one contained `create_dir` per segment, returns the new dirs); wikilinks are `WikiLink` +
> `LinkResolver` (`mda-core/src/index/`, index scan and the rename rewrite; `multi_index.rs` gone); `Deliverable` / `WholeFileArtifact` /
> `ArtifactIndex` / `DeliverableFactory`, `IndexBuilder`, `LinkHealer` + `HealLinks` (declared; healing is the W10 format);
> `PlannedCommand` (`types.move`, `index.plan|run`) and `BatchCommand` (one Proxy pass, children of the same class; `index.run` steps);
> `exists_actual` → `ErrorTranslator`; protocol 3.0 (unreleased).
> **Status (2026-12-10): W9 format of plan `refactoring-reformat` (MAC-41) — breaking**: Fragment kinds (Snippet, Command, AIPrompt) bind
> defaults **per block only** (a `##` block's fence after its code fence; a flag region's fence in the gap after its `%%MD:end%%`, written
> there; AIPrompt now `BlockScope`); a multi-block Fragment's top-level `vars` is `[]`; WholeFile kinds and index notes have **one** fence
> (`FileScope`, the `block_defaults` cap); refusals `artifact.defaults_unbound{path}` / `artifact.defaults_duplicate{path}` in
> `refuse_no_payload` (detection `VarScope::refusal` → `DocumentParser::defaults_refusal`; `vault.validate` errors); fixture
> `vault_defaults/`; conformance `w9-*` (+ 5 flipped, D-131); protocol 3.0 (unreleased).
> **Status (2026-12-10): W9 seam of plan `refactoring-reformat` (MAC-41) — behaviour-neutral**: render runs as `DirectiveNode`s over one
> `RenderContext` (`render/interp/`, `eval.rs` gone); join is one `JoinStrategy` struct per technique + `JoinRefusalScanner` (`render/join/`;
> `JoinTechnique::strategy()`); `TerminalSafety` (`render/safety.rs`, `has_terminal_control` gone); `VarScope` (`FileScope`, `BlockScope`;
> `payload/scope.rs`, `ArtifactKind::var_scope`, `PayloadReader::read(content, layout, scope)`; seam: both bind as before); `DocumentBuilder`
> (`document/builder.rs`, `index_create::model` gone); `PrefillInput` per source, `TreeLister` + `TreeEntrySummarizer`, `VariablesEditor`
> (`Services.variables`) in `mda-ops/src/services/`; `SetScorer` / `SetApplier` (`varset/`, free `score` / `order` / `apply` gone); op cases
> `render.text/limit_{output,iterations}`; protocol 3.0 (unreleased).
> **Status (2026-12-09): W8 follow-ups (MAC-40)**: D-118 — Markdown payloads are always `%%MD:` flags, every other payload a
> fence in its language; the writer turns all-Markdown models into flags (`payload/write.rs` `markdown_payload`; `language::is_markdown` the one
> predicate), a note with a Markdown payload fence (or a fenced `AIPrompt`) is refused `artifact.markdown_fence{path}` (`refuse_no_payload`,
> `vault.validate`), guard `crates/mda-core/tests/no_markdown_fence.rs`; `MDArtifact_SugDir` kept on every rewrite (shared `SUG_DIR`, wire `sugDir`);
> `repair_title` keeps an untitled note's first line as body text.
> **Status (2026-12-09): W8 format of plan `refactoring-reformat` (MAC-40) — breaking**: H1 = file stem (`TitleCheck`,
> `services/artifact/title.rs`, the one owner of `artifact.title_mismatch{h1, stem}`: `artifact.read` / `vault.validate` warn, every write
> refuses; LeetCode exempt); `artifact.repair_title` (`artifact_write/repair.rs`, `RepairTitle` edit); the stem rule refuses `# ^ [ ]`,
> inner white space and an edge `_` (`WikilinkCharRule`, `WhitespaceRule`, `EdgeUnderscoreRule`, code `naming.edge_underscore`; `OUTPUT_RULES`
> unchanged); typed title → stem `StemTitle::from_typed` (`default_stem` deleted; `index.create` keeps `slugify`); case collisions
> `CaseCollisionRule` (`services/artifact/collision.rs`, `file.exists{path, actual}`, every OS); a title patch is a rename
> (`ArtifactRenamer::rename_with`); `artifact.block.add|delete` (`artifact_write/block.rs`, promotion = rename + rewrite under `StepRunner`);
> `Containment::plain` / `check_dirs_in` ask `ReservedRule` directly; fixtures `vault_titles/`, `vault_blocks/`; protocol 3.0 (unreleased).
> **Status (2026-12-03): W8 seam of plan `refactoring-reformat` (MAC-40) — behaviour-neutral**: name rules are `NameRule` structs in three
> `NameChain` statics (`mda-core/src/naming/rules/`; `Mode` / `check` / `validate_*` gone, guard `tests/no_old_name_check.rs`), `StemTitle`,
> `OutputNamePolicy` via `ArtifactKind::output_name`; `mda-core/src/edit/` (`DocumentEdit` with `mode()` → `Edited::{Model, Bytes}`, the
> Variables / update / patch / tags edits; `RepairTitle`, `AddBlock`, `DeleteBlock` declared for the format); `Services.artifacts`
> (`ArtifactService` Facade: reader, creator, `ArtifactRewriter` Template Method, renamer, deleter; op fns are thin shells;
> `artifact_rewrite.rs` deleted, `artifact_write.rs` split into `artifact_write/`); domain events (`EventPublisher::standard()`,
> `LinkRewriter` subscriber returning `EventOutcome`; `rename_links` → `events/links/`); `StepRunner` + `ReversibleStep` (type move as
> copy / verify / switch / delete steps, `MovePlan`, `TypeMoveCommand`); protocol 3.0 (unreleased).
> **Status (2026-12-02): W7 format of plan `refactoring-reformat` (MAC-39) — breaking**: title / description leave the
> frontmatter: the H1 right after the frontmatter is the title, the lines under it the description (`document/head.rs`, one owner;
> no H1 → no title, D-76; wire fields unchanged, D-77; LeetCode keeps its keys until W11); the writer refuses titles with line
> breaks / controls and descriptions that would end early (`artifact.unrepresentable{field: title|description}`); `artifact.patch`
> title / description are body edits (`PropertySchema::rank`, `Refusal::NoFrontmatter` gone); flags are exactly `%%MD:start [name]%%` /
> `%%MD:end%%` at column 0; one line-based fence rule (`payload/read/fence.rs`: backtick runs ≥ 3, closed by a run at least as long,
> writer lengthens fences; `~~~` is text); Markdown Templates are written with flags (`payload/markdown_template.rs`,
> `MarkdownTemplatePayload`); guards `no_old_names` (old `title:` / `description:` keys, the pre-3.0 flag marker; spec / AGENTS.md frontmatter
> examples scanned); protocol 3.0 (unreleased).
> **Status (2026-12-02): W7 seam of plan `refactoring-reformat` (MAC-39) — behaviour-neutral**: the document pipeline:
> `mda-core/src/document/` (`Document`, `DocumentMapper` (wire ⟷ domain), `DocumentParser` walking `ScanState` / `PayloadScan`,
> `DocumentWriter` with the mandatory `RoundTripGuard` (field pairs via the `DocumentVisitor` `walk`), `Patcher`, `SerializeError`,
> `FmField` / `CodeTarget` / `PatchError`) and `mda-core/src/payload/` (`PayloadReader` / `PayloadWriter` / `PayloadPatcher` →
> `PayloadFormat`; `SingleFencePayload`, `MultiFencePayload`, `FlaggedMarkdownPayload`, `VariableSetsPayload`, `IndexListPayload`,
> `UnsupportedPayload` (LeetCode, Null Object) as Flyweight statics; readers `payload/read/`, writers `write.rs`, patchers `patch.rs`;
> the contract suite `payload/contract.rs`, feature `test-fakes`); `ArtifactKind::payload(layout)` (`payload::standard` for the
> generic kinds); `vks/visit.rs` `VarValueVisitor` (`EmitVisitor`, `LimitVisitor`, `SearchTextVisitor`); `serialize/`, `patch.rs`,
> `parse/{fence,blocks,flags,frontmatter}.rs` deleted (`parse/` keeps `text`, `tokens`, `fm_lines`); guards
> `crates/mda-core/tests/no_unguarded_write.rs` (the frontmatter opener only in `document/writer.rs`); protocol 3.0 (unreleased).
> **Status (2026-12-02): W6 format of plan `refactoring-reformat` (MAC-38) — breaking**: own frontmatter keys are prefixed
> (`Template_Extension`, `Template_FileName` (wire `outputFileName`, new model field), `AIAgentsIns_Provider|Model|Version|Target`,
> `Command_Env`), the index flag is `MDArtifact_Index`; `language` left the frontmatter (the payload's fence carries it; D-60);
> parse reads only the resolved kind's keys (`ArtifactKind::props()`), emit iterates them, the guard refuses a foreign-kind field
> `artifact.unrepresentable{field, reason: round_trip}` (D-67); `UnionProperties` deleted; `initialize.types` rows end with
> `propertyKeys` (`TypeCatalogRow`); guard `no_old_names.rs` bans the old keys inside frontmatter blocks; protocol 3.0 (unreleased).
> **Status (2026-12-02): W6 seam of plan `refactoring-reformat` (MAC-38) — behaviour-neutral**: `mda-core/src/properties/`
> (`PropertyKey` statics with a read / write Strategy each, `PropertySchema` (`keys`, `find`, `rank`), `SharedProperties`, `CompositeSchema`,
> per-kind schemas, `UnionProperties` (seam reads: every key for every type; deleted in the W6 format)); `ArtifactKind::props()`; `names.rs` →
> `names/{mod,types,keys}.rs`; parse / emit / guard / patch and the LeetCode `CANONICAL_ORDER` go through the schemas (`FRONTMATTER_KEY_ORDER`
> deleted; guards `crates/mda-core/tests/{no_key_order,no_leetcode_key_literals}.rs`, `no_key_literals.rs` widened).
> **Status (2026-12-02): W5 format of plan `refactoring-reformat` (MAC-37) — FT-01 names, breaking**: the on-disk type key is
> `MDArtifact_Type` (`names::KEY_TYPE`; the wire field `artifactType` keeps its name, D-41), the agent type and its
> folder are both named `AIAgentsInstructions` (`TYPE_/DIR_AI_AGENTS_INSTRUCTIONS`; fixtures moved), the LeetCode discriminator reads the
> same key; `initialize.types` rows end with `kind` (`fragment|wholeFile|data|none`) and `prefix`; guard `crates/mda/tests/no_old_names.rs`
> (old names banned in code, fixtures, op cases, conformance, specs, AGENTS.md; PROTOCOL §7 exempt); protocol 3.0 (unreleased).
> **Status (2026-12-01): W5 seam of plan `refactoring-reformat` (MAC-37) — behaviour-neutral**: `mda-core/src/kinds/`
> (`ArtifactKind` trait (W5: `descriptor()`), `KindDescriptor` = the old `TypeInfo` row + `kind: DeliveryKind` + `prefix`
> (both off the wire until the W5 format commit), seven unit-struct kinds, `KindRegistry` (`all`, `descriptors`, `of`: the
> one table)); `registry.rs` keeps `ArtifactType` + `info()` / `type_for_dir` over the registry (`TYPES` / `TypeInfo`
> deleted; guard `crates/mda/tests/no_types_table.rs`); `initialize.types` built by `mda_ops::system::catalog::TypeCatalog`.
> **Status (2026-12-01): W4 of plan `refactoring-reformat` closed (MAC-36) — seam, behaviour-neutral**: W4c moved every op onto
> `cx.session` / `cx.services` / `ErrorTranslator` (O4c.0 sweep, W4c0 hubs, W4c1 four op groups, W4c2 close): `Ctx`, the
> `dispatch` facade, the D-36 bridge, `serve::run(&Ctx)`, `vault::resolve`, `vault_error*` and every `mda-vault` free fn are gone
> (`read.rs`, `write.rs`, `rename.rs`, `vault.rs`, `listing.rs` deleted; bodies live in the `Fs…` adapters); startup resolution is
> `VaultResolver` inside `EngineBuilder::build`; `ArtifactReader::canonical` (contained real path), `StoreFactory::provisioner`,
> `VaultCheck` (vault validation), `Containment::plain`; tests build contexts with `mda_ops::testing::Fixture`; the op harness's
> in-process leg is an `Engine` client. Engine 0.16.0, protocol 3.0.
> **Status (2026-12-01): W4b of plan `refactoring-reformat` landed (MAC-36) — seam, behaviour-neutral, beside today's code**:
> `mda-ops/src/session/` (`Session` + `SessionState` State; `VaultResolver` chain `FlagStep` → `DefaultStep`; `VaultInspector`),
> `mda-ops/src/services/` (`Services`: `StoreFactory` / `FileSinkFactory` + Fs and `MemoryStoreFactory` impls, the machine
> `ConfigStore`, `ErrorTranslator`), `location/resolver.rs` (`LocationResolver`, `TypeLocation` = the moved `Place`),
> `mda/src/engine.rs` (`EngineBuilder` → `Engine`: the composition root; CLI and `serve` built from it, formatter injected);
> `ExecutionContext {ctx, session, services}`; `InProcessClient` bridges `Ctx` ⟷ `Session` per call (D-36) until W4c moves
> every op onto the session and services and deletes `Ctx`, `dispatch` and the free vault fns.
> **Status (2026-12-01): W4a of plan `refactoring-reformat` landed (MAC-36) — seam, behaviour-neutral**: the storage ports
> `mda-core/src/ports/` (`ArtifactReader`, `FileWriter`, `ArtifactMover`, `ArtifactStore`, `PathProvisioner`, `ConfigStore`,
> `VaultWalk`; `StoreError` = the moved `VaultError`, re-exported by mda-vault under its old name; `WalkBudget`, `normal_only`,
> `DirState`, `DirListing`, `WalkCaps`) and `mda-core/src/hash.rs` (`ContentHash`); the `Fs…` adapters `mda-vault/src/adapters/`
> (`FsArtifactStore`, `FsFileWriter`, `FsPathProvisioner`, `FsConfigStore`, `FsVaultWalk`, with `Containment`, `ByteLimits`,
> `HashGuard` inside; the old free fns delegate until W4c); the memory fakes `ports/memory/` and the contract suites
> `ports/contract/` (feature `test-fakes`), run against both (`mda-vault/tests/contract.rs`, `memory/tests.rs`);
> `mda-ops/src/error/translate.rs` (`ErrorTranslator`, the one `StoreError` → `OpError` mapping; `vault_error*` delegate).
> **Status (2026-12-01): W3 of plan `refactoring-reformat` landed (MAC-35) — format, breaking**: the old format and protocol 2.x
> are gone: `migrate.*` / `mda migrate` and `mda-core/src/migrate/` deleted; every old-format detector deleted (`vars.fenceless_section`,
> `vars.untagged_defaults`, `migrate.pending`, `vks.mixed_dialect`, `leetcode.rule.legacy_type|body_key`, `leetcode.frontmatter.ignored_key`,
> the LeetCode `test.type` shape derivation, `Discriminator::Lowercase`); bare bodies deleted: `PayloadKind = fence | flags | index`
> (an index note's layout is `index`, its body the member list); a non-index, non-Variables note with no fence and no flags is refused
> on every load and rewrite `artifact.no_payload{path}` (one owner `artifact::refuse_no_payload`); `system.ops` rows carry `class`
> (`read` / `vault_write` / `workspace_write` / `config`); fixtures `vault_validate/`, `vault_nopayload/` (vault_migrate gone);
> protocol **3.0** (no 2.x shim, untagged until W12), engine 0.16.0.
> **Status (2026-11-30): W2 of plan `refactoring-reformat` landed (MAC-34) — seam, behaviour-neutral**: every request implements
> `OpMeta + OpRun`; `ops_list.rs` is a `CommandFactory` static (`typed()`, `OpSpec`, `dispatch_in` gone); CLI (`CliAdapter`) and serve
> (`ServeAdapter` = `FrameCodec` + `RpcSession`) both run on `LoggingClient(InProcessClient)` → `GuardedExecutor(AllowAll)`; the five core
> files that held key literals read `names.rs` (guard `mda-core/tests/no_key_literals.rs`); guards `mda/tests/op_classes.rs` (§7.1 classes,
> formatter rows, deny-all sink) and `no_key_literals_cli.rs`; `system.ops` output unchanged (class internal until W3b).
> **Status (2026-11-30): W1 of plan `refactoring-reformat` landed (MAC-33) — seam, behaviour-neutral**: `mda-core/src/names.rs`
> (name catalogue + `prop_key`), `mda-ops/src/command/` (`OpMeta`/`OpRun` → `OpCommand`, `OpClass`, `ExecutionContext`, `respond`,
> `CommandFactory`, `OpCatalog`), `executor/` (`CoreExecutor`, `GuardedExecutor`, `Policy`: `AllowAll`/`AllOf`/`AnyOf`), `client/`
> (`EngineClient`, `LoggingClient`), `mda/src/debug/sink.rs` (`LogSink`), `cli/output/` (`OutputFormatter`), `serve/{codec,session}.rs`
> (`FrameCodec`, `RpcSession`); built beside the `dispatch` path, wired in W2; protocol 2.6, engine 0.16.0.
> **Status (2026-11-25): W8 of plan `type-locations-leetcode` done (MAC-31) — agent client trials**: cold `claude -p` sonnet
> clients, given only the format spec, PROTOCOL and `--help`, recreate real exercises through `mda`; first run 81/118, after one
> fix loop the minimum final set (all 22 project exercises, function regression, README probe, 11 variations, 3 other-leg) is
> 40/40 at pass@2. Fixes: CRLF normalised at `leetcode::parse` (F1), `leetcode.not_serializable{reason, field?}`, whole-number
> floats in request cases are integers (`model/de.rs`), new cases in multi-check layout writes bind to their check
> (`emit/assemble/grow.rs`, `checks::base_ref`), spec §10.3 mirror rule + §10.4 "Writing an exercise by hand"; harness
> `docs/conformance-gen/leetcode/agent_trials/` (local-only); protocol 2.6, engine 0.16.0, tag pending.
> **Status (2026-11-12): W7 of plan `type-locations-leetcode` landed (MAC-30) — real-vault round trip** — `leetcode.write`
> (`mda-ops/src/leetcode_put.rs`: create or hash-checked replace, re-parse guard `write_guard`), the opt-in layout carrier
> (`leetcode.read {layout}`, `leetcode/layout/`, spec §10.5), canonical emitters + assembler (`leetcode/emit/`, spec §3.9;
> `emit/quote.rs` the only quoting), the model deserializes (`model/de.rs`), HTTP test cases verbatim (§10.2); on the local
> harness `docs/conformance-gen/leetcode/roundtrip.py` all 87 real exercises recreate byte for byte, rewrite canonically and match
> the extension's parse (CLI and serve); protocol 2.6, engine 0.16.0, tag pending.
> **Status (2026-11-11): W4–W6 of plan `type-locations-leetcode` landed (MAC-27, MAC-28, MAC-29)** — the LeetCode parser
> `leetcode::parse` (`mda-core/src/leetcode/`: config blocks, frontmatter, cases, project/checks, packages, program, libs, sections;
> every `conformance/leetcode/` case green), `leetcode.read`, `artifact.tree` summaries (`TreeFile.leetcode`), `vault.validate`
> rules (`leetcode.rule.*`), pure patchers (`leetcode/patch/`), the skeleton (`skeleton.rs`, spec §3.8), `leetcode.record_outcome`
> (re-parse guard `guard.rs`, `leetcode.not_serializable{reason}`) and `leetcode.create`; CLI `mda leetcode read|outcome|new`;
> protocol **2.6**, engine `0.16.0` (no tag until W7 — real-vault round trip).
> **Status (2026-11-04): W3 of plan `type-locations-leetcode` Phase 2 landed (MAC-26)** — registry row 7 `LeetCode` (`Format`,
> `format: "leetcode"`, disabled by default; `types.list` rows carry `format`); spec `spec/LEETCODE_FILE_FORMAT.md` (imported from the
> extension at `84c437d`, §10 wire shape + the 36 `leetcode.*` warning codes `LEETCODE_WARNING_CODES`); wire model
> `mda-core/src/leetcode/model/` (`Serialize` only, `OrderedMap` keeps declared key order, `Default` = undeclared values; parser stub
> until W4); generic content ops refuse LeetCode paths/types `artifact.unsupported_type` before any I/O; `migrate.frontmatter`
> rewrites exactly `artifactType: leetcode` → `LeetCode`; protocol 2.6 unreleased (header 2.6 since W6).
> **Status (2026-11-04): type locations landed (MAC-24, MAC-25; plan `type-locations-leetcode` Phase 1)** — every wire path is
> virtual `<TypeDir>/<rel>`, mapped through the type's machine-file location (`[types.<T>] vault/dir/root`; resolver
> `mda-ops/src/location.rs`, write side `location/set.rs`, spec §15); `types.list` rows gain `location`; `types.set_location`,
> `types.move.plan|apply` (`mda-ops/src/types_move/`, copy → verify → switch → delete; walk `mda_vault::walk_md_move`);
> codes `config.location_*`, `move.*`; CLI `mda types set-location|move` (`cli/types.rs`, `cli/types_move.rs`, `--at`); protocol
> **2.5**, engine `0.15.0`.
> **Status (2026-10-31): W4 + W5 landed (MAC-21, MAC-22), one release** — W5: `updateLinks` on `artifact.rename` rewrites only the
> link targets of linking template indexes (`multi_index::rewrite_links`, `patch::patch_index_body`, `mda-ops/src/rename_links.rs`), response
> `updatedIndexes`, failures `rename.link_update_failed{index, reason}`, the rename never undone. W4: — Unicode slugs (`mda-core/src/naming/slug.rs`, NFC via `unicode-normalization`),
> cross-platform vault names (`naming.not_nfc`, format characters, complete Windows reserved list `naming/reserved.rs`, new directory
> segments checked with `segment`), `plain_path` at the engine boundary, CI matrix ubuntu/macos/windows (`.github/workflows/ci.yml`,
> `.gitattributes * -text`); protocol **2.4**, engine `0.14.0`.
> **ER-7 + ER-5 landed (MAC-19, MAC-20)** — `join` on `artifact.render` / `render.text` joins a rendered
> Command into one line or refuses `render.unjoinable{line, reason}` (never guesses; the scanner `mda-core/src/render/join.rs`,
> spec §4.3), response `joined: true`; `naming.output` (the write_file output name, nothing written); protocol 2.3, engine `0.13.0`.
> **ER-4 + ER-6 landed (MAC-17, MAC-18)** — vault file names: one stem rule
> `mda_core::naming::validate_stem` (spec §14.1; `naming.md_extension`, leading dot refused, C1 is `naming.control_char`) on every
> name-creating write, `default_stem` (252-byte slug); `naming.check` (pure); `artifact.rename` (verbatim or with a model, no clobber,
> `mda_vault::rename_new` publishes by hard link; index links warned `rename.index_link`, never rewritten; wikilinks untouched);
> protocol 2.2, engine `0.12.0`.
> **ER-3 landed (MAC-16)** — `containsEscape` flags every terminal control (C0 but TAB/LF, CRLF
> exempt; DEL; C1), one predicate `mda_core::render::has_terminal_control`; protocol **2.1**, engine `0.11.0`.
> **W7e landed (2026-10-20)** — the legacy `KEY=value` dialect is gone: defaults bodies are YAML only (a `K=v` line is
> `vks.mixed_dialect`), no unfenced `vars:` section, `migrate.vks.*` / `mda migrate vks` / `migrate.unfenced_vars` removed; protocol
> **2.0** (first major, PROTOCOL §7.2), engine `0.10.0`.
> **W7d landed (MAC-13)** — the defaults fence is ```` ```yaml VKs ```` (Obsidian highlights YAML; `VKs` keeps it
> apart from YAML code fences); ```` ```vks ```` is no longer read; owner `mda-core/src/parse/fence.rs` (`DEFAULTS_INFO`,
> `is_defaults_opener`, `untagged_defaults`); `vault.validate` warns `vars.untagged_defaults{info}`; protocol **1.2**, engine `0.9.0`.
> **W7c landed (MAC-12)** — lossless rewrite, protocol **1.1**, engine `0.8.0`: `artifact.read` reports `layout`
> (`fence`/`bare`/`flags`, region names, notes, `***` wrapping; `mda-core/src/model/layout.rs`, `parse/flags.rs` `scan_flags`), the
> model carries `layout` + `paths`, the emitter writes flags and bare bodies back (`serialize/payload.rs`; guard `serialize/guard.rs`),
> frontmatter lists are block lists with `tags` last (Obsidian style); update rewrites flagged/index files only when the model carries
> the layout/`paths` (a 1.0 client still gets `not_serializable`); spec §7.6, PROTOCOL §7.1; `scripts/vault_parity.py`.
> **W7 landed (MAC-11)** — protocol **1.0 frozen**, engine `0.7.0` (tag `v0.7.0`): `spec/PROTOCOL.md` (methods,
> error/warning codes with params, transport, compatibility, client notes) guarded by `crates/mda/tests/protocol_doc.rs`; `serve`
> hardened (five `protocol.*` codes, `message` = code, ids string or i64/u64 integer and never echoed when invalid, no batch, malformed
> id-less → −32600, notifications ignored); `typed` refuses non-object params; op cases pin `expect_error_params`; real-binary e2e
> (`tests/serve_e2e.rs`). Push notifications = W7b.
> **W6 landed (MAC-10)** — migrate + validate: `mda-core/src/migrate/` (frontmatter `type:` → `artifactType:`,
> legacy vks → YAML, surgical and idempotent), `migrate.frontmatter|vks.plan|apply` + `vault.validate` (`mda-ops/src/{migrate,validate}.rs`),
> `mda migrate …`, `mda vault validate` (exit 1 on errors); `walk_md` takes several starts with one budget; `vars.limit` renamed
> `walk.limit`; conformance kind `migrate` (35 cases); fixture `vault_migrate/`.
> **W5 landed (MAC-8)** — Variables-file edits: `mda-core/src/variables.rs` (sub-set addressing, shape
> transitions, the name rule), ten `vars.*` ops (`mda-ops/src/vars.rs` + `vars/requests.rs`, through the shared
> `artifact_rewrite::rewrite`), `mda vars …` (`cli/vars.rs`), the emitter's 64 KiB vks body cap, conformance kind `idempotent`
> (5 cases). **W5b landed (MAC-9)** — the bounded `Variables/` walk (`mda_vault::walk_md`: never follows symlinked dirs, caps depth 32 /
> 10 000 entries / 64 MiB), `vars.list|search`, `varsets.match|apply|save` (`mda-core/src/varset/`), `render.text`; `mda vars list|search`,
> `mda varsets …`, `mda render text`. **W4 landed (MAC-7).** The workspace exists: `mda-core` (model, type registry, parse incl.
> flags and `<VK-…>` detection, the vks codec reading legacy and YAML bodies and emitting YAML, the `.md`
> serializer with its re-parse guard (`index: true` emitted last; empty whole-file bodies frontmatter-only), the
> byte-surgical patcher, the render engine `render/` with the directive engine and its four expansion limits,
> `language.rs`, `naming.rs` (incl. `slugify`), `multi_index.rs` (`safe_rel_path`, index links)), `mda-vault`
> (containment, bounded reads, directory listing, atomic writes with the SHA-256 content hash, vault validation +
> create-only type dirs `vault.rs`, the two config files `config.rs`), `mda-ops`
> (`system.version`, `system.ops`, `artifact.read` (+ `hash`), `artifact.tree`, `artifact.create|update|patch|delete`,
> `artifact.render|write_file|prefill`, `index.plan|run|create`, `vault.inspect|select|list|use`, `config.get`,
> `types.list|set_enabled`, the session resolver), `mda` (CLI incl. `mda call`,
> `mda artifact show|ls|new|update|patch|rm|render|write-file|prefill`, `mda index plan|run|create`, `mda vault
> inspect|select|list|use`, `mda config get`, `mda types list|set-enabled`, `serve` with
> `initialize.types`, debug mode), the conformance harness (121 `parse` + 28 `serialize` + 40 `render` cases) and the
> op-case harness (per-leg fixture copies, `expect_files`, per-leg workspace + `expect_workspace_files`, per-leg
> machine config dir + `machine_config`/`expect_config_files`/`vault_flag`).
> Sections marked *(W0)* describe the tree; everything else (variables, migration) is the **target**,
> built by the engine-port plan's W4–W7 (`docs/plans/engine-port/`).
---

## What this project is

**`mda`** is the engine for **MD Artifacts**: an Obsidian vault of reusable snippets, commands,
templates, AI agent configs, AI prompts and variable sets, stored as `.md` files. It is the **only**
component that reads or writes the vault. One binary serves every client:

| Client | How it talks to `mda` | Status |
|---|---|---|
| **Command line** (humans, scripts, CI) | `mda <command> …` — human output by default, `--json` for the exact response | **first-class from day one** |
| **VS Code extension** (`md-artifacts-snippets_and_tools-vscode`) | spawns `mda serve`: JSON-RPC 2.0, newline-delimited, over stdio | engine-port plan |
| **TUI** | `mda tui` (ratatui) — everything the extension does **except inserting into a file** | reserved, plan TBD |
| **AI agents** | `mda mcp` — Model Context Protocol over stdio | reserved, plan TBD |

**Everything is a command.** Every operation any client can perform exists once, as a typed
operation in `mda-ops`, and is reachable from the CLI. A feature that exists only in the TUI, only
over RPC or only through MCP is a defect.

---

## Refactoring goal (current major work, decided 2026-11-30)

This is a **major refactoring** of the engine (and of both VS Code extensions) to create a **highly
decoupled project based on an OOP approach** (Rust traits and structs), with **reusable code**,
**design-pattern oriented**, following the **SOLID** and **DRY** principles. **Every piece of design and
code must follow this approach.** It applies the new artifact file format at the same time.

- **Patterns everywhere:** every trait and struct names its pattern role in its doc comment
  (`Pattern: <name> (<role>)`); plain data is a Value Object or a DTO. Each seam uses its pattern
  (Command per op, Adapter per outside edge, Strategy / Bridge for varying behaviour, Proxy for access,
  Decorator for safe-to-omit cross-cutting concerns, Facade per use-case, Composition Root for wiring).
- **Keep the design:** the class map is the design. Do not replace traits and structs with enums or free
  functions to save code; the size of the change does not matter. Minimal code applies only **inside** a
  class's body.
- **SOLID:** small role traits (e.g. `ArtifactReader` / `FileWriter` / `ArtifactMover`), constructor
  injection from one Composition Root, no Service Locator, no global mutable state.
- **DRY:** one class owns each behaviour (one rewrite path with `DocumentEdit`s, one `FileWriter`, one
  `PathProvisioner`, one `VaultWalk`, one name-rule set); the format lives only in the engine.
- **Security stays inside the adapters:** containment, limits and the content-hash check are
  collaborators inside the `Fs…` adapters, never removable decorators.
- **No old format:** no code reads, detects, converts or tolerates the old format; no compatibility with
  protocol 2.x clients.
- **Waves:** each wave is a behaviour-neutral **seam commit** (classes introduced over today's code; the
  gate, every conformance and op case, `scripts/vault_parity.py` and the LeetCode round trip unchanged),
  then the **format commit** through those classes.

The design lives in the Obsidian vault (`MD_Artifacts/Future_Features/Refactoring_&_Reformat/`:
`Class_Map`, `Design_Diagrams`, `Engine_Design_Patterns`, `Design_Review`, `Refactoring_Approach`, and the
spec drafts); the plan in `docs/plans/refactoring-reformat/`. **Trust the tree over this section** where
they disagree, as for the rest of this file.

---

## Branching and pull requests

**Work happens on `feature/<slug>`. Pull requests target `develop`, never `main`.** `main` is the
release branch and receives changes only by promoting `develop`. Remote:
`github.com/Nickinfinity/md-artifacts-cli`. `main` and `develop` are protected (PR required, one
code-owner approval, conversations resolved, no force-push or deletion); the sole owner's own PRs
merge with `gh pr merge --admin`.

```
feature/<slug>  ──PR──▶  develop  ──PR──▶  main
```

Commits: one per plan wave, Jira key(s) (`MAC-…`) leading the subject. **No AI attribution
anywhere**: no `Co-Authored-By` naming an AI, no "Generated with" footer, no AI wording in commits
or PR descriptions.

---

## Commands

```bash
cargo build                                   # debug build of every crate
cargo run -p mda -- <command> [--json]        # run the CLI
cargo run -p mda -- serve --vault <path>      # the JSON-RPC server (the extension's transport)

# The gate — run before every report, every commit:
cargo fmt --all --check \
  && cargo clippy --workspace --all-targets --all-features -- -D warnings \
  && cargo test --workspace --all-features
```

CI: `.github/workflows/ci.yml` runs this gate on ubuntu, macos and windows (push to main/develop/feature/**, PRs).

Toolchain: Rust **1.97.1** stable (rustc/cargo/clippy/rustfmt). **Not installed:** `cargo-deny`,
`cargo-nextest`, `cargo-insta`. Do not add them to the gate without a plan row that installs them.

---

## Workspace layout *(W0)*

```
md-artifacts-cli/
├── Cargo.toml                 # [workspace] members + [workspace.lints] + shared dependency versions
├── crates/
│   ├── mda-core/              # PURE domain — no I/O, no clock, no env, no stdout
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── model/         # ParsedArtifact, Block, Var, Frontmatter, ArtifactType … (serde)
│   │       ├── registry.rs    # `ArtifactType` (wire enum), `info()` / `type_for_dir` over `KindRegistry`
│   │       ├── kinds/         # THE artifact-type table (W5): ArtifactKind, KindDescriptor, DeliveryKind, one file per kind, KindRegistry
│   │       ├── language.rs    # language alias / fence / extension tables
│   │       ├── parse/         # shared text helpers only (W7): text.rs · tokens.rs (`TOKEN_PATTERN`) · fm_lines.rs (frontmatter block lines, `strip`, `body_range`, `key_of`)
│   │       ├── document/      # THE document pipeline (W7): Document, mapper.rs (DocumentMapper), parser/ (DocumentParser, ScanState), head.rs (title / description: the H1 rules, W7 format), writer.rs (DocumentWriter, `single_line`), guard.rs (RoundTripGuard), patcher.rs (Patcher), visitor.rs (DocumentVisitor), error.rs (SerializeError)
│   │       ├── payload/       # THE payload formats (W7): role traits + PayloadFormat, one unit struct per format (markdown_template.rs: Markdown Templates written with flags), read/ (fence.rs: THE fence rule, sections, flags scanner), write.rs, patch.rs, contract.rs (suite, `test-fakes`) ; leetcode_sections.rs (W11: LeetCodeSectionsPayload, the exercise Adapter: read_exercise / write_exercise / record; generic roles refuse)
│   │       │   └── text.rs    # JS string semantics (trim, line split) + decode
│   │       ├── vks/           # {mod, control, yaml, value, emit, visit}.rs — the vks codec (YAML only, read and emit; W7e); visit.rs VarValueVisitor (W7)
│   │       ├── render/        # token substitution + the directive engine (paths, each/end, join, limits); interp/ (W9: DirectiveNode nodes over RenderContext, build.rs), join/ (W9: JoinStrategy, one struct per technique, scanner.rs JoinRefusalScanner), safety.rs (TerminalSafety)
│   │       ├── names/         # THE name catalogue: types.rs (type / folder names), keys.rs (frontmatter disk keys), mod.rs (prefixes, `prop_key`) (W1; split W6)
│   │       ├── properties/    # THE frontmatter keys (W6): PropertyKey (disk, wire, shape, read/write binding), PropertySchema, SharedProperties, CompositeSchema, per-kind schemas, UnionProperties (seam-only)
│   │       ├── naming.rs      # NameError, NameField, `case_fold`, `node_stem` (§14.1); naming/reserved.rs; naming/rules/ (W8: NameRule structs, NameChain statics STEM_RULES / SEGMENT_RULES / OUTPUT_RULES); naming/stem.rs (StemTitle); naming/policy.rs (OutputNamePolicy: TemplateNaming, AgentTargetNaming, `output_name`)
│   │       ├── edit/          # THE edits (W8): DocumentEdit (mode + apply → Edited), EditContext, EditError; artifact.rs (UpdateDocument, PatchField, SetTags), vars.rs (the 8 Variables edits), title.rs (RepairTitle), blocks.rs (AddBlock, DeleteBlock); heal.rs (HealLinks, W10) ; leetcode.rs (W11: RecordOutcome, ReplaceExercise)
│   │       ├── delivery/      # THE delivery (W10): Delivery Strategy (whole_file.rs, fragment.rs, none.rs), plan.rs (DeliveryPlan, DeliveryRequest, DeliveryPlanBuilder), destinations.rs (WorkspaceAnchor, DestinationResolver: candidates, destDir rule)
│   │       ├── index/         # indexes (W10): wiki_link.rs (WikiLink, LinkForm, Member, MemberScan, RelPathError, LinkPlan), link_resolver.rs (LinkResolver: scan, members (the callout), plan_members, safe_rel_path, plan, rewrite), deliverable.rs (Deliverable, WholeFileArtifact), artifact_index.rs (ArtifactIndex, OutputConflict), factory.rs (DeliverableFactory), builder.rs (IndexBuilder), healer.rs (LinkHealer, Heal)
│   │       ├── varset/        # shapes, sub-sets, search text; score.rs: profiles, scores, changes (W5b); scorer.rs SetScorer, applier.rs SetApplier (W9)
│   │       ├── variables.rs   # Variables-file edits: sub-sets, vars, name rule, shapes (W5)
│   │       ├── leetcode/      # LeetCode exercises: model/ (the §10 wire types + layout carrier), the parser (W4), layout/ (block producer, W7), emit/ (canonical emitters + assembler, W7) ; guard/ LeetCodeRoundTripGuard (mod.rs write, outcome.rs), skeleton.rs SkeletonBuilder (W11)
│   │       ├── hash.rs        # ContentHash (SHA-256 hex; W4a)
│   │       ├── ports/         # storage ports (W4a): mod.rs traits · error.rs StoreError · types.rs · budget.rs WalkBudget · rel.rs normal_only · memory/ fakes · contract/ suites (feature `test-fakes`)
│   │       ├── validate/      # vault.validate's checks (W12): spec.rs (ValidationSpec, AndSpec/OrSpec/NotSpec, SpecExt, IsKind, IsLeetCode, HasParsed, IsRefused), subject.rs, finding.rs (Finding, Severity), rule.rs (ValidationRule), rule_set.rs (RuleSet), refusal.rs (LoadRefusal), rules/ (VarsErrorRule, LoadRefusalRule, MixedVariablesRule, TemplateExtensionRule, IndexCalloutRule, SugDirDuplicateRule, PayloadShapeRule, TypeFolderRule, UnknownTypeRule)
│   │       └── error.rs       # code constants by family (error/{vks,naming,render,leetcode,path,validate}.rs) + VarsError
│   ├── mda-vault/             # ALL filesystem access
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs       # `pub use` of core `StoreError` as VaultError (W4a)
│   │       ├── adapters/      # THE filesystem (W4): store (FsArtifactStore: read, list, dir_state, canonical, rename), writer (atomic temp → fsync → rename / hard link), provisioner (create-only dirs), config (FsConfigStore), walk (FsVaultWalk), vault_check (VaultCheck) + Containment, ByteLimits, HashGuard inside
│   │       ├── contain.rs     # `Root` (a canonical directory)
│   │       ├── config.rs      # machine config (known vaults, default) + <vault>/.mda/config.toml
│   │       └── location.rs    # the machine-file type locations (`location`, `set_location`, spec §15)
│   ├── mda-ops/               # THE command list — one typed request → response per operation
│   │   └── src/
│   │       ├── lib.rs         # PROTOCOL constant, re-exports (OpError, ops, CommandFactory, OpCatalog, EngineClient, Root, Containment)
│   │       ├── registry.rs    # `Source`; the facade `ops()` (catalog rows)
│   │       ├── system.rs · system/catalog.rs  # system.version / system.ops · TypeCatalog (the `initialize.types` rows from KindRegistry; W5)
│   │       ├── testing.rs     # `Fixture`: a Session + Services by constructor, for tests and doctests (W4c)
│   │       ├── session/       # Session (State), VaultResolver (FlagStep, DefaultStep), VaultInspector (W4b)
│   │       ├── services/      # Services (artifacts, events, factories), StoreFactory, FileSinkFactory (Fs + memory impls) (W4b); artifact/ (W8: ArtifactService Facade over ArtifactReaderService, ArtifactCreator, ArtifactRewriter (Template Method), ArtifactRenamer (`rename_with`), ArtifactDeleter; title.rs TitleCheck; collision.rs CaseCollisionRule); type_move/ (MovePlan, TypeMoveCommand); prefill.rs (W9: PrefillInput per source), tree.rs (TreeLister, TreeEntrySummarizer), variables.rs (VariablesEditor Facade); delivery.rs (W10: DeliveryService Facade) ; leetcode/ (W11: LeetCodeService Facade, write.rs: create-or-replace, record_outcome); artifact/policy.rs (W11: RewritePolicy per kind, GENERIC_REWRITE / LEETCODE_REWRITE)
│   │       ├── events/        # DomainEvent, EventPublisher (`standard()`), EventSubscriber, EventOutcome; link_rewriter.rs (LinkRewriter); links/ (index-link scan and rewrite) (W8)
│   │       ├── steps.rs       # ReversibleStep, StepRunner (compensation; W8)
│   │       ├── ops_list.rs    # THE registration list: a `static FACTORY: CommandFactory`, one `entry::<XRequest>(summary)` per op (W2)
│   │       ├── command/       # OpMeta + OpRun → OpCommand, OpClass, ExecutionContext, `respond`; factory.rs (CommandFactory), catalog.rs (OpCatalog) (W1); planned.rs (PlannedCommand), batch.rs (BatchCommand) (W10); every request struct implements OpMeta + OpRun next to its op fn (W2); `factory()`
│   │       ├── executor/      # OpExecutor, Policy, Caller; direct.rs (CoreExecutor), guarded.rs (GuardedExecutor), policy.rs (AllowAll, AllOf, AnyOf) (W1)
│   │       ├── client/        # EngineClient port; logging.rs (LoggingClient decorator: the op log lines) (W1); in_process.rs (InProcessClient: factory + GuardedExecutor; W2)
│   │       ├── error.rs       # OpError { code, params } — the ONLY error shape clients see; error/translate.rs ErrorTranslator (W4a)
│   │       ├── artifact_write/  # create/update/patch/delete request shells over `cx.services.artifacts` (W8); repair.rs (artifact.repair_title), block.rs (artifact.block.add|delete, RenameStep / RewriteStep)
│   │       ├── artifact_rename.rs  # artifact.rename shell over ArtifactRenamer (links via the ArtifactRenamed event)
│   │       ├── naming.rs      # naming.check, naming.output
│   │       ├── render.rs · write_file.rs · prefill.rs  # artifact.render / write_file / prefill (W3)
│   │       ├── index.rs · index_create.rs  # index.plan / run / create (W3b); index/delivery.rs (IndexDelivery PlannedCommand, DeliverStep) (W10); index/heal.rs (index.heal, W10 format)
│   │       ├── vars.rs        # vars.file/meta/subset/var edits (W5); vars/{requests,list,scan}.rs (W5b: list, search, the walk collector)
│   │       ├── varsets.rs     # varsets.match / apply / save (W5b)
│   │       ├── scope.rs       # THE shared walk over every type dir (`scope`), `FileRef`, `MAX_APPLY_FILES` (W3a)
│   │       └── validate/      # vault.validate (W6; W12: mod.rs a shell over one RuleSet per call, rules.rs TitleRule, StemRule, LeetCodeRule)
│   ├── mda/                   # lib + bin: `mda`
│   │   └── src/
│   │       ├── main.rs        # 3 lines: `mda::cli::run()`
│   │       ├── lib.rs         # pub mod cli · serve · debug · engine
│   │       ├── engine.rs      # EngineBuilder → Engine: THE composition root (W4b)
│   │       ├── cli/           # clap derive, one enum per ops group (`artifact.rs`, `index.rs`, `vault.rs`, `vars.rs`, `varsets.rs`; English table `english.rs`), `mda call`; human printer + --json; exit codes; `CliAdapter` (argv → op + params → client stack → formatter; W2); output/ (OutputFormatter: HumanFormatter, JsonFormatter; W1)
│   │       ├── serve/         # NDJSON JSON-RPC server: `ServeAdapter` = codec.rs (FrameCodec) + session.rs (RpcSession: AwaitingInit, Ready) over the client stack (W2)
│   │       └── debug/         # the one logger (stderr or --log-file); sink.rs (LogSink port: StderrLogSink, FileLogSink; W1)
│   ├── mda-tui/               # RESERVED — created by the TUI plan. ratatui/crossterm live only here
│   └── mda-mcp/               # RESERVED — created by the MCP plan
├── spec/                      # ARTIFACT_FILE_FORMAT.md (on-disk format) · PROTOCOL.md (wire protocol 3.0) — orchestrator-owned
├── conformance/               # language-neutral parity fixtures (see below) — orchestrator-owned
├── scripts/vault_parity.py    # local-only RPC-vs-CLI client parity over a copy of a real vault (stdlib Python)
├── docs/                      # gitignored working area (plans, references) — never committed
├── AGENTS.md
└── CREATING_A_PLAN.md         # how plans are written here
```

**Dependency direction is one-way:** `mda-core` ← `mda-vault` ← `mda-ops` ← {`mda`, `mda-tui`,
`mda-mcp`}. `mda-core` depends on no workspace crate and performs no I/O. A front-end never
imports `mda-vault` or `mda-core` for behaviour, only for types re-exported through `mda-ops`, so
every client provably runs the same code path.

**Mapping from the extension** (for porting): `src/services/*` (the vscode-free ones) →
`mda-core`; their filesystem parts and `vault.service`, the writers and the scanners →
`mda-vault`; `src/commands/*` and the panels' message handlers → `mda-ops` operations; webviews,
panes, QuickPicks → the TUI (later). `src/types/constants.ts` → `kinds/` + `language.rs`.

---

## Architecture rules

### Ops are the API

- Each op is `fn(cx: &ExecutionContext, req: XRequest) -> Result<XResponse, OpError>` (`cx` carries the
  session and the injected services), registered once under a
  dotted name (`artifact.render`, `vars.var.add`). The request struct is the command: it implements
  `OpMeta` (`NAME`, `CLASS`: `read` / `vault_write` / `workspace_write` / `config`) and `OpRun`
  (`execute` = `respond(op_fn(cx, *self))`), and `ops_list.rs` registers it with
  `entry::<XRequest>(summary)`. Every front-end reaches it through one stack:
  `LoggingClient(InProcessClient)` → `CommandFactory::build` → `GuardedExecutor(Policy)` → `CoreExecutor`.
  A new op needs its `OpMeta + OpRun`, an `ops_list.rs` entry, a §7.1-style class row in
  `crates/mda/tests/op_classes.rs` and a `HumanFormatter` row, or the gate fails.
- Request types use `#[serde(deny_unknown_fields)]`. Responses are plain data, never preformatted
  text.
- **`serve` exposes the registry automatically**: a new op is reachable over JSON-RPC the moment
  it is registered. The CLI gets a subcommand per op (a `--json` flag prints the response
  verbatim, which is exactly what `serve` would return).

### Errors are codes

`OpError { code: &'static str, params: BTreeMap<String, String> }`, e.g.
`{ "code": "vault.not_obsidian", "params": { "path": "…" } }`. **No prose in errors**: clients
localise (the VS Code extension in `en`/`es`; the CLI prints an English rendering from one table
in `mda/src/cli/`). Every code is listed in `mda-ops/src/error.rs` and tested for its exact JSON
shape. Codes are part of the protocol; renaming one is a breaking change.

### The protocol (`serve`, later `mcp`)

- **stdout carries protocol lines only**: one JSON object per line, flushed after each. Logs go to
  stderr. The workspace lints deny `print_stdout` and `dbg_macro`; `serve` writes through one
  writer.
- **Authority: `spec/PROTOCOL.md`** (protocol `3.0`: `1.0` frozen in W7, `2.0` the first major W7e, `2.1`–`2.6` additive, `3.0` the refactoring-reformat major (W3: old format removed, no 2.x shim; later waves add to 3.0 until the W12 tag)). Its method, error-code and warning-code
  tables are guarded by `crates/mda/tests/protocol_doc.rs` (set-equal to `system.ops`, `ALL_CODES`,
  `RENDER_WARNING_CODES`): a new op or code needs a doc row or the gate fails.
- `initialize` first: the client sends its protocol version, the server answers with its own plus
  the type registry. A major mismatch is refused. **Within a major every change is additive** (no rename,
  removal or retype of a method, code, param key or response field). The engine sends **no server notifications** yet (W7b).
- Every write request carries the **content hash** the client last read; a mismatch returns
  `file.conflict` (optimistic concurrency), never an overwrite.

### Configuration *(E-8…E-10; W4, spec §12)*

Two engine-owned scopes, written only through ops: the **machine file** `<config dir>/config.toml`
(known vaults ≤ 64 and the default) and **`<vault>/.mda/config.toml`** (`[types.<Type>] enabled`;
travels with the vault). `<config dir>` = absolute `MDA_CONFIG_DIR`, else the OS dir (macOS
`~/Library/Application Support/mda`, Windows `%APPDATA%\mda`, else `$XDG_CONFIG_HOME/mda` or
`~/.config/mda`); a relative override never falls back. Clients pick folders (the engine has no GUI);
the engine validates (`VaultCheck::validate`: exists, a directory, `.obsidian/` a directory) and persists.

- **One resolver** (`mda_ops::session::resolver::VaultResolver`, run by `EngineBuilder::build` for the CLI and `serve`): `--vault` (one process,
  never persisted, fatal if invalid) > a valid stored default > none. A stale or corrupt default
  **never aborts startup**: vault-needing ops return `vault.unavailable` / `config.invalid`.
  `vault.select` / `vault.use` switch the session's vault (`Session::set`).
- **Directories are create-only** (`PathProvisioner::create_dir`, via `StoreFactory::provisioner`): enabling a type or selecting a vault creates
  missing type dirs; nothing ever deletes one (a deliberate deviation from the extension's toggle).
  Whether a type is enabled changes no op — it is client UI state.
- **Config files are untrusted:** 64 KiB cap before parsing, unknown keys preserved on write,
  corrupt files refused and never overwritten, writes hash-checked (`file.conflict` on a race).
  A machine `config.toml` symlinked out of its dir is refused (a symlinked dir is fine).
- **Tests never touch the real user config:** `common::bin()` sets an uncreated per-spawn
  `MDA_CONFIG_DIR`; in-process tests use `mda_ops::testing::Fixture::with_config_dir`; `std::env::set_var` is forbidden.

Artifact directory names are fixed (`Snippets/`, `Commands/`, `Templates/`, `AIAgentsInstructions/`,
`AIPrompts/`, `Variables/`, `LeetCode/` — exercises, own format `spec/LEETCODE_FILE_FORMAT.md`; generic content ops refuse it).

### Listing *(E-11)*

Only what today's features need: the per-type tree, the Variables files, var-set scoring and the
existing Variables search (titles, names, values, descriptions, tags). No general full-text search,
no persistent index. `// ponytail:` add caching only if a real vault proves slow.

---

## Single sources of truth *(W0 onward)*

Each fact lives in exactly one place. Re-implementing one is the regression this table prevents.

| Fact | Sole owner |
|---|---|
| Artifact types and their properties | `mda-core/src/kinds/` (`KindRegistry`; `registry.rs` the `ArtifactType` enum) |
| Language tables | `mda-core/src/language.rs` |
| `.md` parsing | `mda-core/src/document/parser/` (`DocumentParser`) + the kind's `PayloadReader` (`mda-core/src/payload/read/`) |
| Frontmatter keys: disk name, wire field, shape, order, binding | `mda-core/src/properties/` (`PropertySchema` per kind via `ArtifactKind::props()`) |
| `.md` emission, the single-line rule, payload layout (W7c) | `mda-core/src/document/writer.rs` (`DocumentWriter`; key order from `properties/`) + the kind's `PayloadWriter` (`payload/write.rs`) |
| The round-trip guard | `mda-core/src/document/guard.rs` (`RoundTripGuard`, inside `DocumentWriter::write`) |
| Wire ⟷ domain (`ParsedArtifact` / `ArtifactModel` ⟷ `Document`) | `mda-core/src/document/mapper.rs` (`DocumentMapper`) |
| Surgical in-place edits · their spans | `mda-core/src/document/patcher.rs` (`Patcher`) · the kind's `PayloadPatcher` (`payload/patch.rs`) |
| Which payload format a note uses | `ArtifactKind::payload(layout)` (`kinds/`, `payload::standard`) |
| Title / description in the body (H1, description stops) | `mda-core/src/document/head.rs` |
| Markdown payload = flags, anything else = a fence (D-118) | `mda-core/src/language.rs` (`is_markdown`) · `payload/write.rs` (`markdown_payload`, `lang_for`) · `document/parser/mod.rs` (`markdown_fence`, the read refusal's test) |
| The fence rule (open / close / writer length) | `mda-core/src/payload/read/fence.rs` |
| `<VK-…>` token grammar | `mda-core/src/parse/tokens.rs` (`TOKEN_PATTERN`) |
| The defaults fence info string (`yaml VKs`) | `mda-core/src/payload/mod.rs` (`DEFAULTS_INFO`) |
| The flag-region scanner | `mda-core/src/payload/read/flags.rs` (`scan_flags`) |
| Token substitution, directives, expansion limits | `mda-core/src/render/` (tokenizes only through `TOKEN_PATTERN`) |
| Joining a Command into one line (techniques, the refusal scanner) | `mda-core/src/render/join/` (`JoinStrategy` per technique, `JoinRefusalScanner`) |
| The terminal-control rule (`containsEscape`) | `mda-core/src/render/safety.rs` (`TerminalSafety`) |
| Which defaults fence binds to which block | `mda-core/src/payload/scope.rs` (`VarScope`: `FileScope`, `BlockScope`, via `ArtifactKind::var_scope`; `refusal`) |
| The load refusals (`no_payload` → `markdown_fence` → `defaults_unbound|duplicate`) | `mda-core/src/validate/refusal.rs` (`LoadRefusal`: `first` for the loaders via ops `artifact/load.rs` `refuse_no_payload`, `all` for validate) |
| `vault.validate`'s checks and their order | `mda-core/src/validate/` (`ValidationRule`s in a `RuleSet`; pure rules `rules/`) · ops `validate/rules.rs` (title, stem, LeetCode) · registration in ops `validate/mod.rs` |
| Architecture rules (`Pattern:` docs, dependency direction, no interior-mutable statics) | `crates/mda/tests/architecture.rs` over the shared scanner `crates/mda/tests/source_scan/` |
| An empty artifact model (prefill, new Variables file, index) | `mda-core/src/document/builder.rs` (`DocumentBuilder`) |
| The vks codec · walks over a value (emit, limits, search text) | `mda-core/src/vks/` · `vks/visit.rs` (`VarValueVisitor`) |
| `vks.*` codes | `mda-core/src/error.rs` (listed in `mda-ops` `ALL_CODES`) |
| JS trim / line split / decoding | `mda-core/src/parse/text.rs` |
| File names, the vault stem rule | `mda-core/src/naming/rules/` (`STEM_RULES`, `SEGMENT_RULES`, `OUTPUT_RULES`) · `naming/stem.rs` (`StemTitle`) (`from_typed`: typed title → stem; also `index.create`'s member names, W13, via `IndexBuilder::member_link`) |
| H1 = stem (`artifact.title_mismatch`: warn on read, refuse on write) | `mda-ops/src/services/artifact/title.rs` (`TitleCheck`) over `naming/stem.rs` (`StemTitle`) |
| Case collisions (NFC + lower-case fold) | `mda-ops/src/services/artifact/collision.rs` (`CaseCollisionRule`) |
| Output file names per kind | `mda-core/src/naming/policy.rs` (`OutputNamePolicy` via `ArtifactKind::output_name`) |
| Edits to a document (one per change) | `mda-core/src/edit/` (`DocumentEdit`) |
| read → hash → refuse → edit → serialize → guard → replace | `mda-ops/src/services/artifact/rewriter.rs` (`ArtifactRewriter`; per-kind pre-refusals and title check: `policy.rs` `RewritePolicy`) |
| LeetCode exercise read / emit / patch entry points · re-parse guards · skeleton · the four `leetcode.*` ops | `mda-core/src/payload/leetcode_sections.rs` (`LeetCodeSectionsPayload`) · `leetcode/guard/` (`LeetCodeRoundTripGuard`) · `leetcode/skeleton.rs` (`SkeletonBuilder`) · `mda-ops/src/services/leetcode/` (`LeetCodeService`) |
| Index-link updates on rename | `mda-ops/src/events/` (`LinkRewriter`, subscriber of `ArtifactRenamed`) |
| Compensation (undo in reverse) | `mda-ops/src/steps.rs` (`StepRunner`) |
| Vault-authored relative paths (index links, `paths:`) | `mda-core/src/index/link_resolver.rs` — `LinkResolver::safe_rel_path` |
| Wikilinks: scan, resolve, rewrite (index members and the rename rewrite) | `mda-core/src/index/` (`WikiLink`, `LinkResolver`) |
| Index members (the `> [!example] Index:` callout) · output conflicts · link healing | `LinkResolver::members` (header `names::INDEX_CALLOUT`) · `ArtifactIndex::conflicts` · `LinkHealer` + `edit/heal.rs` (`HealLinks`) |
| Which kind delivers how (file, text, none) · destinations · writing a delivered file | `mda-core/src/delivery/` (`Delivery` via `ArtifactKind::delivery`, `DestinationResolver`) · `mda-ops/src/services/delivery.rs` (`DeliveryService`) |
| Creating folders (vault, workspace) | `PathProvisioner` (`ensure_dirs`; Fs adapter `adapters/provisioner.rs`) |
| Plan then apply · running several commands after one policy check | `mda-ops/src/command/planned.rs` (`PlannedCommand`) · `command/batch.rs` (`BatchCommand`) |
| Variables-file addressing, names, model (`SubsetRef`, `is_var_name`, `model_of`) · the edits | `mda-core/src/variables.rs` · `mda-core/src/edit/vars.rs` |
| The bounded walk (symlink rule, starts) · its caps | `mda-vault/src/adapters/walk.rs` (`FsVaultWalk`) · `mda-core/src/ports/budget.rs` (`WalkBudget`) |
| The validate / type-move scope walk | `mda-ops/src/scope.rs` (`scope`) over `VaultWalk` |
| Var-set scoring, apply, search text | `mda-core/src/varset/` (`SetScorer`, `SetApplier`) |
| LeetCode layout blocks (raw ranges, field mapping) | `mda-core/src/leetcode/layout/` (types: `leetcode/model/layout.rs`) |
| LeetCode canonical emission, scalar quoting | `mda-core/src/leetcode/emit/` (`quote.rs` the only quoting) |
| The render variable rule | `mda-core/src/render/` (`variable_names`) |
| Path containment | `mda-vault/src/adapters/containment.rs` (`Containment`) |
| The path form that leaves the engine (no `\\?\`) | `mda-vault/src/adapters/containment.rs` (`Containment::plain`) |
| Atomic writes · the hash check · content hash | `mda-vault/src/adapters/writer.rs` (`FsFileWriter`) · `adapters/hash_guard.rs` (`HashGuard`) · `mda-core/src/hash.rs` (`ContentHash`) |
| The storage ports and their contract | `mda-core/src/ports/` (traits) · `ports/contract/` (suites) |
| `StoreError` → `OpError` | `mda-ops/src/error/translate.rs` (`ErrorTranslator`) |
| Configuration files | `mda-vault/src/config.rs` |
| Vault validation · type-dir creation | `mda-vault/src/adapters/vault_check.rs` (`VaultCheck`) · `adapters/provisioner.rs` (`FsPathProvisioner`) |
| Session vault resolution | `mda-ops/src/session/resolver.rs` (`VaultResolver`) |
| Wiring the engine (services, session, client stack) | `mda/src/engine.rs` (`EngineBuilder`, `Engine`) |
| Port factories per root / workspace | `mda-ops/src/services/` (`StoreFactory`, `FileSinkFactory`) |
| The operation list | `CommandFactory` (`mda-ops/src/ops_list.rs`); name + class from each request's `OpMeta` |
| Access to ops (policy before execution) | `GuardedExecutor` (`mda-ops/src/executor/guarded.rs`) |
| The op log lines | `LoggingClient` (`mda-ops/src/client/logging.rs`) |
| Error codes | `mda-ops/src/error.rs` |
| NDJSON framing | `mda/src/serve/` (shared with `mda-mcp` later) |
| The wire protocol (methods, codes, transport) | `spec/PROTOCOL.md` (guarded by `crates/mda/tests/protocol_doc.rs`) |

The on-disk format is specified by **`spec/ARTIFACT_FILE_FORMAT.md`** (ported from the extension;
§9–§10, the YAML variables and directives, were ruled at the engine-port W1 Role A pass 1). **If the spec and the
parser disagree, that is a bug to reconcile, never a judgement call.**

---

## Conformance — parity with the TypeScript extension

`conformance/` (tracked) holds language-neutral cases: `parse/` (input `.md` → expected JSON),
`serialize/` (model JSON → expected bytes; kind `idempotent`: a `.md` that must serialize back byte for byte) and `render/` (file + values → expected `{output, warnings, containsEscape}`), plus `leetcode/` and
`manifest.toml`. TS-derived cases are generated **once** by an exporter in the extension repo from
its current services, its goldens and the real vault. `tests/conformance.rs` walks the manifest.

- **Workers never edit `conformance/`.** The orchestrator adds or regenerates cases; the reviewer
  reads the diff as a finding surface.
- A disagreement is a **recorded decision**: fix Rust, or mark the case
  `deviates_from_ts = "<reason>"`.
- Features the extension never had (vks YAML, structured values, loops) get Rust-only cases.
- **No vault file is ever committed** (the repo is public). Parity on the real vault is a local-only,
  `#[ignore]`d test: `MDA_TEST_VAULT=<vault> cargo test -p mda --test vault_local -- --ignored`, against
  expectations in gitignored `docs/`, regenerated from the engine by `conformance-gen/gen-vault-rust.py`
  (YAML vks cannot come from TS) with a per-file TS comparison (`deviates_from_ts`). Resync it whenever
  the vault's test files change.
- **Client parity on a real vault** (local-only, not in the gate): `python3 -I scripts/vault_parity.py
  --vault <vault> [--scope test]` copies the vault twice and runs one create → match → apply → render /
  write-file → save flow through `mda serve` and through the CLI subcommands; every response and both
  file trees must be identical, renders of `create(read(S))` must equal renders of `S`, and the emitted
  form must be a fixed point. Canonical-form diffs and refused creates are notes (`<out>/notes.txt`).

---

## Testing commands and client requests — op cases *(W0)*

Every op is tested **once as data, three ways**. A case is a file,
`crates/mda/tests/op_cases/<op>/<case>.toml`: the request, the fixture vault, and either the expected
response JSON (`expect`) or the expected error code (`expect_error`, optionally with its exact params,
`expect_error_params`). One harness (`tests/op_cases.rs` + `tests/op_harness/`)
runs every case through an `Engine` client (in-process), through `mda call <op> '<json>' --json` (exit code included), and
through a `serve` NDJSON session (asserting every stdout line is JSON).

- **Coverage guard:** every registered op needs at least one `expect` case and one `expect_error`
  case, or the suite fails. A new op without cases cannot land.
- **Human CLI output** (the non-`--json` form) is asserted per command in `tests/cli_human*.rs` (split by group) and `tests/cli_<group>.rs`.
- **Fixture vault:** `crates/mda/tests/fixtures/vault/` (with `.obsidian/`), tracked, extended per wave;
  W4 adds `vault_bare/`, `vault_cfg/`, `vault_badcfg/`, `not_vault/`; W5b adds `vault_vars/`; W3 (refactoring) adds `vault_validate/` (new-format `vault.validate` cases) and `vault_nopayload/` (`artifact.no_payload`).
- **Machine config per leg:** every leg gets a fresh canonical config dir (`MDA_CONFIG_DIR`);
  `machine_config` seeds it, `expect_config_files` asserts it, `vault_flag = false` copies the fixture
  without passing `--vault`; `$VAULT` / `$CONFIG` / `$WORKSPACE` / `$MISSING` (an absolute path never created) are substituted; engine-echoed paths are compared with `\` → `/` on Windows only. `expect` is full-body equality.
- **Shared test helpers:** `crates/mda/tests/common/mod.rs` (spawn the binary, NDJSON session, the
  every-stdout-line-is-JSON check), orchestrator-owned; test files import it with `mod common;`.
- The case files double as the protocol's examples in `spec/PROTOCOL.md` (§3 links each op's folder; §9 the grammar).
- **Protocol tests:** `tests/serve.rs` + `tests/serve_ids.rs` (in-process framing, ids, 🔒 sinks), `tests/serve_e2e.rs` (real
  binary: long session under trace, pipelined backpressure, EOF, kill during write — a characterization pin; atomicity is
  `adapters/writer.rs` `with_temp`). `// ponytail:` a SIGKILL leaves a hidden `.<name≤64 bytes>.mda-tmp-*` temp (never listed); cleanup later.

## Debug mode *(W0)*

`--debug` (op names, durations, result codes, paths touched) or `--debug=trace` (also full requests and
responses, and protocol frames in `serve`) on every command, `serve` included; `MDA_LOG=debug|trace`
does the same; `--log-file <path>` writes there instead of stderr. **Never stdout.** The library crates
log through the `log` facade; `mda/src/debug/` is the one logger. 🔒 `debug` never logs variable
values or file contents (they can be secrets); `trace` does, and its first line says so. The VS Code
extension enables it with a setting and shows the engine's stderr in an Output channel.

## Security — the standing threat model

Untrusted: **vault file contents and names**, every request from any client (including AI agents
through MCP), CLI arguments, TUI text inputs. Held by construction, because clippy does no taint
analysis:

- **Reject, never sanitise.** Limits (file size, nesting depth, node counts, expansion size) are
  checked **before** the work they bound. Render bounds output bytes, iterations, steps (nodes
  visited) and loop nesting (spec §10), so empty loops and repeated `join` walks are bounded too.
- **One containment rule** (`adapters/containment.rs`, `Containment`): canonicalize (symlinks resolved) and compare path
  **components**. Checked immediately before the I/O it protects. Vault writes are contained to the
  vault root; workspace writes (whole-file artifacts, scaffolds) to an allowed root the client
  passes, never one derived from vault content, and through the **same** `FsFileWriter` as vault
  writes (atomic, UTF-8, no BOM). Every output-name input (typed name, `extension:`, `target:`, the
  title fallback) is a path-injection surface (`naming.rs`).
- **Atomic writes** only; a crash leaves the old file or the new one.
- **No panics on input:** `#![forbid(unsafe_code)]`; `unwrap`/`expect`/`panic!` denied outside tests.
- **stdout discipline** in `serve`/`mcp` (above): a stray byte breaks every client.
- **Terminal safety for rendered output:** clients that send rendered text to a terminal refuse
  content containing a terminal control (C0 except TAB/LF, a CR before LF exempt; DEL; C1 — `TerminalSafety::contains_control`);
  the engine reports it in the render response (`containsEscape`),
  so every client can apply the same rule. The CLI's human `render` refuses it
  (`render.contains_escape`); `--json` returns the response unchanged.
- **MCP write tools are off unless `--allow-write`** (when MCP exists): at least `artifact.create|update|patch|delete|rename|repair_title`, `artifact.block.add|delete`,
  `artifact.write_file`, `index.run|create|heal`, `vault.select|use`, `types.set_enabled|set_location`, `types.move.apply`, `vars.file.new`, `vars.meta.tags`,
  `vars.subset.*`, `vars.var.*`, `varsets.save`, `leetcode.record_outcome`, `leetcode.create`, `leetcode.write`.

A task touching any of these surfaces is marked 🔒 in its plan; its hostile-input test asserts the
**sink** (the file outside the vault is unchanged; stdout carried only protocol lines; nothing was
written), never only the checker's return value.

---

## Dependencies

The ladder: **std → an existing workspace crate → a crate already in `Cargo.lock` → a new crate**,
with the reason recorded in the plan that adds it. Every version is pinned in the root
`[workspace.dependencies]`.

Today's `Cargo.toml` lists `ratatui` and `crossterm` for the hello-world; **W0 removes them from the
binary**, and they return only inside `mda-tui`.

---

## Code style

- `.rs` file ≤ ~400 lines (plan a split at ~500, past 700 split before adding); function ≤ ~50 lines.
- Every public item has a `///` comment with a compiling `# Examples` block (doctests run in the gate).
- Comments explain **why**. Deliberate simplifications carry `// ponytail: <ceiling> — <upgrade path>`.
- Newtypes for validated values (`VaultRoot`, `RelPath`, `VarName`); enums over strings; `TryFrom` at
  the boundary. A value past the boundary is already valid.
- One `thiserror` enum per crate boundary; no `anyhow` (`main.rs` is three lines calling `mda::cli::run()`).
- Workspace lints (root `Cargo.toml`): `unsafe_code = "forbid"`; clippy `unwrap_used`, `expect_used`,
  `panic`, `print_stdout`, `dbg_macro` denied; `indexing_slicing`, `cognitive_complexity` warn (deny under
  the gate's `-D warnings`). Tests are exempted by `clippy.toml` (`allow-{unwrap,expect,panic,indexing-slicing}-in-tests`);
  a non-test helper under `tests/` opts out at file level with a reason.

---

## Writing and running plans

**Writing a plan → read `CREATING_A_PLAN.md` first.** Plans live in `docs/plans/<slug>/` (gitignored):
`plan.md`, `progress.md`, `jira-tickets.md` (Jira project `MAC`). Every plan is refined per wave by
two read-only Opus roles before dispatch; refinement and execution are human-triggered, never
chained.

**Running a plan → read the plan, and nothing else.** Every plan carries its own execution appendix.

**Sibling repos:** the VS Code extension
(`/Users/nick/D3v/Dexsys/Extensions_Plugins/MDArtifacts/md-artifacts-snippets_and_tools-vscode`)
plans its own cutover (`docs/plans/rust-engine-cutover/` there). The two repos meet at three
contracts: the format spec, `conformance/`, and the JSON-RPC protocol. Neither repo's plan edits
the other.
