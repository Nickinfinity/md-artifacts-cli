//! The `none` delivery.

use super::{Delivery, DeliveryError, DeliveryPlan, DeliveryRequest};
use crate::model::ParsedArtifact;

/// Delivery of Variables and LeetCode: never delivered (D-139). Pattern: Strategy (Null Object, Flyweight static `NO_DELIVERY`).
///
/// # Examples
///
/// ```
/// use mda_core::delivery::{NoDelivery, Delivery};
/// let _: &dyn Delivery = &NoDelivery;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct NoDelivery;

/// The one shared instance (Flyweight).
pub static NO_DELIVERY: NoDelivery = NoDelivery;

impl Delivery for NoDelivery {
    fn name(&self) -> &'static str {
        "none"
    }

    fn plan(
        &self,
        p: &ParsedArtifact,
        req: &DeliveryRequest<'_>,
    ) -> Result<DeliveryPlan, DeliveryError> {
        let _ = (p, req);
        Err(DeliveryError::NotDelivered)
    }
}
