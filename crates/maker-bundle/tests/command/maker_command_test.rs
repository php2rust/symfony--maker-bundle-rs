//! `MakerCommandTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/Command/MakerCommandTest.php

use std::sync::Arc;

use maker_bundle::command::MakerCommand;
use maker_bundle::dependency_builder::{Requirement, Section};
use maker_bundle::{
    ConsoleStyle, DependencyBuilder, Generator, InputConfiguration, MakerInterface,
    RuntimeCommandException,
};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_console::command::command::Command;
use symfony_console::exception::Result;
use symfony_console::input::input::Input;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};

use crate::support::{autoload, file_manager, psr4};

/// `$this->createMock(MakerInterface::class)`, whose
/// `configureDependencies()` needs this package for the missing class `Foo`.
struct Maker(Option<&'static str>);

impl MakerInterface for Maker {
    fn get_command_name(&self) -> &'static str {
        ""
    }

    fn configure_command(&self, _: &mut Command, _: &mut InputConfiguration) -> Result<()> {
        Ok(())
    }

    fn configure_dependencies(&self, dependencies: &mut DependencyBuilder, _: &Input) {
        if let Some(package) = self.0 {
            dependencies.add_class_dependency(
                "Foo",
                package,
                Requirement::Required,
                Section::Require,
            );
        }
    }

    fn generate(&self, _: &mut Input, _: &mut ConsoleStyle<'_>, _: &Generator) -> Result<()> {
        Ok(())
    }
}

fn tester(maker: Maker, root_namespace: &str) -> CommandTester {
    autoload(psr4(&[r"App\"]));
    let file_manager = Arc::new(file_manager("/", None));
    let generator = Generator::new(Arc::clone(&file_manager), root_namespace.as_bytes());
    let mut command =
        MakerCommand::command(Arc::new(maker), file_manager, Arc::new(generator)).unwrap();
    // needed because it's normally set by the Application
    command.set_name("make:foo").unwrap();
    CommandTester::new(command)
}

#[test]
fn test_exception_on_missing_dependencies() {
    let error = tester(Maker(Some("foo-package")), "App")
        .execute(PhpArray::new(), ExecuteOptions::default())
        .unwrap_err();

    assert_eq!(error.class(), RuntimeCommandException::CLASS);
    assert!(
        error.message().contains("composer require foo-package"),
        "{error}"
    );
}

#[test]
fn test_exception_on_unknown_root_namespace() {
    let mut tester = tester(Maker(None), "Unknown");
    tester
        .execute(PhpArray::new(), ExecuteOptions::default())
        .unwrap();

    let display = tester.get_display(false).unwrap();
    assert!(
        display.contains("using a namespace other than \"Unknown\""),
        "{display}"
    );
}
