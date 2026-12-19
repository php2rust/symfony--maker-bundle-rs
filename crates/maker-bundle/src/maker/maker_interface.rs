//! Port of `MakerInterface`.
//!
//! The container's compiler pass reads the static `getCommandName()` and
//! `getCommandDescription()` from the class's metadata:
//! [`services::with_command`](crate::services::with_command) declares them.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/MakerInterface.php

use symfony_console::command::command::Command;
use symfony_console::exception::Result;
use symfony_console::input::input::Input;

use super::ApplicationAwareMakerInterface;
use crate::console_style::ConsoleStyle;
use crate::dependency_builder::DependencyBuilder;
use crate::generator::Generator;
use crate::input_configuration::InputConfiguration;

/// `MakerInterface::class`.
pub const MAKER_INTERFACE: &str = "Symfony\\Bundle\\MakerBundle\\MakerInterface";

/// Interface that all maker commands must implement.
pub trait MakerInterface: Send + Sync {
    /// Return the command name for your maker (e.g. `make:report`).
    fn get_command_name(&self) -> &'static str;

    /// Configure the command: set description, input arguments, options, etc.
    ///
    /// By default, all arguments will be asked interactively. If you want
    /// to avoid that, use the
    /// [`InputConfiguration::set_argument_as_non_interactive`] method.
    ///
    /// # Errors
    ///
    /// What the command throws for its definition.
    fn configure_command(
        &self,
        command: &mut Command,
        input_config: &mut InputConfiguration,
    ) -> Result<()>;

    /// Configure any library dependencies that your maker requires. The
    /// input is the second argument upstream passes without declaring it.
    fn configure_dependencies(&self, dependencies: &mut DependencyBuilder, input: &Input);

    /// If necessary, you can use this method to interactively ask the user
    /// for input. The default is `AbstractMaker`'s, which does nothing.
    ///
    /// # Errors
    ///
    /// What the maker throws.
    fn interact(
        &self,
        _input: &mut Input,
        _io: &mut ConsoleStyle<'_>,
        _command: &mut Command,
    ) -> Result<()> {
        Ok(())
    }

    /// Called after normal code generation: allows you to do anything.
    ///
    /// # Errors
    ///
    /// What the maker throws.
    fn generate(
        &self,
        input: &mut Input,
        io: &mut ConsoleStyle<'_>,
        generator: &Generator,
    ) -> Result<()>;

    /// `$this instanceof ApplicationAwareMakerInterface`: the maker as one.
    fn application_aware(&self) -> Option<&dyn ApplicationAwareMakerInterface> {
        None
    }
}
