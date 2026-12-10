//! The delivery plan (W10): what a delivery decided, before anything is written.

use super::{Delivery, DeliveryError, DeliveryRequest};
use crate::model::ParsedArtifact;
use crate::render::{Rendered, Values, Warning};

/// A file to write. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// let p = mda_core::delivery::FilePlan { rel: "a.ts".into(), output: "x".into(), warnings: vec![], contains_escape: false };
/// assert_eq!(p.rel, "a.ts");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePlan {
    /// The workspace-relative path.
    pub rel: String,
    /// The rendered text to write.
    pub output: String,
    /// The render's warnings.
    pub warnings: Vec<Warning>,
    /// Whether the text holds a terminal control.
    pub contains_escape: bool,
}

/// Text for the client to insert. Pattern: Value Object.
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::delivery::TextPlan) {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextPlan {
    /// The rendered text.
    pub rendered: Rendered,
}

/// The result of planning a delivery (wire-free; the strategies stay structs). Pattern: Value Object.
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::delivery::DeliveryPlan) {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryPlan {
    File(FilePlan),
    Text(TextPlan),
}

/// Collects a delivery's inputs. Pattern: Builder.
///
/// # Examples
///
/// ```
/// use mda_core::{delivery::DeliveryPlanBuilder, model::ParsedArtifact};
/// fn _takes(p: &ParsedArtifact) { let _ = DeliveryPlanBuilder::new(p).block(Some(0)).dest_dir("a"); }
/// ```
#[derive(Debug, Clone)]
pub struct DeliveryPlanBuilder<'a> {
    p: &'a ParsedArtifact,
    block: Option<usize>,
    file_name: Option<&'a str>,
    values: Option<&'a Values>,
    dest_dir: &'a str,
}

impl<'a> DeliveryPlanBuilder<'a> {
    /// Start a plan for `p`.
    pub const fn new(p: &'a ParsedArtifact) -> Self {
        Self {
            p,
            block: None,
            file_name: None,
            values: None,
            dest_dir: "",
        }
    }

    /// The block to deliver.
    pub const fn block(mut self, block: Option<usize>) -> Self {
        self.block = block;
        self
    }

    /// The typed output name.
    pub const fn file_name(mut self, file_name: Option<&'a str>) -> Self {
        self.file_name = file_name;
        self
    }

    /// The client's values.
    pub const fn values(mut self, values: &'a Values) -> Self {
        self.values = Some(values);
        self
    }

    /// The destination folder.
    pub const fn dest_dir(mut self, dest_dir: &'a str) -> Self {
        self.dest_dir = dest_dir;
        self
    }

    /// Plan through `delivery`.
    pub fn build(self, delivery: &dyn Delivery) -> Result<super::DeliveryPlan, DeliveryError> {
        let empty = Values::new();
        let req = DeliveryRequest {
            block: self.block,
            file_name: self.file_name,
            values: self.values.unwrap_or(&empty),
            dest_dir: self.dest_dir,
        };
        delivery.plan(self.p, &req)
    }
}
