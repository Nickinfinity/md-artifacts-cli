//! Builds the empty [`ArtifactModel`] a create or prefill starts from.

use crate::model::{ArtifactModel, ModelBlock};
use crate::registry::ArtifactType;

/// Assembles an [`ArtifactModel`] field by field. Pattern: Builder.
///
/// # Examples
///
/// ```
/// use mda_core::{document::DocumentBuilder, registry::ArtifactType};
/// let m = DocumentBuilder::new(ArtifactType::Snippet).build();
/// assert!(m.blocks.is_empty());
/// ```
#[derive(Debug, Clone)]
pub struct DocumentBuilder {
    model: ArtifactModel,
}

impl DocumentBuilder {
    /// An empty model of type `t`.
    pub fn new(t: ArtifactType) -> Self {
        Self {
            model: ArtifactModel {
                artifact_type: t,
                title: String::new(),
                description: String::new(),
                tags: vec![],
                extension: String::new(),
                output_file_name: String::new(),
                provider: String::new(),
                model: String::new(),
                version: String::new(),
                env: String::new(),
                target: String::new(),
                index: false,
                paths: vec![],
                sug_dir: vec![],
                blocks: vec![],
                layout: Default::default(),
            },
        }
    }

    /// Set the title.
    pub fn title(mut self, title: &str) -> Self {
        self.model.title = title.to_owned();
        self
    }

    /// Set the agent target.
    pub fn target(mut self, target: &str) -> Self {
        self.model.target = target.to_owned();
        self
    }

    /// Set the template extension.
    pub fn extension(mut self, extension: &str) -> Self {
        self.model.extension = extension.to_owned();
        self
    }

    /// Append a code block in `language`.
    pub fn block(mut self, language: &str, code: impl Into<String>) -> Self {
        self.model.blocks.push(ModelBlock {
            language: language.to_owned(),
            code: code.into(),
            ..ModelBlock::default()
        });
        self
    }

    /// The finished model.
    pub fn build(self) -> ArtifactModel {
        self.model
    }
}
