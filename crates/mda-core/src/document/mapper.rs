//! Wire ⟷ domain: [`DocumentMapper`] (W7, T7.1).

use super::Document;
use crate::model::{ArtifactModel, Frontmatter, ModelBlock, ParsedArtifact};
use crate::registry::ArtifactType;

/// Maps the wire models (`ParsedArtifact`, `ArtifactModel`) to and from [`Document`]: `""`, `false`
/// and `[]` on the wire are `None` in the domain, so `to_model ∘ from_model` is the identity.
/// Pattern: Adapter (wire ⟷ domain).
///
/// # Examples
///
/// ```
/// use mda_core::{document::DocumentMapper, model::ArtifactModel};
/// let m: ArtifactModel = serde_json::from_str(r#"{"artifactType":"Snippet"}"#).unwrap();
/// assert_eq!(DocumentMapper.to_model(&DocumentMapper.from_model(&m)), m);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct DocumentMapper;

impl DocumentMapper {
    /// The domain document of a parsed note.
    pub fn from_parsed(&self, p: &ParsedArtifact) -> Document {
        let fm = &p.frontmatter;
        let variables = fm.artifact_type == ArtifactType::Variables;
        let blocks = if !p.blocks.is_empty() {
            p.blocks
                .iter()
                .map(|b| ModelBlock {
                    heading: b.heading.clone(),
                    description: b.description.clone(),
                    // A Variables block's "code" is its vks body, which the vars already carry.
                    language: if variables {
                        String::new()
                    } else {
                        b.fence_lang.clone().unwrap_or_default()
                    },
                    code: if variables {
                        String::new()
                    } else {
                        b.code.clone()
                    },
                    vars: b.vars.clone(),
                })
                .collect()
        } else if variables {
            if p.vars.is_empty() {
                vec![]
            } else {
                vec![ModelBlock {
                    vars: p.vars.clone(),
                    ..ModelBlock::default()
                }]
            }
        } else {
            vec![ModelBlock {
                language: fm.language.clone().unwrap_or_default(),
                code: p.code.clone(),
                vars: p.vars.clone(),
                ..ModelBlock::default()
            }]
        };
        let mut props = fm.clone();
        (props.title, props.description, props.language) = (None, None, None);
        Document {
            artifact_type: fm.artifact_type,
            title: fm.title.clone(),
            description: fm.description.clone(),
            props,
            blocks,
            layout: p.layout.clone(),
        }
    }

    /// The domain document of a write model.
    pub fn from_model(&self, m: &ArtifactModel) -> Document {
        let opt = |s: &str| (!s.is_empty()).then(|| s.to_owned());
        let list = |v: &[String]| (!v.is_empty()).then(|| v.to_vec());
        let mut props = Frontmatter::new(m.artifact_type);
        props.tags = list(&m.tags);
        props.extension = opt(&m.extension);
        props.output_file_name = opt(&m.output_file_name);
        props.provider = opt(&m.provider);
        props.model = opt(&m.model);
        props.version = opt(&m.version);
        props.env = opt(&m.env);
        props.target = opt(&m.target);
        props.index = m.index.then_some(true);
        props.paths = list(&m.paths);
        props.sug_dir = list(&m.sug_dir);
        Document {
            artifact_type: m.artifact_type,
            title: opt(&m.title),
            description: opt(&m.description),
            props,
            blocks: m.blocks.clone(),
            layout: m.layout.clone(),
        }
    }

    /// The write model of a document.
    pub fn to_model(&self, d: &Document) -> ArtifactModel {
        let p = &d.props;
        let s = |o: &Option<String>| o.clone().unwrap_or_default();
        ArtifactModel {
            artifact_type: d.artifact_type,
            title: s(&d.title),
            description: s(&d.description),
            tags: p.tags.clone().unwrap_or_default(),
            extension: s(&p.extension),
            output_file_name: s(&p.output_file_name),
            provider: s(&p.provider),
            model: s(&p.model),
            version: s(&p.version),
            env: s(&p.env),
            target: s(&p.target),
            index: p.index == Some(true),
            paths: p.paths.clone().unwrap_or_default(),
            sug_dir: p.sug_dir.clone().unwrap_or_default(),
            blocks: d.blocks.clone(),
            layout: d.layout.clone(),
        }
    }

    /// The write model of a parsed note (`to_model ∘ from_parsed`; today's `from_parsed`).
    pub fn model_of(&self, p: &ParsedArtifact) -> ArtifactModel {
        self.to_model(&self.from_parsed(p))
    }
}
