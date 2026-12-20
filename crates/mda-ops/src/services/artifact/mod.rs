//! The artifact use-cases (W8): read, create, rewrite, rename, delete, one service each, behind
//! one Facade. The request structs stay thin Command shells over it (D-100).

mod collision;
mod creator;
mod deleter;
mod policy;
mod reader;
mod renamer;
mod rewriter;
mod title;

pub use collision::CaseCollisionRule;
pub use creator::ArtifactCreator;
pub use deleter::ArtifactDeleter;
pub use policy::{
    GENERIC_REWRITE, GenericRewrite, LEETCODE_REWRITE, LeetCodeRewrite, RewritePolicy,
};
pub use reader::ArtifactReaderService;
pub use renamer::ArtifactRenamer;
pub use rewriter::ArtifactRewriter;
pub use title::TitleCheck;

/// The artifact use-cases as one entry. Pattern: Facade (over the five services).
///
/// # Examples
///
/// ```
/// let s = mda_ops::services::artifact::ArtifactService::new();
/// let _ = s.reader();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ArtifactService {
    reader: ArtifactReaderService,
    creator: ArtifactCreator,
    rewriter: ArtifactRewriter,
    renamer: ArtifactRenamer,
    deleter: ArtifactDeleter,
}

impl ArtifactService {
    /// The service over its five parts.
    pub const fn new() -> Self {
        Self {
            reader: ArtifactReaderService,
            creator: ArtifactCreator,
            rewriter: ArtifactRewriter,
            renamer: ArtifactRenamer,
            deleter: ArtifactDeleter,
        }
    }

    /// The reader.
    pub const fn reader(&self) -> &ArtifactReaderService {
        &self.reader
    }

    /// The creator.
    pub const fn creator(&self) -> &ArtifactCreator {
        &self.creator
    }

    /// The rewriter.
    pub const fn rewriter(&self) -> &ArtifactRewriter {
        &self.rewriter
    }

    /// The renamer.
    pub const fn renamer(&self) -> &ArtifactRenamer {
        &self.renamer
    }

    /// The deleter.
    pub const fn deleter(&self) -> &ArtifactDeleter {
        &self.deleter
    }
}
