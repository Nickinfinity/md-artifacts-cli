//! `mda artifact …`: the subcommands and how each becomes an op request. Write inputs (model,
//! code, values) are read here, client side; the op does the vault I/O.

use std::path::PathBuf;

use mda_ops::OpError;
use serde_json::{Value, json};

use super::input::{self, WriteFileArgs, bad_request, patch_edit, read_input};

/// The `--model` long help: every `ArtifactModel` field, so a client can write one from the help alone.
const MODEL_HELP: &str = "The `ArtifactModel` JSON file, or `-` for stdin. Fields (camelCase; unknown fields are refused):
  `artifactType` (required); `title` (the H1, = the file stem); `description`; `tags` [..];
  `blocks` [{`heading`, `description`, `language`, `code`, `vars` [{`name`, `value`}]}]: one block = the body, else
  `##` sections (a Variables file: its sub-sets); a var's `value` is a string or structured JSON (lists, maps)
  (`artifact show --json` gives `defaultValue`, and `value` too when structured);
  `layout` {`payload`: fence | flags | index, `regions` [{`name`, `notes`, `rule`}], `notes`} (format spec §7.6);
  `index` (true on an index note); `sugDir` [..] (Template, AIAgentsInstructions);
  `extension`, `outputFileName` (Template); `provider`, `model`, `version`, `target` (AIAgentsInstructions);
  `env` (Command). `artifact prefill --json` builds a starting model from text.";

