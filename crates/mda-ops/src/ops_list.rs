//! THE registration list: one entry per op, sorted by name. Orchestrator-owned. Each entry reads
//! its name and class from the request type ([`OpMeta`](crate::command::OpMeta)): one source.

use crate::command::factory::{CommandFactory, entry};
use crate::{
    artifact, artifact_rename, artifact_write, index, index_create, leetcode, leetcode_create,
    leetcode_outcome, leetcode_put, naming, prefill, render, system, types, types_move, validate,
    vars, varsets, vault, write_file,
};

pub(crate) static FACTORY: CommandFactory = CommandFactory::new(&[
    entry::<artifact_write::BlockAddRequest>("Add a block to a multi-block artifact"),
    entry::<artifact_write::BlockDeleteRequest>(
        "Delete a block; the last one left gives its name to the note",
    ),
    entry::<artifact_write::CreateRequest>("Create an artifact file from a model"),
    entry::<artifact_write::DeleteRequest>("Delete an artifact file"),
    entry::<artifact_write::PatchRequest>("Edit a title, description or block code in place"),
    entry::<prefill::PrefillRequest>("Build an artifact model from editor, file or terminal text"),
    entry::<artifact::ReadRequest>("Parse one artifact file"),
    entry::<artifact_rename::RenameRequest>(
        "Move an artifact file to a new name in its type directory",
    ),
    entry::<render::RenderRequest>("Render a block with variable values"),
    entry::<artifact_write::RepairTitleRequest>(
        "Set the H1 to the file stem, keeping the description",
    ),
    entry::<artifact::TreeRequest>("List one level of a type directory"),
    entry::<artifact_write::UpdateRequest>("Rewrite an artifact file from a model"),
    entry::<write_file::WriteFileRequest>("Render a whole-file artifact into a workspace file"),
    entry::<vault::ConfigGetRequest>("The session vault, its source and the config dir"),
    entry::<index_create::CreateIndexRequest>(
        "Scaffold sibling artifacts and an index linking them",
    ),
    entry::<index::HealRequest>("Point broken index member links at where the files went"),
    entry::<index::PlanRequest>("Resolve a template index into steps"),
    entry::<index::RunRequest>("Write every step of a template index into a workspace"),
    entry::<leetcode_create::CreateRequest>(
        "Create a LeetCode exercise from the canonical skeleton",
    ),
    entry::<leetcode::ReadRequest>("Parse one LeetCode exercise"),
    entry::<leetcode_outcome::RecordOutcomeRequest>(
        "Record a run outcome: status, solved meta, attempt",
    ),
    entry::<leetcode_put::WriteRequest>(
        "Write a LeetCode exercise from the model, re-emitting unchanged layout blocks",
    ),
    entry::<naming::CheckRequest>("Check a vault file name, or derive the default one"),
    entry::<naming::OutputRequest>("The output file name a whole-file artifact would write"),
    entry::<render::TextRequest>("Fill tokens in text with values (no artifact)"),
    entry::<system::ListOpsRequest>("List every registered operation"),
    entry::<system::VersionRequest>("Engine and protocol versions"),
    entry::<types::ListTypesRequest>("Each artifact type: dir, enabled, dir exists, location"),
    entry::<types_move::ApplyRequest>("Move a type's files to a new location, then switch to it"),
    entry::<types_move::PlanRequest>("List the files a type move would copy and its conflicts"),
    entry::<types::SetEnabledRequest>("Enable or disable a type in the current vault"),
    entry::<types::SetLocationRequest>("Point a type at a location without moving files"),
    entry::<vars::NewFileRequest>("Create a blank Variables file"),
    entry::<vars::ListRequest>("List Variables files with their sub-sets and variables"),
    entry::<vars::TagsRequest>("Replace a Variables file's tags"),
    entry::<vars::SearchRequest>("Search Variables files, sub-sets and variables"),
    entry::<vars::SubsetAddRequest>("Add an empty sub-set"),
    entry::<vars::SubsetDeleteRequest>("Delete a sub-set"),
    entry::<vars::SubsetDescribeRequest>("Set a sub-set's description"),
    entry::<vars::SubsetRenameRequest>("Rename a sub-set"),
    entry::<vars::VarAddRequest>("Add a variable"),
    entry::<vars::VarDeleteRequest>("Delete a variable"),
    entry::<vars::VarRenameRequest>("Rename a variable"),
    entry::<vars::VarSetRequest>("Set a variable's value"),
    entry::<varsets::ApplyRequest>("Merge a sub-set's values over the client's"),
    entry::<varsets::MatchRequest>("Rank variable sub-sets against an artifact"),
    entry::<varsets::SaveRequest>("Save values as a new Variables file"),
    entry::<vault::InspectRequest>("Inspect a folder as a vault (reads only)"),
    entry::<vault::ListRequest>("Known vaults and the default"),
    entry::<vault::SelectRequest>("Validate, prepare, remember and use a vault"),
    entry::<vault::UseRequest>("Make a known vault the default and use it"),
    entry::<validate::ValidateRequest>(
        "Check every artifact file; report errors and pending migrations",
    ),
]);
