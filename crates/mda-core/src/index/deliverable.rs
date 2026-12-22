//! The deliverable component of the index composite.

use super::ArtifactIndex;
use crate::delivery::{
    Delivery, DeliveryError, DeliveryPlan, DeliveryPlanBuilder, DeliveryRequest,
};
use crate::model::ParsedArtifact;

/// Something that can plan its own delivery. Pattern: Composite (component: `plan()` only).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::index::Deliverable) {}
/// ```
pub trait Deliverable {
    /// The plans of this deliverable (a leaf has one, an index one per member).
    fn plan(&self) -> Result<Vec<DeliveryPlan>, DeliveryError>;
}

/// One whole-file artifact. Pattern: Composite (leaf).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::index::WholeFileArtifact<'_>) {}
/// ```
#[derive(Clone, Copy)]
pub struct WholeFileArtifact<'a> {
    /// The kind's delivery strategy.
    pub delivery: &'static dyn Delivery,
    pub p: &'a ParsedArtifact,
    pub req: DeliveryRequest<'a>,
}

impl Deliverable for WholeFileArtifact<'_> {
    fn plan(&self) -> Result<Vec<DeliveryPlan>, DeliveryError> {
        let plan = DeliveryPlanBuilder::new(self.p)
            .block(self.req.block)
            .file_name(self.req.file_name)
            .values(self.req.values)
            .dest_dir(self.req.dest_dir)
            .build(self.delivery)?;
        Ok(vec![plan])
    }
}

impl Deliverable for ArtifactIndex<'_> {
    fn plan(&self) -> Result<Vec<DeliveryPlan>, DeliveryError> {
        let mut all = Vec::new();
        for m in &self.members {
            all.extend(m.plan()?);
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delivery::{DeliveryPlan, WHOLE_FILE_DELIVERY};
    use crate::document::DocumentParser;
    use crate::index::DeliverableFactory;
    use crate::kinds::KindRegistry;
    use crate::render::Values;

    const SNIPPET: &str = "---\nMDArtifact_Type: Snippet\n---\n# a\n```sh\nx\n```\n";
    const TEMPLATE: &str =
        "---\nMDArtifact_Type: Template\nTemplate_Extension: txt\n---\n# a\n```txt\nhi\n```\n";

    #[test]
    fn a_snippet_through_the_factory_plans_text() {
        let p = DocumentParser::new().parse(SNIPPET, "Snippets/a.md");
        let values = Values::new();
        let req = DeliveryRequest {
            block: None,
            file_name: None,
            values: &values,
            dest_dir: "",
        };
        let kind = KindRegistry::of(p.frontmatter.artifact_type);
        let plans = DeliverableFactory::new()
            .create(kind, &p, req)
            .plan()
            .unwrap();
        assert!(matches!(plans[0], DeliveryPlan::Text(_)));
    }

    #[test]
    fn an_index_plans_its_members_in_order() {
        let (a, b) = (
            DocumentParser::new().parse(TEMPLATE, "Templates/a.md"),
            DocumentParser::new().parse(&TEMPLATE.replace("# a", "# b"), "Templates/b.md"),
        );
        let values = Values::new();
        let leaf = |p, name| WholeFileArtifact {
            p,
            delivery: &WHOLE_FILE_DELIVERY,
            req: DeliveryRequest {
                block: None,
                file_name: Some(name),
                values: &values,
                dest_dir: "",
            },
        };
        let idx = ArtifactIndex {
            members: vec![leaf(&a, "one"), leaf(&b, "two")],
        };
        let rels: Vec<_> = idx
            .plan()
            .unwrap()
            .into_iter()
            .map(|p| match p {
                DeliveryPlan::File(f) => f.rel,
                DeliveryPlan::Text(_) => String::new(),
            })
            .collect();
        assert_eq!(rels, ["one.txt", "two.txt"]);
        assert!(idx.conflicts().is_empty());
        let clash = ArtifactIndex {
            members: vec![leaf(&a, "one"), leaf(&b, "two"), leaf(&b, "ONE")],
        };
        let c = clash.conflicts();
        assert_eq!(
            (c.len(), c[0].rel.as_str(), c[0].members.clone()),
            (1, "one.txt", vec![0, 2])
        );
    }
}
