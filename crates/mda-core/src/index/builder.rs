//! Building an index and its siblings.

use std::collections::HashSet;

use crate::document::DocumentBuilder;
use crate::model::{ArtifactModel, ModelBlock, PayloadKind};
use crate::naming::{node_ext, node_stem, slugify};
use crate::registry::{ArtifactType, OutputNameKey};

/// A slugged link for an input path. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let s = mda_core::index::SlugLink { link: "a".into(), slugs: vec!["a".into()] };
/// assert_eq!(s.slugs.len(), 1);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlugLink {
    /// The unique link (`a`, `a-2`).
    pub link: String,
    /// Its slugged segments (dirs, then the stem).
    pub slugs: Vec<String>,
}

/// A path segment that slugs to nothing. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let e = mda_core::index::Unsluggable { segment: "!!".into() };
/// assert_eq!(e.segment, "!!");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsluggable {
    pub segment: String,
}

/// Builds an index note and its sibling notes. Pattern: Builder (over `DocumentBuilder`).
///
/// # Examples
///
/// ```
/// use mda_core::{index::IndexBuilder, registry::ArtifactType};
/// let _ = IndexBuilder::new(ArtifactType::Template);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct IndexBuilder {
    /// The type of the notes built.
    pub t: ArtifactType,
}

impl IndexBuilder {
    /// A builder for type `t`.
    pub const fn new(t: ArtifactType) -> Self {
        Self { t }
    }

    /// An empty whole-file sibling for `norm`, titled by `link`'s last segment; the output name is
    /// carried by the type's own key (`extension` or `target`).
    pub fn sibling(&self, link: &str, norm: &str) -> ArtifactModel {
        let base = norm.rsplit('/').next().unwrap_or(norm);
        let mut m = DocumentBuilder::new(self.t)
            .title(link.rsplit('/').next().unwrap_or(link))
            .build();
        match self.t.info().output_name_key {
            Some(OutputNameKey::Extension) => m.extension = node_ext(base).to_owned(),
            Some(OutputNameKey::Target) => m.target = base.to_owned(),
            None => {}
        }
        m.blocks = vec![ModelBlock::default()];
        m
    }

    /// The index note: `index: true`, one numbered `[[link]]` per sibling.
    pub fn index(&self, links: &[String], name: &str) -> ArtifactModel {
        let mut m = DocumentBuilder::new(self.t).title(name).build();
        m.index = true;
        let code = links
            .iter()
            .enumerate()
            .map(|(i, l)| format!("{}. [[{l}]]", i + 1))
            .collect::<Vec<_>>()
            .join("\n");
        if !links.is_empty() {
            m.layout.payload = PayloadKind::Index;
        }
        m.blocks = vec![ModelBlock {
            code,
            ..ModelBlock::default()
        }];
        m
    }

    /// `index`, else `index-2`, `index-3`... while a link has exactly that name.
    pub fn name(&self, links: &[String]) -> String {
        let mut name = "index".to_owned();
        let mut n = 1;
        while links.contains(&name) {
            n += 1;
            name = format!("index-{n}");
        }
        name
    }

    /// The slugged link for `norm`, unique within `used` (the emitted set, so `a.ts, a.md, a-2.ts`
    /// give `a, a-2, a-2-2`). Pure: `used` is not updated.
    pub fn slug_link(&self, norm: &str, used: &HashSet<String>) -> Result<SlugLink, Unsluggable> {
        let mut raw: Vec<&str> = norm.split('/').collect();
        let base = raw.pop().unwrap_or_default();
        raw.push(node_stem(base));
        let mut slugs = Vec::with_capacity(raw.len());
        for seg in raw {
            let s = slugify(seg);
            if s.is_empty() {
                return Err(Unsluggable {
                    segment: seg.to_owned(),
                });
            }
            slugs.push(s);
        }
        let stem = slugs.join("/");
        let mut link = stem.clone();
        let mut n = 1;
        while used.contains(&link) {
            n += 1;
            link = format!("{stem}-{n}");
        }
        Ok(SlugLink { link, slugs })
    }
}
