//! The edits of a Variables file (`vars.*`): the eight mutators of `variables.rs` as commands.

use super::{DocumentEdit, EditContext, EditError, EditMode, Edited};
use crate::model::{ArtifactModel, ModelBlock, ParsedVar};
use crate::parse::text::js_trim;
use crate::registry::ArtifactType;
use crate::variables::{
    SubsetRef, block, is_flat, is_var_name, model_of, new_heading, target, unique_default_name,
    var_at,
};
use crate::vks::VksValue;

/// The shared edit path of the Variables ops: the note must be a Variables file, then `f` mutates
/// its model (D-97; the type refusal is the shell's `bad_path`, D-103).
pub(super) fn on_model(
    cx: &EditContext<'_>,
    f: impl FnOnce(&mut ArtifactModel) -> Result<(), EditError>,
) -> Result<Edited, EditError> {
    let t = cx.parsed.frontmatter.artifact_type;
    if t != ArtifactType::Variables {
        return Err(EditError::WrongType(t));
    }
    let mut m = model_of(cx.parsed)?;
    f(&mut m)?;
    Ok(Edited::Model(m))
}

/// Add a variable (`vars.var.add`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::AddVar) {}
/// ```
#[derive(Debug, Clone)]
pub struct AddVar {
    /// The sub-set (`None` = the flat block).
    pub at: Option<SubsetRef>,
    /// The variable name.
    pub name: String,
    /// The value.
    pub value: VksValue,
}

impl DocumentEdit for AddVar {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| self.run(m))
    }
}

impl AddVar {
    /// The mutation on an editable model; validates fully before its first write.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::edit::AddVar::run;
    /// ```
    pub fn run(&self, m: &mut ArtifactModel) -> Result<(), EditError> {
        if !is_var_name(&self.name) {
            return Err(EditError::BadName(self.name.clone()));
        }
        // Only now is a push safe: nothing below can fail for a blank file.
        if self.at.is_none() && m.blocks.is_empty() {
            m.blocks.push(ModelBlock::default());
        }
        let b = block(m, target(m, self.at.as_ref())?)?;
        if b.vars.iter().any(|v| v.name == self.name) {
            return Err(EditError::VarExists(self.name.clone()));
        }
        b.vars.push(ParsedVar {
            name: self.name.clone(),
            value: self.value.clone(),
        });
        Ok(())
    }
}

/// Rename a variable (`vars.var.rename`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::RenameVar) {}
/// ```
#[derive(Debug, Clone)]
pub struct RenameVar {
    /// The sub-set (`None` = the flat block).
    pub at: Option<SubsetRef>,
    /// The variable name.
    pub name: String,
    /// The new name.
    pub new_name: String,
}

impl DocumentEdit for RenameVar {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| self.run(m))
    }
}

impl RenameVar {
    /// The mutation on an editable model; validates fully before its first write.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::edit::RenameVar::run;
    /// ```
    pub fn run(&self, m: &mut ArtifactModel) -> Result<(), EditError> {
        if !is_var_name(&self.new_name) {
            return Err(EditError::BadName(self.new_name.clone()));
        }
        let b = block(m, target(m, self.at.as_ref())?)?;
        let k = var_at(b, &self.name)?;
        if self.new_name != self.name && b.vars.iter().any(|v| v.name == self.new_name) {
            return Err(EditError::VarExists(self.new_name.clone()));
        }
        if let Some(v) = b.vars.get_mut(k) {
            v.name.clone_from(&self.new_name);
        }
        Ok(())
    }
}

/// Set a variable's value (`vars.var.set`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::SetVar) {}
/// ```
#[derive(Debug, Clone)]
pub struct SetVar {
    /// The sub-set (`None` = the flat block).
    pub at: Option<SubsetRef>,
    /// The variable name.
    pub name: String,
    /// The value.
    pub value: VksValue,
}

impl DocumentEdit for SetVar {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| self.run(m))
    }
}

impl SetVar {
    /// The mutation on an editable model; validates fully before its first write.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::edit::SetVar::run;
    /// ```
    pub fn run(&self, m: &mut ArtifactModel) -> Result<(), EditError> {
        let b = block(m, target(m, self.at.as_ref())?)?;
        let k = var_at(b, &self.name)?;
        if let Some(v) = b.vars.get_mut(k) {
            v.value = self.value.clone();
        }
        Ok(())
    }
}

