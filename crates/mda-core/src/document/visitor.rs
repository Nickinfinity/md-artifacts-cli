//! [`DocumentVisitor`] (W7, T7.5) and its [`walk`].

use crate::kinds::KindRegistry;
use crate::model::{ArtifactModel, Layout, ModelBlock};
use crate::properties::{PropValue, PropertyKey};

/// Visits a model's properties, blocks and layout in emit order. Pattern: Visitor (first
/// consumer: the guard's field pairs, T7.3; W12: validation rules).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mut dyn mda_core::document::DocumentVisitor) {}
/// ```
pub trait DocumentVisitor {
    /// One property with its value.
    fn property(&mut self, k: &'static PropertyKey, v: PropValue<'_>);
    /// One block, by index.
    fn block(&mut self, i: usize, b: &ModelBlock);
    /// The layout.
    fn layout(&mut self, l: &Layout);
}

/// Walk `m`: its kind's properties in emit order, then each block, then the layout.
///
/// # Examples
///
/// ```no_run
/// # struct V; impl mda_core::document::DocumentVisitor for V {
/// #   fn property(&mut self, _: &'static mda_core::properties::PropertyKey, _: mda_core::properties::PropValue<'_>) {}
/// #   fn block(&mut self, _: usize, _: &mda_core::model::ModelBlock) {}
/// #   fn layout(&mut self, _: &mda_core::model::Layout) {} }
/// let m: mda_core::model::ArtifactModel = serde_json::from_str(r#"{"artifactType":"Snippet"}"#).unwrap();
/// mda_core::document::visitor::walk(&m, &mut V);
/// ```
pub fn walk(m: &ArtifactModel, v: &mut dyn DocumentVisitor) {
    for k in KindRegistry::of(m.artifact_type).props().keys() {
        v.property(k, (k.write)(m));
    }
    for (i, b) in m.blocks.iter().enumerate() {
        v.block(i, b);
    }
    v.layout(&m.layout);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::properties::{PropValue, PropertyKey};

    #[derive(Default)]
    struct Rec(Vec<String>);

    impl DocumentVisitor for Rec {
        fn property(&mut self, k: &'static PropertyKey, v: PropValue<'_>) {
            self.0.push(format!("p:{}={v:?}", k.disk));
        }
        fn block(&mut self, i: usize, _: &ModelBlock) {
            self.0.push(format!("b:{i}"));
        }
        fn layout(&mut self, _: &Layout) {
            self.0.push("layout".into());
        }
    }

    #[test]
    fn walk_order_is_properties_blocks_layout() {
        let m: ArtifactModel = serde_json::from_str(
            r#"{"artifactType":"Snippet","title":"T","blocks":[{"code":"a"},{"code":"b"}]}"#,
        )
        .unwrap();
        let mut r = Rec::default();
        walk(&m, &mut r);
        let at = |p: &str| r.0.iter().position(|x| x.starts_with(p)).unwrap();
        assert!(at("p:") < at("b:0") && at("b:0") < at("b:1") && at("b:1") < at("layout"));
        let keys: Vec<String> = KindRegistry::of(m.artifact_type)
            .props()
            .keys()
            .iter()
            .map(|k| format!("p:{}", k.disk))
            .collect();
        let got: Vec<String> =
            r.0.iter()
                .filter(|x| x.starts_with("p:"))
                .map(|x| x.split('=').next().unwrap().to_owned())
                .collect();
        assert_eq!(got, keys);
        assert_eq!(r.0.last().unwrap(), "layout");
    }
}
