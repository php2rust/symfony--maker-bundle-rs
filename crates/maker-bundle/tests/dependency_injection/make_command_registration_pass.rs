//! `MakeCommandRegistrationPass`: the command's definition, and the class
//! that is no maker. Upstream has no test of the pass.
//!
//! Upstream: none

use std::sync::Arc;

use maker_bundle::command::MakerCommand;
use maker_bundle::dependency_injection::compiler_pass::MakeCommandRegistrationPass;
use maker_bundle::maker::MAKER_INTERFACE;
use maker_bundle::services::{register_classes, with_command};
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_dependency_injection::compiler::CompilerPassInterface;
use symfony_dependency_injection::{ContainerBuilder, Definition, Result};

fn process(interfaces: &[&str]) -> Result<ContainerBuilder> {
    let mut classes = ClassRegistry::new();
    register_classes(&mut classes);
    classes.add_class(with_command(
        ClassMetadata::class(r"App\Maker").with_interfaces(interfaces),
        "make:my-thing",
        "Makes a thing",
    ));
    let mut container = ContainerBuilder::new();
    container.set_class_registry(Arc::new(classes));
    container
        .set_definition(
            "app.maker",
            Definition::new(Some(r"App\Maker"), PhpArray::new()),
        )?
        .add_tag(MakeCommandRegistrationPass::MAKER_TAG, PhpArray::new());

    MakeCommandRegistrationPass.process(&mut container)?;
    Ok(container)
}

#[test]
fn registers_a_command_for_a_maker() {
    let container = process(&[MAKER_INTERFACE]).unwrap();

    let definition = container
        .get_definition("maker.auto_command.make_my_thing")
        .unwrap();
    assert_eq!(
        definition.parent().as_deref(),
        Some("maker.auto_command.abstract")
    );
    assert_eq!(definition.class().as_deref(), Some(MakerCommand::CLASS));
    assert_eq!(
        definition.tag("console.command"),
        php_array![php_array!["command" => "make:my-thing", "description" => "Makes a thing"]]
    );
}

#[test]
fn refuses_a_class_that_is_no_maker() {
    let error = process(&[]).err().unwrap();

    assert_eq!(
        error.message(),
        r#"Service "app.maker" must implement interface "Symfony\Bundle\MakerBundle\MakerInterface"."#
    );
}
