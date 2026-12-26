//! The compiler passes `MakerBundle` adds.
//!
//! Upstream: none

pub mod make_command_registration_pass;
pub mod remove_missing_parameters_pass;

pub use make_command_registration_pass::MakeCommandRegistrationPass;
pub use remove_missing_parameters_pass::RemoveMissingParametersPass;
