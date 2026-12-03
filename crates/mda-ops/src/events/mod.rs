//! Domain events (W8, D-98): what a write tells the rest of the engine. Subscribers return
//! outcomes the publisher merges; an empty list is the Null Object.

mod link_rewriter;
mod links;

pub use link_rewriter::LinkRewriter;

use crate::OpError;
use crate::command::ExecutionContext;
use crate::location::Place;

/// Something that happened to an artifact. Pattern: Observer (the event; Value Object).
///
/// # Examples
///
/// ```
/// let e = mda_ops::events::DomainEvent::ArtifactDeleted { path: "Snippets/a.md".into() };
/// assert!(matches!(e, mda_ops::events::DomainEvent::ArtifactDeleted { .. }));
/// ```
#[derive(Debug, Clone)]
pub enum DomainEvent {
    /// A note moved from `old` to `new` (virtual paths) in `place`.
    ArtifactRenamed {
        place: Place,
        old: String,
        new: String,
        update_links: bool,
    },
    /// A note was written; `hash` is its new content hash.
    ArtifactWritten { path: String, hash: String },
    /// A note was deleted.
    ArtifactDeleted { path: String },
}

/// What subscribers did: the files they rewrote (path, hash) and the warnings they raise.
/// Pattern: Value Object (merged by the publisher).
///
/// # Examples
///
/// ```
/// let o = mda_ops::events::EventOutcome::default();
/// assert!(o.updated.is_empty() && o.warnings.is_empty());
/// ```
#[derive(Debug, Default)]
pub struct EventOutcome {
    pub updated: Vec<(String, String)>,
    pub warnings: Vec<OpError>,
}

impl EventOutcome {
    /// Append `other`'s updates and warnings after this outcome's.
    pub fn merge(&mut self, other: EventOutcome) {
        self.updated.extend(other.updated);
        self.warnings.extend(other.warnings);
    }
}

/// A listener for [`DomainEvent`]s. Pattern: Observer (subscriber).
///
/// # Examples
///
/// ```
/// fn _takes(_: &dyn mda_ops::events::EventSubscriber) {}
/// ```
pub trait EventSubscriber {
    /// React to `event`; the outcome is merged into the publisher's.
    fn on(&self, event: &DomainEvent, cx: &ExecutionContext<'_>) -> EventOutcome;
}

/// Tells every subscriber about an event. Pattern: Observer (subject); with no subscribers it is a
/// Null Object.
///
/// # Examples
///
/// ```
/// let _p = mda_ops::events::EventPublisher::new(Vec::new());
/// ```
pub struct EventPublisher {
    subscribers: Vec<Box<dyn EventSubscriber>>,
}

impl EventPublisher {
    /// A publisher over `subscribers`, notified in order.
    pub const fn new(subscribers: Vec<Box<dyn EventSubscriber>>) -> Self {
        Self { subscribers }
    }

    /// The default wiring: [`LinkRewriter`] only.
    pub fn standard() -> Self {
        Self::new(vec![Box::new(LinkRewriter)])
    }

    /// Notify every subscriber and merge their outcomes.
    pub fn publish(&self, event: &DomainEvent, cx: &ExecutionContext<'_>) -> EventOutcome {
        let mut out = EventOutcome::default();
        for s in &self.subscribers {
            out.merge(s.on(event, cx));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Fixture;

    struct Fake(&'static str);
    impl EventSubscriber for Fake {
        fn on(&self, _: &DomainEvent, _: &ExecutionContext<'_>) -> EventOutcome {
            EventOutcome {
                updated: vec![(self.0.into(), "h".into())],
                warnings: vec![OpError::new("x.y").with("who", self.0)],
            }
        }
    }

    #[test]
    fn merge_appends_in_order() {
        let mut a = EventOutcome {
            updated: vec![("a".into(), "1".into())],
            warnings: vec![OpError::new("w.a")],
        };
        a.merge(EventOutcome {
            updated: vec![("b".into(), "2".into())],
            warnings: vec![OpError::new("w.b")],
        });
        assert_eq!(
            a.updated,
            [("a".into(), "1".into()), ("b".into(), "2".into())]
        );
        assert_eq!(
            a.warnings.iter().map(|w| w.code).collect::<Vec<_>>(),
            ["w.a", "w.b"]
        );
    }

    #[test]
    fn publish_notifies_in_order_and_empty_is_null() {
        let ev = DomainEvent::ArtifactDeleted {
            path: "Snippets/a.md".into(),
        };
        Fixture::new(None).with(|cx| {
            let p = EventPublisher::new(vec![Box::new(Fake("one")), Box::new(Fake("two"))]);
            let o = p.publish(&ev, cx);
            assert_eq!(
                o.updated.iter().map(|u| u.0.as_str()).collect::<Vec<_>>(),
                ["one", "two"]
            );
            assert_eq!(o.warnings.len(), 2);
            let n = EventPublisher::new(Vec::new()).publish(&ev, cx);
            assert!(n.updated.is_empty() && n.warnings.is_empty());
        });
    }
}
