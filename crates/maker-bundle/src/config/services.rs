//! Port of symfony/maker-bundle's config/services.php: the services of the
//! ported classes.
//!
//! `maker.generator` gets `null` for the `maker.template_component_generator`
//! service, which only makers that are not ported use.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle config/services.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::Result;
use symfony_dependency_injection::loader::configurator::{ContainerConfigurator, service};

use crate::command::MakerCommand;
use crate::event::ConsoleErrorSubscriber;
use crate::file_manager::FileManager;
use crate::generator::Generator;
use crate::util::{AutoloaderUtil, ComposerAutoloaderFinder, MakerFileLinkFormatter};

/// `return static function (ContainerConfigurator $container) { ... }`.
pub(super) fn configure(container: &ContainerConfigurator) -> Result<()> {
    let services = container.services()?;

    services
        .set(Some("maker.file_manager"), Some(FileManager::CLASS))?
        .args(php_array![
            service("filesystem"),
            service("maker.autoloader_util"),
            service("maker.file_link_formatter"),
            "%kernel.project_dir%",
            "%twig.default_path%",
        ])?;

    services
        .set(
            Some("maker.autoloader_finder"),
            Some(ComposerAutoloaderFinder::CLASS),
        )?
        .args(php_array![""])?;

    services
        .set(Some("maker.autoloader_util"), Some(AutoloaderUtil::CLASS))?
        .args(php_array![service("maker.autoloader_finder")])?;

    services
        .set(
            Some("maker.file_link_formatter"),
            Some(MakerFileLinkFormatter::CLASS),
        )?
        .args(php_array![
            service("debug.file_link_formatter").ignore_on_invalid()
        ])?;

    services
        .set(
            Some("maker.console_error_listener"),
            Some(ConsoleErrorSubscriber::CLASS),
        )?
        .tag("kernel.event_subscriber", PhpArray::new())?;

    services
        .set(
            Some("maker.auto_command.abstract"),
            Some(MakerCommand::CLASS),
        )?
        .r#abstract(true)?
        .args(php_array![
            "",
            service("maker.file_manager"),
            service("maker.generator"),
        ])?;

    services
        .set(Some("maker.generator"), Some(Generator::CLASS))?
        .args(php_array![
            service("maker.file_manager"),
            "",
            Value::Null,
            Value::Null,
        ])?;

    Ok(())
}
