//! What a maker implements: [`MakerInterface`], and [`AbstractMaker`] for
//! its helpers.
//!
//! Upstream: none

pub mod abstract_maker;
pub mod application_aware_maker_interface;
pub mod maker_interface;

pub use abstract_maker::AbstractMaker;
pub use application_aware_maker_interface::ApplicationAwareMakerInterface;
pub use maker_interface::{MAKER_INTERFACE, MakerInterface};
