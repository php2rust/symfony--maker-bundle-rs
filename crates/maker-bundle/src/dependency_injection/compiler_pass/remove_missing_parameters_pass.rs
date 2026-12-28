//! Port of `RemoveMissingParametersPass`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/DependencyInjection/CompilerPass/RemoveMissingParametersPass.php

use php2rs_compatibility_tools::value::Value;
use symfony_dependency_injection::compiler::CompilerPassInterface;
use symfony_dependency_injection::{ContainerBuilder, Result};

/// Removes injected parameter arguments if they don't exist in this app.
#[derive(Debug, Clone, Copy, Default)]
pub struct RemoveMissingParametersPass;

impl CompilerPassInterface for RemoveMissingParametersPass {
    fn class(&self) -> &'static str {
        "Symfony\\Bundle\\MakerBundle\\DependencyInjection\\CompilerPass\\RemoveMissingParametersPass"
    }

    fn process(&mut self, container: &mut ContainerBuilder) -> Result<()> {
        if !container.has_parameter("twig.default_path") {
            container
                .get_definition("maker.file_manager")?
                .replace_argument(4, Value::Null)?;
        }
        Ok(())
    }
}
