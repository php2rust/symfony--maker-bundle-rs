//! Port of `AbstractMaker`: the helpers of the makers. Its empty
//! `interact()` is [`MakerInterface::interact`]'s default.
//!
//! `getHelpFileContents()` is not here: it reads `MakerBundle`'s own help
//! files, whose makers are not ported.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Maker/AbstractMaker.php

use php2rs_compatibility_tools::value::Thrown;
use symfony_console::exception::Result as ConsoleResult;
use symfony_console::output::output::OUTPUT_NORMAL;

use super::MakerInterface;
use crate::console_style::ConsoleStyle;
use crate::dependency_builder::{DependencyBuilder, Requirement, Section};

/// Convenient abstract class for makers.
pub trait AbstractMaker: MakerInterface {
    /// `writeSuccessMessage($io)`.
    ///
    /// # Errors
    ///
    /// What writing throws.
    fn write_success_message(&self, io: &mut ConsoleStyle<'_>) -> ConsoleResult<()> {
        io.new_line(1)?;
        for line in [
            " <bg=green;fg=white>          </>",
            " <bg=green;fg=white> Success! </>",
            " <bg=green;fg=white>          </>",
        ] {
            io.writeln_all(&[line], OUTPUT_NORMAL)?;
        }
        io.new_line(1)
    }

    /// `addDependencies([$class => $package], $message)`: the message that
    /// names the missing packages, empty when there are none.
    ///
    /// # Errors
    ///
    /// What an autoloader throws.
    fn add_dependencies(
        &self,
        dependencies: &[(&str, &str)],
        message: Option<&str>,
    ) -> Result<String, Thrown> {
        let mut dependency_builder = DependencyBuilder::new();

        for (class, name) in dependencies {
            dependency_builder.add_class_dependency(
                class,
                name,
                Requirement::Required,
                Section::Require,
            );
        }

        dependency_builder.get_missing_packages_message(self.get_command_name(), message)
    }
}
