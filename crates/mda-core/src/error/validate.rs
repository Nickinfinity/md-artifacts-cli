//! The codes `vault.validate`'s rules and the load refusals report (W12, D-167): moved from
//! `mda-ops/src/error.rs`, which re-exports them and lists them in `ALL_CODES`.

/// An index note holds a second `> [!example] Index:` callout (validate warning; only the first
/// counts). Params `path`.
pub const INDEX_SECOND_CALLOUT: &str = "index.second_callout";
/// Validate warning: a Variables fence sits before the first `## ` section (spec §13.1). No params.
pub const VARS_MIXED_FILE: &str = "vars.mixed_file";
/// A non-index, non-Variables note with neither a code fence nor `%%` flags: it has no payload and every
/// op that loads it refuses it (spec §7, D-12, D-22). Param `path`.
pub const ARTIFACT_NO_PAYLOAD: &str = "artifact.no_payload";
/// `artifact.markdown_fence{path}`: D-118, the payload is a fence whose info string is Markdown
/// (`markdown`, `md`); a Markdown payload is `%%MD:` flags, so the note is refused, never read.
pub const ARTIFACT_MARKDOWN_FENCE: &str = "artifact.markdown_fence";
/// `artifact.defaults_unbound{path}`: W9 (D-122, D-130), a `yaml VKs` fence that binds to no block of a
/// Fragment note (before the first `##` or region, before a code fence, or a block with no code of its own).
pub const ARTIFACT_DEFAULTS_UNBOUND: &str = "artifact.defaults_unbound";
/// `artifact.defaults_duplicate{path}`: W9 (D-122, D-130), a second `yaml VKs` fence where one is allowed (one
/// block's gap in a Fragment, anywhere in a WholeFile or index note).
pub const ARTIFACT_DEFAULTS_DUPLICATE: &str = "artifact.defaults_duplicate";
/// A Template's `Template_Extension` names a different extension than its fence language does, both
/// normalised (W10 F10.5; a `vault.validate` warning, the extension wins). Params `extension`,
/// `language`.
pub const TEMPLATE_EXTENSION_MISMATCH: &str = "template.extension_mismatch";
/// A note's `MDArtifact_SugDir` repeats an entry, compared after normalisation (W10 F10.2; a
/// `vault.validate` warning). Param `entry`, the repeat as written.
pub const SUGDIR_DUPLICATE: &str = "sugdir.duplicate";
/// Validate warning: the payload is in a form the writer would emit differently (W12, D-181). Params
/// `path`, `expected` (`bash` | `one_block` | `yaml_vks`).
pub const ARTIFACT_PAYLOAD_SHAPE: &str = "artifact.payload_shape";
/// Validate warning: the note's `MDArtifact_Type` differs from the type of its folder (W12). Params
/// `path`, `type` (the parsed one), `dir` (the first path segment as written).
pub const ARTIFACT_TYPE_MISMATCH: &str = "artifact.type_mismatch";
/// Validate warning: `MDArtifact_Type` names no known type (W12). Params `path`, `found`.
pub const ARTIFACT_UNKNOWN_TYPE: &str = "artifact.unknown_type";