/// Delete a variable (`vars.var.delete`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::DeleteVar) {}
/// ```
#[derive(Debug, Clone)]
pub struct DeleteVar {
    /// The sub-set (`None` = the flat block).
    pub at: Option<SubsetRef>,
    /// The variable name.
    pub name: String,
}

impl DocumentEdit for DeleteVar {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| self.run(m))
    }
}

impl DeleteVar {
    /// The mutation on an editable model; validates fully before its first write.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::edit::DeleteVar::run;
    /// ```
    pub fn run(&self, m: &mut ArtifactModel) -> Result<(), EditError> {
        let b = block(m, target(m, self.at.as_ref())?)?;
        var_at(b, &self.name)?;
        b.vars.retain(|v| v.name != self.name);
        Ok(())
    }
}

/// Add a sub-set (`vars.subset.add`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::AddSubset) {}
/// ```
#[derive(Debug, Clone)]
pub struct AddSubset {
    /// The new heading.
    pub heading: String,
}

impl DocumentEdit for AddSubset {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| self.run(m))
    }
}

impl AddSubset {
    /// The mutation on an editable model; validates fully before its first write.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::edit::AddSubset::run;
    /// ```
    pub fn run(&self, m: &mut ArtifactModel) -> Result<(), EditError> {
        let h = new_heading(m, &self.heading, None)?;
        if is_flat(m) {
            // TS :278–281: the new heading is the only name taken.
            if let Some(b) = m.blocks.first_mut() {
                b.heading = unique_default_name(&[&h]);
            }
        }
        m.blocks.push(ModelBlock {
            heading: h,
            ..ModelBlock::default()
        });
        Ok(())
    }
}

/// Rename a sub-set (`vars.subset.rename`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::RenameSubset) {}
/// ```
#[derive(Debug, Clone)]
pub struct RenameSubset {
    /// The sub-set.
    pub at: SubsetRef,
    /// The new heading.
    pub heading: String,
}

impl DocumentEdit for RenameSubset {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| self.run(m))
    }
}

impl RenameSubset {
    /// The mutation on an editable model; validates fully before its first write.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::edit::RenameSubset::run;
    /// ```
    pub fn run(&self, m: &mut ArtifactModel) -> Result<(), EditError> {
        let i = target(m, Some(&self.at))?;
        let h = new_heading(m, &self.heading, Some(i))?;
        block(m, i)?.heading = h;
        Ok(())
    }
}

/// Set a sub-set's description (`vars.subset.describe`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::DescribeSubset) {}
/// ```
#[derive(Debug, Clone)]
pub struct DescribeSubset {
    /// The sub-set.
    pub at: SubsetRef,
    /// The description.
    pub description: String,
}

impl DocumentEdit for DescribeSubset {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| self.run(m))
    }
}

impl DescribeSubset {
    /// The mutation on an editable model; validates fully before its first write.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::edit::DescribeSubset::run;
    /// ```
    pub fn run(&self, m: &mut ArtifactModel) -> Result<(), EditError> {
        let i = target(m, Some(&self.at))?;
        let b = block(m, i)?;
        if b.heading.is_empty() {
            return Err(EditError::UntitledDescription);
        }
        b.description = js_trim(&self.description).to_owned();
        Ok(())
    }
}

/// Delete a sub-set (`vars.subset.delete`). Pattern: Command (a [`DocumentEdit`]).
///
/// # Examples
///
/// ```
/// fn _takes(_: &mda_core::edit::DeleteSubset) {}
/// ```
#[derive(Debug, Clone)]
pub struct DeleteSubset {
    /// The sub-set.
    pub at: SubsetRef,
}

impl DocumentEdit for DeleteSubset {
    fn mode(&self) -> EditMode {
        EditMode::Model
    }

    fn apply(&self, cx: &EditContext<'_>) -> Result<Edited, EditError> {
        on_model(cx, |m| self.run(m))
    }
}

impl DeleteSubset {
    /// The mutation on an editable model; validates fully before its first write.
    ///
    /// # Examples
    ///
    /// ```
    /// let _ = mda_core::edit::DeleteSubset::run;
    /// ```
    pub fn run(&self, m: &mut ArtifactModel) -> Result<(), EditError> {
        let i = target(m, Some(&self.at))?;
        m.blocks.remove(i);
        Ok(())
    }
}
