//! The `whole_file` delivery.

use super::{
    Delivery, DeliveryError, DeliveryPlan, DeliveryRequest, DestinationResolver, FilePlan,
};
use crate::model::ParsedArtifact;
use crate::naming::policy::output_name;
use crate::render::render_artifact;

/// Delivery of Template and AIAgentsInstructions: rendered into a file of their own. Pattern: Strategy (Flyweight static `WHOLE_FILE_DELIVERY`).
///
/// # Examples
///
/// ```
/// use mda_core::delivery::{WholeFileDelivery, Delivery};
/// let _: &dyn Delivery = &WholeFileDelivery;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct WholeFileDelivery;

/// The one shared instance (Flyweight).
pub static WHOLE_FILE_DELIVERY: WholeFileDelivery = WholeFileDelivery;

impl Delivery for WholeFileDelivery {
    fn name(&self) -> &'static str {
        "whole_file"
    }

    fn plan(
        &self,
        p: &ParsedArtifact,
        req: &DeliveryRequest<'_>,
    ) -> Result<DeliveryPlan, DeliveryError> {
        self.check(p)?;
        let name = output_name(p, req.file_name).map_err(DeliveryError::Name)?;
        let rel = DestinationResolver::new()
            .dest_rel(req.dest_dir, &name)
            .map_err(DeliveryError::DestDir)?;
        let out = render_artifact(p, req.block, None, req.values).map_err(DeliveryError::Render)?;
        Ok(DeliveryPlan::File(FilePlan {
            rel,
            output: out.output,
            warnings: out.warnings,
            contains_escape: out.contains_escape,
        }))
    }
}

impl WholeFileDelivery {
    /// The whole-file checks, in the one skip order: the parsed type writes a file, not an index,
    /// at most one block. The parsed type decides, not the directory.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::{delivery::WholeFileDelivery, document::DocumentParser};
    /// let p = DocumentParser::new().parse("---\nMDArtifact_Type: Snippet\n---\n# a\n```sh\nx\n```\n", "Snippets/a.md");
    /// assert!(WholeFileDelivery.check(&p).is_err());
    /// ```
    pub fn check(&self, p: &ParsedArtifact) -> Result<(), DeliveryError> {
        let ty = p.frontmatter.artifact_type;
        if !crate::kinds::KindRegistry::of(ty).writes_file() {
            return Err(DeliveryError::NotWholeFile { ty });
        }
        if p.frontmatter.index == Some(true) {
            return Err(DeliveryError::IsIndex);
        }
        if p.blocks.len() > 1 {
            return Err(DeliveryError::MultiBlock {
                count: p.blocks.len(),
            });
        }
        Ok(())
    }
}
