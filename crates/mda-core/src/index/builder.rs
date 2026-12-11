//! Building an index and its siblings.

use std::collections::HashSet;

use crate::document::DocumentBuilder;
use crate::model::{ArtifactModel, ModelBlock, PayloadKind};
use crate::names::INDEX_CALLOUT;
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
    /// carried by the type's own key (`extension` or `target`), and its one `MDArtifact_SugDir` entry
    /// is `norm`'s folder (`.` at the top: `src/Button.tsx` → `src`, `CLAUDE.md` → `.`; D-140).
    pub fn sibling(&self, link: &str, norm: &str) -> ArtifactModel {
        let (dir, base) = norm.rsplit_once('/').unwrap_or((".", norm));
        let mut m = DocumentBuilder::new(self.t)
            .title(link.rsplit('/').next().unwrap_or(link))
            .build();
        match self.t.info().output_name_key {
            Some(OutputNameKey::Extension) => m.extension = node_ext(base).to_owned(),
            Some(OutputNameKey::Target) => m.target = base.to_owned(),
            None => {}
        }
        m.sug_dir = vec![dir.to_owned()];
        m.blocks = vec![ModelBlock::default()];
        m
    }

    /// The index note: `index: true`, the members' callout with one `- [[link]]` per sibling (no
    /// display text; D-140).
    pub fn index(&self, links: &[String], name: &str) -> ArtifactModel {
        let mut m = DocumentBuilder::new(self.t).title(name).build();
        m.index = true;
        let code = std::iter::once(INDEX_CALLOUT.to_owned())
            .chain(links.iter().map(|l| format!("> - [[{l}]]")))
            .collect::<Vec<_>>()
            .join("\n");
        m.layout.payload = PayloadKind::Index;
        m.blocks = vec![ModelBlock {
            code,
            ..ModelBlock::default()
        }];
        m
    }

    /// `MDA_Index`, else `MDA_Index-2`, `MDA_Index-3`... while a link has that name (ASCII case
    /// folded: one file on macOS and Windows).
    pub fn name(&self, links: &[String]) -> String {
        let mut name = "MDA_Index".to_owned();
        let mut n = 1;
        while links.iter().any(|l| l.eq_ignore_ascii_case(&name)) {
            n += 1;
            name = format!("MDA_Index-{n}");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_name_steps_aside_for_a_member_of_that_name_any_case() {
        let b = IndexBuilder::new(ArtifactType::Template);
        assert_eq!(b.name(&["a".into()]), "MDA_Index");
        assert_eq!(
            b.name(&["mda_index".into(), "MDA_Index-2".into()]),
            "MDA_Index-3"
        );
    }
}
