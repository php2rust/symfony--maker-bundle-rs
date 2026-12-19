//! The upstream test suite, one module per test file.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::disallowed_types,
    reason = "test code: a panic is a test failure, and the services are shared (Arc)"
)]

mod bundle_configuration_test;
mod dependency_builder_test;
mod file_manager_test;
mod generator_test;
mod str_test;
mod support;
mod validator_test;
mod command {
    mod maker_command_test;
}
mod dependency_injection {
    mod make_command_registration_pass;
}
mod util {
    mod autoloader_util_test;
    mod composer_autoloader_finder_test;
    mod maker_file_link_formatter_test;
}
