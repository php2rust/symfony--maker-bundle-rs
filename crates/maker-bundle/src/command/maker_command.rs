//! Port of `MakerCommand`: the command of every maker.
//!
//! PHP makes one `ConsoleStyle` in `initialize()` and keeps it. A Rust
//! style borrows the input and the output, so each step makes its own,
//! over a copy of the input (the maker changes the input it is given),
//! and tells it what the last one wrote ([`MakerCommand::with_style`]).
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Command/MakerCommand.php

#![expect(
    clippy::disallowed_types,
    reason = "the maker, the file manager and the generator are services (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};
use symfony_console::application::ApplicationHandle;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;
use symfony_console::question::question::Question;

use crate::console_style::ConsoleStyle;
use crate::dependency_builder::DependencyBuilder;
use crate::exception::RuntimeCommandException;
use crate::file_manager::FileManager;
use crate::generator::Generator;
use crate::input_configuration::InputConfiguration;
use crate::maker::MakerInterface;
use crate::validator::Validator;

/// `final class MakerCommand extends Command` (`@internal`).
///
/// Used as the Command class for the makers.
pub struct MakerCommand {
    maker: Arc<dyn MakerInterface>,
    file_manager: Arc<FileManager>,
    generator: Arc<Generator>,
    input_config: InputConfiguration,
    /// What the style of the step before wrote last.
    last_written: Vec<u8>,
    check_dependencies: bool,
}

impl fmt::Debug for MakerCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MakerCommand")
            .field("input_config", &self.input_config)
            .field("check_dependencies", &self.check_dependencies)
            .finish_non_exhaustive()
    }
}

impl MakerCommand {
    /// `MakerCommand::class`.
    pub const CLASS: &'static str = "Symfony\\Bundle\\MakerBundle\\Command\\MakerCommand";

    /// `new MakerCommand($maker, $fileManager, $generator)`.
    ///
    /// # Errors
    ///
    /// What the maker's `configureCommand()` throws.
    pub fn command(
        maker: Arc<dyn MakerInterface>,
        file_manager: Arc<FileManager>,
        generator: Arc<Generator>,
    ) -> Result<Command> {
        Command::with_handler(
            Self {
                maker,
                file_manager,
                generator,
                input_config: InputConfiguration::new(),
                last_written: Vec::new(),
                check_dependencies: true,
            },
            None,
        )
    }

    /// `setCheckDependencies($checkDeps)`.
    ///
    /// `@internal` Used for testing commands.
    pub const fn set_check_dependencies(&mut self, check_dependencies: bool) {
        self.check_dependencies = check_dependencies;
    }

    /// Runs `step` with `$this->io`: a style that goes on where the last
    /// one ended.
    fn with_style(
        &mut self,
        input: &mut Input,
        output: &mut dyn OutputInterface,
        step: impl FnOnce(&Self, &mut Input, &mut ConsoleStyle<'_>) -> Result<()>,
    ) -> Result<()> {
        let asked = input.clone();
        let mut io = ConsoleStyle::new(&asked, output)?;
        io.set_last_written(&self.last_written);

        let result = step(self, input, &mut io);

        self.last_written = io.last_written();
        // a question that ran out of input turned interaction off
        input.set_interactive(asked.is_interactive());
        result
    }

    fn ask_arguments(
        &self,
        command: &Command,
        input: &mut Input,
        io: &mut ConsoleStyle<'_>,
    ) -> Result<()> {
        for argument in command.get_definition().get_arguments() {
            let name = argument.get_name();
            if input.get_argument(name)?.is_truthy() {
                continue;
            }

            if self
                .input_config
                .get_non_interactive_arguments()
                .iter()
                .any(|non_interactive| non_interactive == name)
            {
                continue;
            }

            let mut question =
                Question::new(argument.get_description(), argument.get_default().clone());
            question.set_validator(Some(Arc::new(not_blank)));
            let value = io.ask_question(&question)?;
            input.set_argument(name, value)?;
        }
        Ok(())
    }
}

impl CommandHandler for MakerCommand {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        self.maker
            .configure_command(command, &mut self.input_config)
    }

    fn initialize(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<()> {
        let name = command.get_name().unwrap_or_default();

        self.last_written.clear();
        self.with_style(input, output, |_, input, io| {
            if input.is_interactive() {
                return Ok(());
            }
            io.warning(&[&format!(
                "\"{name}\" is not meant to be run in non-interactive mode."
            )])
        })?;

        if self.check_dependencies {
            let mut dependencies = DependencyBuilder::new();
            self.maker.configure_dependencies(&mut dependencies, input);

            let missing = dependencies
                .get_missing_packages_message(name, None)
                .map_err(ConsoleError::Thrown)?;
            if !missing.is_empty() {
                return Err(ConsoleError::Thrown(RuntimeCommandException::thrown(
                    missing,
                )));
            }
        }
        Ok(())
    }

    fn interact(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<()> {
        self.with_style(input, output, |this, input, io| {
            let root_namespace = this.generator.get_root_namespace();
            if !this
                .file_manager
                .is_namespace_configured_to_autoload(root_namespace)
                .map_err(ConsoleError::Thrown)?
            {
                io.note(&[
                    &format!(
                        "It looks like your app may be using a namespace other than \"{root_namespace}\"."
                    ),
                    "To configure this and make your life easier, see: https://symfony.com/doc/current/bundles/SymfonyMakerBundle/index.html#configuration",
                ])?;
            }

            this.ask_arguments(command, input, io)?;

            this.maker.interact(input, io, command)
        })
    }

    fn overrides_execute(&self) -> bool {
        true
    }

    fn execute(
        &mut self,
        _command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        self.with_style(input, output, |this, input, io| {
            this.maker.generate(input, io, &this.generator)
        })?;

        // sanity check for custom makers
        if self.generator.has_pending_operations() {
            return Err(ConsoleError::Thrown(Thrown::new(
                "LogicException",
                "Make sure to call the writeChanges() method on the generator.",
                0,
            )));
        }

        Ok(0)
    }

    /// `setApplication($application)`: the maker's, after the command's.
    fn set_application(&mut self, application: Option<&ApplicationHandle>) {
        if let (Some(maker), Some(application)) = (self.maker.application_aware(), application) {
            maker.set_application(application);
        }
    }
}

/// `Validator::notBlank(...)`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "a question's validator takes the answer by value"
)]
fn not_blank(value: Value) -> Result<Value> {
    let answer = value.to_php_string();
    Validator::not_blank(answer.as_deref())
        .map(Value::from)
        .map_err(ConsoleError::Thrown)
}
