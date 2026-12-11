//! File delivery (W10): how an artifact leaves the vault as a file or as text. One [`Delivery`]
//! strategy per delivery kind; the plan is pure (core does no I/O), `mda-ops` writes it.

pub mod destinations;
pub mod fragment;
pub mod none;
pub mod plan;
pub mod whole_file;

pub use destinations::{
    DestDirRejected, DestRuleError, DestinationResolver, MAX_SUG_DIR, WorkspaceAnchor,
};
pub use fragment::{FRAGMENT_DELIVERY, FragmentDelivery};
pub use none::{NO_DELIVERY, NoDelivery};
pub use plan::{DeliveryPlan, DeliveryPlanBuilder, FilePlan, TextPlan};
pub use whole_file::{WHOLE_FILE_DELIVERY, WholeFileDelivery};

use crate::model::ParsedArtifact;
use crate::naming::NameError;
use crate::registry::ArtifactType;
use crate::render::{JoinError, RenderError, Values};

/// What a delivery is asked for. Pattern: Value Object (read-only request, DTO).
///
/// # Examples
///
/// ```
/// use mda_core::{delivery::DeliveryRequest, render::Values};
/// let values = Values::new();
/// let r = DeliveryRequest { block: None, file_name: None, values: &values, dest_dir: "" };
/// assert!(r.block.is_none());
/// ```
#[derive(Debug, Clone, Copy)]
pub struct DeliveryRequest<'a> {
    /// The block to deliver (`None` = the artifact's one block).
    pub block: Option<usize>,
    /// The typed output name, if the client gave one.
    pub file_name: Option<&'a str>,
    /// The client's values for the render.
    pub values: &'a Values,
    /// The workspace-relative destination folder (`""` = the anchor).
    pub dest_dir: &'a str,
}

/// Why a delivery produced no plan; `mda-ops` maps each to today's code. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// use mda_core::delivery::DeliveryError;
/// assert_ne!(DeliveryError::IsIndex, DeliveryError::NotDelivered);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryError {
    /// The type is not written as a whole file.
    NotWholeFile { ty: ArtifactType },
    /// An index note is not delivered itself.
    IsIndex,
    /// A whole file holds exactly one block.
    MultiBlock { count: usize },
    /// The output name was refused.
    Name(NameError),
    /// The render failed (block not found, a limit).
    Render(RenderError),
    /// The join refused.
    Join(JoinError),
    /// The kind is not delivered at all.
    NotDelivered,
    /// The destination folder was refused.
    DestDir(DestDirRejected),
}

/// How a kind's artifacts are delivered. Pattern: Strategy (one per delivery kind, handed out by
/// `ArtifactKind::delivery`).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_core::delivery::Delivery) {}
/// ```
pub trait Delivery: Sync {
    /// The strategy's name (`whole_file`, `fragment`, `none`).
    fn name(&self) -> &'static str;
    /// Plan the delivery of `p`; nothing is written.
    fn plan(
        &self,
        p: &ParsedArtifact,
        req: &DeliveryRequest<'_>,
    ) -> Result<DeliveryPlan, DeliveryError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::DocumentParser;

    fn snippet() -> ParsedArtifact {
        DocumentParser::new().parse(
            "---\nMDArtifact_Type: Snippet\n---\n# a\n```sh\necho hi\n```\n",
            "Snippets/a.md",
        )
    }

    fn req(values: &Values) -> DeliveryRequest<'_> {
        DeliveryRequest {
            block: None,
            file_name: None,
            values,
            dest_dir: "",
        }
    }

    #[test]
    fn fragment_plans_text() {
        let v = Values::new();
        let plan = FRAGMENT_DELIVERY.plan(&snippet(), &req(&v)).unwrap();
        assert!(matches!(plan, DeliveryPlan::Text(t) if t.rendered.output == "echo hi"));
    }

    #[test]
    fn no_delivery_is_not_delivered() {
        let v = Values::new();
        assert_eq!(
            NO_DELIVERY.plan(&snippet(), &req(&v)),
            Err(DeliveryError::NotDelivered)
        );
    }

    #[test]
    fn whole_file_refuses_a_snippet_and_a_bad_dest() {
        let v = Values::new();
        assert!(matches!(
            WHOLE_FILE_DELIVERY.plan(&snippet(), &req(&v)),
            Err(DeliveryError::NotWholeFile { .. })
        ));
        let t = DocumentParser::new().parse(
            "---\nMDArtifact_Type: Template\nTemplate_Extension: txt\n---\n# a\n```txt\nhi\n```\n",
            "Templates/a.md",
        );
        let r = DeliveryRequest {
            dest_dir: "../x",
            ..req(&v)
        };
        assert!(matches!(
            WHOLE_FILE_DELIVERY.plan(&t, &r),
            Err(DeliveryError::DestDir(_))
        ));
        let ok = DeliveryRequest {
            dest_dir: "d",
            ..req(&v)
        };
        assert!(
            matches!(WHOLE_FILE_DELIVERY.plan(&t, &ok), Ok(DeliveryPlan::File(f)) if f.rel == "d/a.txt")
        );
    }
}
