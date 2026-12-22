//! Building an index and its siblings.

use std::collections::HashSet;

use crate::document::DocumentBuilder;
use crate::model::{ArtifactModel, ModelBlock, PayloadKind};
use crate::names::INDEX_CALLOUT;
use crate::naming::stem::StemTitle;
use crate::naming::{case_fold, node_ext, node_stem};
use crate::registry::{ArtifactType, OutputNameKey};

/// The derived link of an input path (W13). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let m = mda_core::index::MemberLink { link: "a".into(), segments: vec!["a".into()] };
/// assert_eq!(m.segments.len(), 1);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberLink {
    /// The unique link (`claude/CLAUDE`, `A-2`).
    pub link: String,
    /// Its derived segments (dirs, then the stem), unjudged: an empty one is possible.
    pub segments: Vec<String>,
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

    /// `MDA_Index`, else `MDA_Index-2`, `MDA_Index-3`... while a link has that name (`case_fold`:
    /// one file on macOS and Windows).
    pub fn name(&self, links: &[String]) -> String {
        let mut name = "MDA_Index".to_owned();
        let mut n = 1;
        while links.iter().any(|l| case_fold(l) == case_fold(&name)) {
            n += 1;
            name = format!("MDA_Index-{n}");
        }
        name
    }

    /// The member link for `norm` (W13, D-93): each segment (dirs, then the file's stem) through
    /// `StemTitle::from_typed` (case kept), then its leading dots dropped (`.cursorrules` →
    /// `cursorrules`, `.github` → `github`: Obsidian hides dot names; `" .."` → empty, refused later);
    /// unique within `used`, the folded (`case_fold`) links taken so far, by a `-2`,
    /// `-3`... suffix (`a.ts, A.md` → `a`, `A-2`). Pure: `used` is not updated; the rules judge later.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::{index::IndexBuilder, registry::ArtifactType};
    /// let b = IndexBuilder::new(ArtifactType::AIAgentsInstructions);
    /// let m = b.member_link(".github/copilot-instructions.md", &Default::default());
    /// assert_eq!(m.link, "github/copilot-instructions");
    /// ```
    pub fn member_link(&self, norm: &str, used: &HashSet<String>) -> MemberLink {
        let mut raw: Vec<&str> = norm.split('/').collect();
        let base = raw.pop().unwrap_or_default();
        let segments: Vec<String> = raw
            .into_iter()
            .chain([node_stem(base)])
            .map(|s| {
                StemTitle::from_typed(s)
                    .as_str()
                    .trim_start_matches('.')
                    .to_owned()
            })
            .collect();
        let stem = segments.join("/");
        let mut link = stem.clone();
        let mut n = 1;
        while used.contains(&case_fold(&link)) {
            n += 1;
            link = format!("{stem}-{n}");
        }
        MemberLink { link, segments }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_links_keep_case_drop_a_files_leading_dots_and_dedupe_folded() {
        let b = IndexBuilder::new(ArtifactType::Template);
        let mut used = HashSet::new();
        let a = b.member_link("a.ts", &used);
        used.insert(case_fold(&a.link));
        assert_eq!(b.member_link("A.md", &used).link, "A-2");
        let m = b.member_link(".x/.env.example", &used);
        assert_eq!(m.segments, ["x", "env"]);
        assert_eq!(b.member_link(" ../b.ts", &used).segments, ["", "b"]);
        assert_eq!(
            b.member_link("my dir/My File.ts", &used).link,
            "my_dir/My_File"
        );
        assert_eq!(b.member_link("...", &used).segments, [""]);
    }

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
