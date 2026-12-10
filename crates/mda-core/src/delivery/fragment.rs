//! The `fragment` delivery.

use super::{Delivery, DeliveryError, DeliveryPlan, DeliveryRequest, TextPlan};
use crate::model::ParsedArtifact;
use crate::render::{JoinError, JoinTechnique, Rendered, TerminalSafety, render_artifact};

/// Delivery of Snippet, Command and AIPrompt: rendered text inserted into a file by the client. Pattern: Strategy (Flyweight static `FRAGMENT_DELIVERY`).
///
/// # Examples
///
/// ```
/// use mda_core::delivery::{FragmentDelivery, Delivery};
/// let _: &dyn Delivery = &FragmentDelivery;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct FragmentDelivery;

/// The one shared instance (Flyweight).
pub static FRAGMENT_DELIVERY: FragmentDelivery = FragmentDelivery;

impl Delivery for FragmentDelivery {
    fn name(&self) -> &'static str {
        "fragment"
    }

    fn plan(
        &self,
        p: &ParsedArtifact,
        req: &DeliveryRequest<'_>,
    ) -> Result<DeliveryPlan, DeliveryError> {
        let rendered =
            render_artifact(p, req.block, None, req.values).map_err(DeliveryError::Render)?;
        Ok(DeliveryPlan::Text(TextPlan { rendered }))
    }
}

impl FragmentDelivery {
    /// The render finish: join the rendered text into one line when a technique is asked for. The
    /// one place `joined` becomes true, and only after every kept line passed the scanner.
    ///
    /// # Examples
    ///
    /// ```
    /// use mda_core::{delivery::FRAGMENT_DELIVERY, render::Rendered};
    /// let r = Rendered { output: "a".into(), warnings: vec![], contains_escape: false, joined: false };
    /// assert!(!FRAGMENT_DELIVERY.finish(r, None).unwrap().joined);
    /// ```
    pub fn finish(
        &self,
        rendered: Rendered,
        join: Option<JoinTechnique>,
    ) -> Result<Rendered, JoinError> {
        let Some(t) = join else { return Ok(rendered) };
        let mut r = rendered;
        r.output = t.strategy().join(&r.output)?;
        r.contains_escape = TerminalSafety::new().contains_control(&r.output);
        r.joined = true;
        Ok(r)
    }
}