/// `mda artifact …`
#[derive(clap::Subcommand)]
pub enum ArtifactCmd {
    /// Parse one artifact file.
    #[command(name = "show", alias = "read")]
    Read {
        /// Vault-relative path, `<TypeDir>/<rel>.md`.
        path: String,
    },
    /// List one level of a type directory.
    #[command(name = "ls", alias = "tree")]
    Tree {
        /// The artifact type, exact spelling (`Snippet`, `AIPrompt`, …).
        #[arg(value_name = "TYPE")]
        artifact_type: String,
        /// A sub-directory of the type directory.
        dir: Option<String>,
    },
    /// Create an artifact file from a model (JSON file, `-` = stdin); never overwrites.
    #[command(name = "new", alias = "create")]
    Create {
        /// Vault-relative path, `<TypeDir>/<rel>.md`.
        path: String,
        /// The `ArtifactModel` JSON file, or `-` for stdin.
        #[arg(long, long_help = MODEL_HELP)]
        model: String,
    },
    /// Rewrite an artifact file from a model, when its hash is `--hash`.
    Update {
        /// Vault-relative path.
        path: String,
        /// The `ArtifactModel` JSON file, or `-` for stdin.
        #[arg(long, long_help = MODEL_HELP)]
        model: String,
        /// The content hash last read (`artifact show --json`).
        #[arg(long)]
        hash: String,
    },
    /// Edit a title, description or one block's code in place, when the hash is `--hash`.
    #[command(group(clap::ArgGroup::new("edit").required(true)))]
    Patch {
        /// Vault-relative path.
        path: String,
        /// The content hash last read.
        #[arg(long)]
        hash: String,
        /// New title (`""` removes it).
        #[arg(long, group = "edit")]
        title: Option<String>,
        /// New description (`""` removes it).
        #[arg(long, group = "edit")]
        description: Option<String>,
        /// Block index (as `artifact show` lists them); needs `--heading` and `--code-file`.
        #[arg(long, requires_all = ["heading", "code_file"])]
        block: Option<usize>,
        /// The heading of `--block`.
        #[arg(long, requires = "block")]
        heading: Option<String>,
        /// The new code (file, or `-` for stdin); without `--block`, the single body.
        #[arg(long = "code-file", group = "edit")]
        code_file: Option<String>,
    },
    /// Set the H1 to the file stem (the description is kept), when the hash is `--expected-hash`.
    #[command(name = "repair-title")]
    RepairTitle {
        /// Vault-relative path.
        path: String,
        /// The content hash last read.
        #[arg(long = "expected-hash", alias = "hash")]
        expected_hash: String,
    },
    /// Add or delete a block of a multi-block artifact.
    Block {
        #[command(subcommand)]
        cmd: BlockCmd,
    },
    /// Render an artifact (or one block) with variable values.
    Render {
        /// Vault-relative path.
        path: String,
        /// Block index (as `artifact show` lists them).
        #[arg(long)]
        block: Option<usize>,
        /// Unsaved code to render instead of the stored block (file, or `-` for stdin).
        #[arg(long = "code-file")]
        code_file: Option<String>,
        /// Values as a JSON object (file, or `-` for stdin).
        #[arg(long)]
        values: Option<String>,
        /// Join the lines into one command: and, seq, continuation, pwsh, cmd.
        #[arg(long)]
        join: Option<String>,
    },
    /// Render a whole-file artifact (Template, AIAgentsInstructions) into a workspace folder.
    #[command(name = "write-file")]
    WriteFile {
        /// Vault-relative path.
        path: String,
        /// The workspace root (made absolute); every write stays inside it.
        #[arg(long)]
        workspace: PathBuf,
        /// Destination folder, workspace-relative (default: the root).
        #[arg(long, default_value = "")]
        dest: String,
        /// The output file name (default: from the artifact).
        #[arg(long)]
        name: Option<String>,
        /// Block index.
        #[arg(long)]
        block: Option<usize>,
        /// Values as a JSON object (file, or `-` for stdin).
        #[arg(long)]
        values: Option<String>,
        /// Overwrite: the hash of the existing file (from `file.exists`).
        #[arg(long)]
        hash: Option<String>,
    },
    /// Build an artifact model from editor, file or terminal text.
    Prefill {
        /// `selection`, `file` or `terminal`.
        #[arg(long)]
        source: String,
        /// The artifact type, exact spelling.
        #[arg(long = "type")]
        artifact_type: String,
        /// The source text (file, or `-` for stdin).
        #[arg(long = "text-file")]
        text_file: String,
        /// The editor language id.
        #[arg(long = "language-id")]
        language_id: Option<String>,
        /// The source file name (required with `--source file`).
        #[arg(long = "file-name", required_if_eq("source", "file"))]
        file_name: Option<String>,
    },
    /// Move an artifact file to a new name in its type directory, when its hash is `--hash`; never
    /// overwrites. With `--model`, the moved file is rewritten from that model.
    Rename {
        /// Vault-relative path.
        path: String,
        /// The new vault-relative path, in the same type directory.
        new_path: String,
        /// The content hash last read.
        #[arg(long)]
        hash: String,
        /// An `ArtifactModel` JSON file (`-` = stdin) to write at the new path.
        #[arg(long, long_help = MODEL_HELP)]
        model: Option<String>,
        /// Also rewrite the links in the template indexes that point at the old path.
        #[arg(long)]
        update_links: bool,
    },
    /// Delete an artifact file, when its hash is `--hash`.
    #[command(name = "rm", alias = "delete")]
    Delete {
        /// Vault-relative path.
        path: String,
        /// The content hash last read.
        #[arg(long)]
        hash: String,
    },
}

/// `mda artifact block …`
#[derive(clap::Subcommand)]
pub enum BlockCmd {
    /// Append a block (a single-block note becomes multi-block), when the hash is `--hash`.
    Add {
        /// Vault-relative path.
        path: String,
        /// The content hash last read.
        #[arg(long)]
        hash: String,
        /// The new block's heading.
        #[arg(long)]
        heading: String,
        /// The new block's code (file, or `-` for stdin).
        #[arg(long = "code-file")]
        code_file: String,
        /// The fence language (default: the first block's).
        #[arg(long)]
        language: Option<String>,
    },
    /// Delete block `--index`, when the hash is `--hash`; one block left renames the note after it.
    Delete {
        /// Vault-relative path.
        path: String,
        /// The content hash last read.
        #[arg(long)]
        hash: String,
        /// Block index (as `artifact show` lists them).
        #[arg(long)]
        index: usize,
    },
}

