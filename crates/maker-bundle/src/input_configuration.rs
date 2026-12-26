//! Port of `InputConfiguration`: the arguments `MakerCommand` does not ask
//! for.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/InputConfiguration.php

/// `final class InputConfiguration`.
#[derive(Debug, Clone, Default)]
pub struct InputConfiguration {
    non_interactive_arguments: Vec<String>,
}

impl InputConfiguration {
    /// `new InputConfiguration()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Call in `MakerInterface::configureCommand()` to disable the automatic
    /// interactive prompt for an argument.
    pub fn set_argument_as_non_interactive(&mut self, argument_name: &str) {
        self.non_interactive_arguments
            .push(argument_name.to_owned());
    }

    /// `getNonInteractiveArguments()`.
    #[must_use]
    pub fn get_non_interactive_arguments(&self) -> &[String] {
        &self.non_interactive_arguments
    }
}
