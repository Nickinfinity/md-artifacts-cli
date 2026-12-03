//! The subscriber that rewrites index links after a rename (`updateLinks`).

use super::links as rename_links;
use super::{DomainEvent, EventOutcome, EventSubscriber};
use crate::command::ExecutionContext;

/// Rewrites the link targets of linking template indexes when a note is renamed. Pattern: Observer
/// (concrete subscriber; stateless).
///
/// # Examples
///
/// ```
/// let _s: &dyn mda_ops::events::EventSubscriber = &mda_ops::events::LinkRewriter;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct LinkRewriter;

impl EventSubscriber for LinkRewriter {
    fn on(&self, event: &DomainEvent, cx: &ExecutionContext<'_>) -> EventOutcome {
        let DomainEvent::ArtifactRenamed {
            place,
            old,
            new,
            update_links,
        } = event
        else {
            return EventOutcome::default();
        };
        // Both modes scan the same way; `update_links` only decides rewrite vs warn.
        if !update_links {
            return EventOutcome {
                updated: Vec::new(),
                warnings: rename_links::warn_links(cx, place, old),
            };
        }
        let (warnings, done) = rename_links::rewrite_links_to(cx, place, old, new);
        EventOutcome {
            updated: done.into_iter().map(|u| (u.path, u.hash)).collect(),
            warnings,
        }
    }
}
