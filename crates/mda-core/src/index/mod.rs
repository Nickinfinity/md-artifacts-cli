//! Indexes (W10): wikilink parsing and resolution, the index as a composite of deliverables, link
//! healing and the index builder.

pub mod artifact_index;
pub mod builder;
pub mod deliverable;
pub mod factory;
pub mod healer;
pub mod link_resolver;
pub mod wiki_link;

pub use artifact_index::{ArtifactIndex, OutputConflict};
pub use builder::{IndexBuilder, SlugLink, Unsluggable};
pub use deliverable::{Deliverable, WholeFileArtifact};
pub use factory::DeliverableFactory;
pub use healer::{Heal, LinkHealer};
pub use link_resolver::LinkResolver;
pub use wiki_link::{LinkForm, Member, MemberScan, WikiLink};
