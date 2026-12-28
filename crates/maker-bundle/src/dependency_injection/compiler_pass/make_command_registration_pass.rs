//! Port of `MakeCommandRegistrationPass`: a console command for each
//! maker.
//!
//! `$class::getCommandName()` and `$class::getCommandDescription()` are
//! what the class's metadata says they return. The deprecated aliases
//! (`getCommandAliases()`, `getCommandAlias()`) are not read: only
//! `MakerBundle`'s own `make:test` and `make:listener` have them.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/DependencyInjection/CompilerPass/MakeCommandRegistrationPass.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::compiler::CompilerPassInterface;
use symfony_dependency_injection::{
    ContainerBuilder, Definition, Error, ErrorKind, Reference, Result,
};

use crate::command::MakerCommand;
use crate::maker::MAKER_INTERFACE;
use crate::string::Str;

/// `class MakeCommandRegistrationPass implements CompilerPassInterface`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MakeCommandRegistrationPass;

impl MakeCommandRegistrationPass {
    /// `MAKER_TAG`.
    pub const MAKER_TAG: &'static str = "maker.command";
}

impl CompilerPassInterface for MakeCommandRegistrationPass {
    fn class(&self) -> &'static str {
        "Symfony\\Bundle\\MakerBundle\\DependencyInjection\\CompilerPass\\MakeCommandRegistrationPass"
    }

    fn process(&mut self, container: &mut ContainerBuilder) -> Result<()> {
        let ids: Vec<String> = container
            .find_tagged_service_ids(Self::MAKER_TAG, false)?
            .keys()
            .map(str::to_owned)
            .collect();

        for id in ids {
            let definition = container.get_definition(&id)?;
            if definition.is_deprecated() {
                continue;
            }

            let class = definition
                .class()
                .map(|class| {
                    container
                        .get_parameter_bag()
                        .resolve_value(&Value::from(class), &[])
                })
                .transpose()?
                .and_then(|class| class.to_php_string())
                .unwrap_or_default();
            let class = class.to_string_lossy();
            let registry = container.class_registry();
            if !registry.is_a(&class, MAKER_INTERFACE) {
                return Err(Error::invalid_argument(format!(
                    "Service \"{id}\" must implement interface \"{MAKER_INTERFACE}\"."
                )));
            }

            let name = static_result(&registry, &class, "getCommandName")?.ok_or_else(|| {
                Error::new(
                    ErrorKind::Other("Error".to_owned()),
                    format!("Call to undefined method {class}::getCommandName()"),
                )
            })?;

            let mut tag_attributes = PhpArray::new();
            tag_attributes.insert("command", name.clone());
            if let Some(description) = static_result(&registry, &class, "getCommandDescription")? {
                tag_attributes.insert("description", description);
            }

            let command_definition = Definition::child("maker.auto_command.abstract");
            command_definition.set_class(Some(MakerCommand::CLASS));
            command_definition.replace_argument(0, Reference::new(id.as_str()))?;
            command_definition.add_tag("console.command", tag_attributes);

            let name = name.to_php_string().unwrap_or_default();
            container.set_definition(
                &format!("maker.auto_command.{}", Str::as_twig_variable(&name)),
                command_definition,
            )?;
        }
        Ok(())
    }
}

/// `$class::$method()`, or `None` when the class has no such method.
fn static_result(registry: &ClassRegistry, class: &str, method: &str) -> Result<Option<Value>> {
    let Some((_, found)) = registry
        .class(class)
        .and_then(|metadata| registry.find_method(&metadata, method))
    else {
        return Ok(None);
    };
    match (found.implementation, found.returns) {
        (Some(implementation), _) => implementation.call(&PhpArray::new()).map(Some),
        (None, Some(returns)) => Ok(Some(returns)),
        (None, None) => Err(Error::logic(format!(
            "Calling \"{class}::{method}()\" needs PHP code to run, which this build-time port does not do; the class metadata must give its return value."
        ))),
    }
}
