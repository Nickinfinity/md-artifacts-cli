//! The block edits (F8.7, D-92): add and delete a block of a multi-block note.

use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};
use crate::document::DocumentMapper;
use crate::model::{ArtifactModel, ModelBlock};
use crate::naming::stem::StemTitle;
use crate::registry::ArtifactType;

/// Whether the block ops apply to `t`: a kind that holds several blocks (Variables has its
/// sub-set ops instead). The one predicate of the edits and of the ops that refuse before any I/O.
///
/// # Examples
///
/// ```
/// use mda_core::{edit::holds_blocks, registry::ArtifactType};
/// assert!(holds_blocks(ArtifactType::Snippet));
/// assert!(!holds_blocks(ArtifactType::Variables) && !holds_blocks(ArtifactType::Template));
/// ```
pub fn holds_blocks(t: ArtifactType) -> bool {
    t != ArtifactType::Variables && t.info().multi_block
}

/// The note's model when its kind holds several blocks.
fn multi_model(cx: &EditContext<'_>) -> Result<ArtifactModel, EditError> {
    let t = cx.parsed.frontmatter.artifact_type;
    if !holds_blocks(t) {
        return Err(EditError::NotMultiBlock(t));
    }
    Ok(DocumentMapper.model_of(cx.parsed))
}

/// Add a block to a multi-block kind (`artifact.block.add`). A single-block note becomes multi:
/// its block gets `## <title>` and a copy of the note's description. Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::AddBlock) {}
/// ```
#[derive(Debug, Clone)]
pub struct AddBlock {
    /// The block heading.
    pub heading: String,
    /// The block code.
    pub code: String,
    /// The fence language (empty: the note's first block's).
    pub language: String,
}

impl DocumentEdit for AddBlock {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        let mut m = multi_model(cx)?;
        let heading = self.heading.trim();
        if heading.is_empty() {
            return Err(EditError::EmptyHeading);
        }
        if m.blocks.len() <= 1 {
            // Single -> multi: the existing block is named after the note and keeps its description.
            if m.title.is_empty() {
                return Err(EditError::EmptyHeading);
            }
            let first = m.blocks.first_mut();
            if let Some(b) = first.filter(|b| b.heading.is_empty()) {
                b.heading.clone_from(&m.title);
                b.description.clone_from(&m.description);
            } else if m.blocks.is_empty() {
                m.blocks.push(ModelBlock {
                    heading: m.title.clone(),
                    description: m.description.clone(),
                    ..ModelBlock::default()
                });
            }
        }
        if m.blocks.iter().any(|b| b.heading.trim() == heading) {
            return Err(EditError::SubsetExists(heading.to_owned()));
        }
        let language = match self.language.as_str() {
            "" => m
                .blocks
                .first()
                .map(|b| b.language.clone())
                .unwrap_or_default(),
            l => l.to_owned(),
        };
        m.blocks.push(ModelBlock {
            heading: heading.to_owned(),
            language,
            code: self.code.clone(),
            ..ModelBlock::default()
        });
        Ok(Edited::Model(m))
    }
}

/// Delete a block (`artifact.block.delete`). When one block is left it is promoted: its heading
/// becomes the note's title, its description the note's (the caller renames the note first, D-92).
/// Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::DeleteBlock) {}
/// ```
#[derive(Debug, Clone)]
pub struct DeleteBlock {
    /// The block index.
    pub index: usize,
}

impl DocumentEdit for DeleteBlock {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        let mut m = multi_model(cx)?;
        if self.index >= m.blocks.len() {
            return Err(EditError::BadBlock("block_index"));
        }
        if m.blocks.len() == 1 {
            return Err(EditError::BadBlock("last_block"));
        }
        m.blocks.remove(self.index);
        if let [b] = m.blocks.as_mut_slice() {
            m.title = StemTitle::from_typed(&b.heading).as_str().to_owned();
            m.description = std::mem::take(&mut b.description);
            b.heading.clear();
        }
        Ok(Edited::Model(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{DocumentParser, DocumentWriter};

    const ONE: &str = "---\nMDArtifact_Type: Snippet\n---\n# s\nDesc\n\n```sh\nls\n```\n";
    const TWO: &str = "---\nMDArtifact_Type: Snippet\n---\n# s\n\n## A\nda\n\n```sh\na\n```\n\n## B\n\n```sh\nb\n```\n";

    fn run(e: &dyn DocumentEdit, src: &str) -> Result<String, EditError> {
        let parsed = DocumentParser::new().parse(src, "Snippets/s.md");
        let cx = EditContext {
            parsed: &parsed,
            content: src,
            path: "Snippets/s.md",
            max: 1 << 20,
        };
        e.apply(&cx).map(|r| match r {
            Edited::Model(m) => DocumentWriter::new().write(&m, 1 << 20).unwrap(),
            Edited::Bytes(b) => b,
            Edited::Unchanged => unreachable!(),
        })
    }

    fn add(h: &str, code: &str) -> AddBlock {
        AddBlock {
            heading: h.into(),
            code: code.into(),
            language: String::new(),
        }
    }

    #[test]
    fn single_becomes_multi_with_title_and_description_copied() {
        assert_eq!(
            run(&add("Extra", "pwd"), ONE).unwrap(),
            "---\nMDArtifact_Type: Snippet\n---\n# s\nDesc\n\n## s\nDesc\n\n```sh\nls\n```\n\n## Extra\n\n```sh\npwd\n```\n"
        );
    }

    #[test]
    fn add_refuses_a_duplicate_heading_an_empty_one_and_a_single_block_kind() {
        assert!(matches!(run(&add("A", "x"), TWO), Err(EditError::SubsetExists(h)) if h == "A"));
        assert_eq!(run(&add("  ", "x"), TWO), Err(EditError::EmptyHeading));
        let tpl = "---\nMDArtifact_Type: Template\n---\n# t\n\n```sh\nls\n```\n";
        assert!(matches!(
            run(&add("A", "x"), tpl),
            Err(EditError::NotMultiBlock(_))
        ));
    }

    #[test]
    fn delete_one_of_three_keeps_the_rest_and_the_last_two_promote() {
        let three = run(&add("C", "c"), TWO).unwrap();
        let two = run(&DeleteBlock { index: 1 }, &three).unwrap();
        assert!(two.contains("## A") && two.contains("## C") && !two.contains("## B"));
        // one left: its heading is the title, its description the note's, no block title
        assert_eq!(
            run(&DeleteBlock { index: 1 }, TWO).unwrap(),
            "---\nMDArtifact_Type: Snippet\n---\n# A\nda\n\n```sh\na\n```\n"
        );
    }

    #[test]
    fn delete_refuses_a_bad_index_and_the_last_block() {
        assert_eq!(
            run(&DeleteBlock { index: 2 }, TWO),
            Err(EditError::BadBlock("block_index"))
        );
        assert_eq!(
            run(&DeleteBlock { index: 0 }, ONE),
            Err(EditError::BadBlock("last_block"))
        );
    }
}
