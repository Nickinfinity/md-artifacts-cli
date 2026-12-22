//! The one English error table (split from `print.rs`; reached as `mda::cli::print::english`).

/// English text for an error code; `None` for a code this table does not know.
///
/// # Examples
///
/// ```
/// assert!(mda::cli::print::english("op.unknown").is_some());
/// assert!(mda::cli::print::english("no.such").is_none());
/// ```
pub fn english(code: &str) -> Option<&'static str> {
    use mda_ops::error::*;
    Some(match code {
        OP_UNKNOWN => "no such operation",
        OP_BAD_REQUEST => "the request parameters are invalid",
        PROTOCOL_VERSION_MISMATCH => "client and engine protocol versions are incompatible",
        PROTOCOL_PARSE_ERROR => "a protocol line is not valid JSON",
        PROTOCOL_LINE_TOO_LONG => "a protocol line exceeds 16 MiB",
        PROTOCOL_ALREADY_INITIALIZED => "initialize was already sent",
        PROTOCOL_NOT_INITIALIZED => "send initialize first",
        PROTOCOL_INVALID_REQUEST => "not a valid JSON-RPC request",
        PATH_OUTSIDE_ROOT => "path is outside the allowed root",
        PATH_NOT_FOUND => "path does not exist",
        FILE_TOO_LARGE => "file exceeds the size limit",
        FILE_NOT_REGULAR => "not a regular file",
        IO_FAILED => "I/O failure",
        OP_INTERNAL => "internal engine error",
        VAULT_NOT_SELECTED => "no vault selected (run \"mda vault select <path>\" or pass --vault)",
        VAULT_NOT_OBSIDIAN => "not an Obsidian vault (no .obsidian folder)",
        PATH_NOT_DIR => "path is not a directory",
        VAULT_UNKNOWN => "not a known vault (add it with \"mda vault select\")",
        VAULT_UNAVAILABLE => "the default vault is no longer available",
        CONFIG_INVALID => "the configuration file is invalid; fix or remove it",
        CONFIG_LOCATION_CONFLICT => "two artifact types are configured for the same location",
        CONFIG_LOCATION_INVALID => "an artifact type's location in the configuration is invalid",
        VARS_BAD_NAME => "variable names are VK- then a letter, then letters, digits or _",
        VARS_VAR_EXISTS => "a variable with that name already exists in this sub-set",
        VARS_VAR_NOT_FOUND => "no variable with that name in this sub-set",
        VARS_SUBSET_EXISTS => "a sub-set with that heading already exists",
        VARS_BAD_HEADING => "the sub-set heading is invalid",
        VARS_UNTITLED_DESCRIPTION => {
            "the untitled block has no heading to keep a description under; add a sub-set first"
        }
        VARS_BAD_TITLE => "the title is empty",
        WALK_LIMIT => "a folder walk exceeds a limit (depth, entries or bytes)",
        RENAME_INDEX_LINK => "an index links the old name",
        RENAME_LINKS_UNCHECKED => "index links not checked",
        RENAME_LINK_UPDATE_FAILED => "an index link could not be updated",
        MOVE_TARGET_EXISTS => "a file already exists at the move target; nothing was moved",
        MOVE_PLAN_STALE => "the files changed since the move was planned; plan again",
        MOVE_BAD_PATH => "a file cannot be moved to a dot path at a root location",
        MOVE_OVERLAP => "the move target lies inside the type's current root location",
        MOVE_LEFT_BEHIND => "entries that are not .md files (or are symlinks) stay where they are",
        LEETCODE_TYPE_UNKNOWN => "unknown leetcodeType; derived from test.type instead",
        LEETCODE_CONFIG_INDENTED => "config fence line not at column 0 (kept verbatim)",
        LEETCODE_CONFIG_KEY_IN_FRONTMATTER => {
            "a frontmatter key is set in a config fence; the fence wins, but the picker reads frontmatter"
        }
        LEETCODE_CONFIG_DUPLICATE_KEY => {
            "a config key is declared in several fences; one occurrence wins"
        }
        LEETCODE_CONFIG_UNTERMINATED_FENCE => {
            "unterminated yaml leetcode fence; no config read from it"
        }
        LEETCODE_CONFIG_HIDDEN_BY_OPEN_FENCE => {
            "an unterminated fence may hide the config fences after it"
        }
        LEETCODE_PROGRAM_NO_CHANNEL => "program: no channel declared; defaulted to argv",
        LEETCODE_PROGRAM_UNKNOWN_CHANNEL => "program: unknown channel; defaulted to argv",
        LEETCODE_PROGRAM_ENTRY_REJECTED => "program: entry path rejected",
        LEETCODE_FILES_UNKNOWN_ROLE => "## Files: unknown role; treated as editable",
        LEETCODE_LIBS_NO_REGISTRY => "libs: this language has no package registry; skipped",
        LEETCODE_LIBS_REJECTED => "libs: some specs are not installable for this ecosystem",
        LEETCODE_CHECKS_NOT_A_LIST => "checks: expected a list; no checks parsed",
        LEETCODE_CHECKS_RESERVED_KIND => {
            "checks: a check kind no environment implements yet; dropped"
        }
        LEETCODE_CHECKS_UNKNOWN_KIND => "checks: unknown check kind; dropped",
        LEETCODE_CHECKS_HTTP_NEEDS_PACKAGE => "checks: an http check needs a package; dropped",
        LEETCODE_CHECKS_BUILD_NEEDS_ARGV => {
            "checks: a build check needs argv as a JSON array of strings; dropped"
        }
        LEETCODE_CHECKS_NEEDS_FILE => "checks: this check needs a file; dropped",
        LEETCODE_CHECKS_CALL_NEEDS_FUNCTION => "checks: a call check needs a function; dropped",
        LEETCODE_CHECKS_FENCE_UNBOUND => {
            "## Tests: a fence names no check and the project has several; cases ignored"
        }
        LEETCODE_CHECKS_FENCE_UNKNOWN_CHECK => {
            "## Tests: a fence binds to an unknown check; cases ignored"
        }
        LEETCODE_CONFIG_UNKNOWN_KEY => "unknown config key (a near-miss of a known one)",
        LEETCODE_PACKAGES_NOT_A_LIST => "packages: expected a list; no packages parsed",
        LEETCODE_PACKAGES_MISSING_NAME => "packages: an entry has no name; dropped",
        LEETCODE_PACKAGES_DIR_REJECTED => "packages: a package dir is rejected",
        LEETCODE_PACKAGES_MISSING_FIELD => "packages: a package needs install and start; dropped",
        LEETCODE_PACKAGES_ARGV_NOT_ARRAY => {
            "packages: a command must be a JSON array of strings; dropped"
        }
        LEETCODE_PACKAGES_ARGV_EMPTY => "packages: a command must not be empty; dropped",
        LEETCODE_PACKAGES_ARGV_SUBSTITUTION => {
            "packages: a command uses a substitution other than ${PORT}; dropped"
        }
        LEETCODE_PACKAGES_EXPOSE_NAME_INVALID => {
            "packages: an exposeAs name must match ^[A-Z][A-Z0-9_]*$; dropped"
        }
        LEETCODE_PACKAGES_EXPOSE_NAME_RESERVED => {
            "packages: an exposeAs name is a reserved variable name; dropped"
        }
        LEETCODE_PACKAGES_EXPOSE_VALUE_NOT_LOOPBACK => {
            "packages: an exposeAs value must be a loopback URL template; dropped"
        }
        LEETCODE_PACKAGES_TOO_MANY => {
            "packages: more entries than the cap; the whole block is refused"
        }
        LEETCODE_PACKAGES_DUPLICATE_NAME => {
            "packages: duplicate package name; the whole block is refused"
        }
        LEETCODE_PACKAGES_CYCLE => "packages: dependsOn cycle; the whole block is refused",
        ARTIFACT_UNSUPPORTED_TYPE => {
            "this artifact type has its own format; this operation does not handle it"
        }
        TEMPLATE_EXTENSION_MISMATCH => {
            "extension mismatch: Template_Extension differs from the fence language"
        }
        SUGDIR_DUPLICATE => "duplicate SugDir entry: the same folder is listed twice",
        ARTIFACT_TITLE_MISMATCH => "title mismatch: the H1 is not the file name",
        ARTIFACT_MARKDOWN_FENCE => {
            "markdown fence: a Markdown payload is %% flags, never a code fence"
        }
        ARTIFACT_DEFAULTS_UNBOUND => {
            "defaults fence binds to no block: put it after the block's code fence"
        }
        ARTIFACT_DEFAULTS_DUPLICATE => "a second defaults fence where one is allowed",
        ARTIFACT_PAYLOAD_SHAPE => {
            "payload shape: the writer would emit this payload in another form"
        }
        ARTIFACT_TYPE_MISMATCH => "type mismatch: MDArtifact_Type differs from the folder's type",
        ARTIFACT_UNKNOWN_TYPE => "unknown type: MDArtifact_Type names no known artifact type",
        ARTIFACT_NO_PAYLOAD => "no payload: the note has neither a code fence nor %% flags",
        LEETCODE_NOT_EXERCISE => "not a LeetCode exercise (no MDArtifact_Type: LeetCode)",
        LEETCODE_RULE_KEY_ORDER => "frontmatter key out of canonical order",
        LEETCODE_RULE_DISCRIMINATOR => "MDArtifact_Type is not exactly LeetCode",
        LEETCODE_NOT_SERIALIZABLE => {
            "the LeetCode write would not re-parse as asked; nothing was written"
        }
        MOVE_SOURCE_KEPT => "a moved file's original could not be deleted; delete it by hand",
        VARS_MIXED_FILE => {
            "a variables fence sits before the first ## section; edits refuse this file"
        }
        ARTIFACT_BAD_PATH => "not an artifact path (expected <TypeDir>/….md)",
        VKS_SYNTAX => "variables block: syntax error",
        VKS_INDENT => "variables block: bad indentation",
        VKS_BAD_KEY => "variables block: invalid key",
        VKS_DUPLICATE_KEY => "variables block: duplicate key",
        VKS_UNSUPPORTED => "variables block: unsupported YAML construct",
        VKS_MIXED_LIST => "variables block: list mixes strings and records",
        VKS_INLINE_COMMENT => "variables block: comment after a value",
        VKS_CONTROL_CHAR => "variables block: control character",
        VKS_LIMIT => "variables block: size limit exceeded",
        VKS_UNREPRESENTABLE => "variables block: value cannot be written",
        FILE_CONFLICT => "the file changed since it was read (hash mismatch)",
        FILE_EXISTS => "a file already exists at that path",
        ARTIFACT_VARS_INVALID => "the file's variables block is invalid; fix it before saving",
        ARTIFACT_UNREPRESENTABLE => "the artifact cannot be written in the file format",
        ARTIFACT_BLOCK_NOT_FOUND => "no block with that index and heading",
        ARTIFACT_NOT_SERIALIZABLE => "this file cannot be rewritten by the engine",
        RENDER_LIMIT => "rendering exceeds a size limit",
        RENDER_CONTAINS_ESCAPE => {
            "rendered output contains terminal control characters; use --json to receive it"
        }
        RENDER_UNJOINABLE => "the command cannot be joined into one line safely",
        NAMING_PATH_INJECTION => "the file name contains a path separator, \"..\", or NUL",
        NAMING_EMPTY => "the file name is empty",
        NAMING_EDGE_SPACE => "the file name starts or ends with a space",
        NAMING_EDGE_DOT => "the file name starts or ends with a dot",
        NAMING_EDGE_UNDERSCORE => "the file name starts or ends with an underscore",
        NAMING_ILLEGAL_CHAR => "the file name contains an illegal character (\\ / : * ? \" < > |)",
        NAMING_CONTROL_CHAR => "the file name contains a control character",
        NAMING_RESERVED => "the file name is a reserved system name",
        NAMING_TOO_LONG => "the file name is longer than 255 bytes",
        NAMING_MD_EXTENSION => "the file name already ends in .md",
        NAMING_NOT_NFC => "the file name is not in Unicode NFC form (normalize it)",
        ARTIFACT_NOT_WHOLE_FILE => "this artifact type does not write a file",
        ARTIFACT_MULTI_BLOCK => "a whole-file artifact must have a single block",
        ARTIFACT_IS_INDEX => "a template index is run, not written",
        RENDER_UNKNOWN_VAR => "variable has no value; token left as written",
        RENDER_EACH_NOT_LIST => "each: the value is not a list",
        RENDER_UNTERMINATED => "each without a matching end",
        RENDER_UNMATCHED_END => "end without a matching each",
        RENDER_SELF_NESTED => "each over a list it is already inside",
        RENDER_NOT_SCALAR => "the token reaches a list or record outside a loop",
        RENDER_JOIN_RECORD => "join reaches a record",
        RENDER_JOIN_EMPTY => "join found no values",
        PATH_EMPTY => "the path is empty",
        PATH_CONTROL_CHAR => "the path contains a control character",
        PATH_DRIVE_OR_SCHEME => "the path contains a drive letter or URI scheme (\":\")",
        PATH_BACKSLASH => "the path contains a backslash",
        PATH_ABSOLUTE => "the path is absolute",
        PATH_PARENT_SEGMENT => "the path contains a \"..\" segment",
        INDEX_NOT_INDEX => {
            "not a template index (index: true on a Template or AIAgentsInstructions)"
        }
        INDEX_UNSLUGGABLE => "a path segment has no letters or digits to name a file",
        INDEX_LIMIT => "the index exceeds a size limit",
        INDEX_LINK_FORM => "only [[path]] and [[path|text]] links in the Index callout are members",
        INDEX_OUTPUT_CONFLICT => "two steps would write the same file",
        INDEX_SECOND_CALLOUT => "a second Index callout: only the first lists members",
        _ => return None,
    })
}