/// `artifact.block.add|delete` params from `mda artifact block …`.
fn block_request(cmd: BlockCmd) -> (String, Result<Value, OpError>) {
    match cmd {
        BlockCmd::Add {
            path,
            hash,
            heading,
            code_file,
            language,
        } => (
            "artifact.block.add".to_owned(),
            read_input(&code_file).map(|code| {
                let mut p =
                    json!({ "path": path, "expectedHash": hash, "heading": heading, "code": code });
                if let (Some(l), Some(o)) = (language, p.as_object_mut()) {
                    o.insert("language".into(), json!(l));
                }
                p
            }),
        ),
        BlockCmd::Delete { path, hash, index } => (
            "artifact.block.delete".to_owned(),
            Ok(json!({ "path": path, "expectedHash": hash, "index": index })),
        ),
    }
}

/// `mda artifact …`: write inputs (model, code) are read here, client side; the op does the vault I/O.
pub(super) fn artifact_request(cmd: ArtifactCmd) -> (String, Result<Value, OpError>) {
    let model = |m: &str| {
        read_input(m).and_then(|t| {
            serde_json::from_str::<Value>(&t).map_err(|e| bad_request(&e.to_string()))
        })
    };
    match cmd {
        ArtifactCmd::Create { path, model: m } => (
            "artifact.create".to_owned(),
            model(&m).map(|m| json!({ "path": path, "model": m })),
        ),
        ArtifactCmd::Update {
            path,
            model: m,
            hash,
        } => (
            "artifact.update".to_owned(),
            model(&m).map(|m| json!({ "path": path, "expectedHash": hash, "model": m })),
        ),
        ArtifactCmd::Rename {
            path,
            new_path,
            hash,
            model: m,
            update_links,
        } => {
            let mut base = json!({ "path": path, "expectedHash": hash, "newPath": new_path });
            if update_links && let Some(o) = base.as_object_mut() {
                o.insert("updateLinks".into(), json!(true));
            }
            let p = match m {
                None => Ok(base),
                Some(m) => model(&m).map(|m| {
                    let mut p = base;
                    if let Some(o) = p.as_object_mut() {
                        o.insert("model".into(), m);
                    }
                    p
                }),
            };
            ("artifact.rename".to_owned(), p)
        }
        ArtifactCmd::Delete { path, hash } => (
            "artifact.delete".to_owned(),
            Ok(json!({ "path": path, "expectedHash": hash })),
        ),
        ArtifactCmd::Patch {
            path,
            hash,
            title,
            description,
            block,
            heading,
            code_file,
        } => {
            let edit = patch_edit(title, description, block, heading, code_file);
            let p = edit.map(|e| json!({ "path": path, "expectedHash": hash, "edit": e }));
            ("artifact.patch".to_owned(), p)
        }
        ArtifactCmd::RepairTitle {
            path,
            expected_hash,
        } => (
            "artifact.repair_title".to_owned(),
            Ok(json!({ "path": path, "expectedHash": expected_hash })),
        ),
        ArtifactCmd::Block { cmd } => block_request(cmd),
        ArtifactCmd::Read { path } => ("artifact.read".to_owned(), Ok(json!({ "path": path }))),
        ArtifactCmd::Tree { artifact_type, dir } => (
            "artifact.tree".to_owned(),
            Ok(json!({ "type": artifact_type, "dir": dir })),
        ),
        cmd => w3_request(cmd),
    }
}

/// The W3 subcommands (render, write-file, prefill); kept apart so `artifact_request` stays short.
fn w3_request(cmd: ArtifactCmd) -> (String, Result<Value, OpError>) {
    match cmd {
        ArtifactCmd::Render {
            path,
            block,
            code_file,
            values,
            join,
        } => (
            "artifact.render".to_owned(),
            input::render_params(path, block, code_file, values, join),
        ),
        ArtifactCmd::WriteFile {
            path,
            workspace,
            dest,
            name,
            block,
            values,
            hash,
        } => {
            let args = WriteFileArgs {
                path,
                workspace,
                dest,
                name,
                block,
                values,
                hash,
            };
            (
                "artifact.write_file".to_owned(),
                input::write_file_params(args),
            )
        }
        ArtifactCmd::Prefill {
            source,
            artifact_type,
            text_file,
            language_id,
            file_name,
        } => (
            "artifact.prefill".to_owned(),
            input::prefill_params(source, artifact_type, &text_file, language_id, file_name),
        ),
        // Every other subcommand is handled by `artifact_request` before reaching here.
        _ => (
            "artifact.read".to_owned(),
            Err(bad_request("unreachable subcommand")),
        ),
    }
}
