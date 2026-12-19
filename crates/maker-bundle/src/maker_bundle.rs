//! Port of `MakerBundle`: the `maker` configuration, the services and the
//! compiler passes.
//!
//! The configuration tree is upstream's. `generate_final_classes` and
//! `generate_final_entities` have no effect: the services they configure
//! are not ported, nor are `MakeDecoratorPass` and
//! `SetDoctrineAnnotatedPrefixesPass`, which serve `make:decorator` and
//! `make:entity`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/MakerBundle.php

#![expect(
    clippy::disallowed_types,
    reason = "the container shares its class registry (Arc)"
)]

use std::result::Result as ConfigResult;
use std::sync::Arc;

use php_value::{Key, PhpArray, PhpString, Value};
use symfony_config::Error as ConfigError;
use symfony_config::definition::{Class, ConfigurableInterface, DefinitionConfigurator};
use symfony_dependency_injection::compiler::{Pass, PassType};
use symfony_dependency_injection::extension::ConfigurableExtensionInterface;
use symfony_dependency_injection::kernel::AbstractBundleSubclass;
use symfony_dependency_injection::loader::configurator::ContainerConfigurator;
use symfony_dependency_injection::loader::{IgnoreErrors, PhpFile, SharedContainer};
use symfony_dependency_injection::{ContainerBuilder, Result};
use symfony_finder::embedded;
use symfony_http_kernel::bundle::AbstractBundle;

use crate::config;
use crate::dependency_injection::compiler_pass::{
    MakeCommandRegistrationPass, RemoveMissingParametersPass,
};
use crate::maker::MAKER_INTERFACE;
use crate::poison::lock;
use crate::services;
use crate::string::trim_byte;
use crate::validator::Validator;

/// The package directory, relative to the embedded vendor directory.
const DIR: &str = "symfony/maker-bundle";

/// The bundle's file, relative to the embedded vendor directory.
const FILE: &str = "symfony/maker-bundle/src/MakerBundle.php";

/// `class MakerBundle extends AbstractBundle`: the subclass's methods;
/// [`Self::bundle`] is `new MakerBundle()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MakerBundle;

impl MakerBundle {
    /// `MakerBundle::class`.
    pub const CLASS: &'static str = "Symfony\\Bundle\\MakerBundle\\MakerBundle";

    /// `new MakerBundle()`.
    #[must_use]
    pub fn bundle() -> AbstractBundle<Self> {
        let dir = embedded::embed(DIR, b"");
        embedded::embed(FILE, b"");
        let _ = config::php_files();
        // AbstractBundle::getPath(): dirname(__FILE__, 2)
        AbstractBundle::new(Self::CLASS, Self).with_path(dir)
    }
}

impl ConfigurableInterface for MakerBundle {
    fn configure(&self, definition: &DefinitionConfigurator) -> ConfigResult<(), ConfigError> {
        let children = definition.root_node().children();
        children
            .scalar_node("root_namespace")?
            .default_value(Value::from("App"))?
            .validate()
            .if_string()
            .then(validate_class_name)
            .end()?
            .end();
        children
            .boolean_node("generate_final_classes")?
            .default_true()?
            .end();
        children
            .boolean_node("generate_final_entities")?
            .default_false()?
            .end();
        Ok(())
    }

    fn file_name(&self) -> Vec<u8> {
        format!("vendor://{FILE}").into_bytes()
    }
}

/// `Validator::validateClassName(...)`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "ExprBuilder::then() gives the value to its closure"
)]
fn validate_class_name(value: Value) -> ConfigResult<Value, ConfigError> {
    let class_name = value.to_php_string().unwrap_or_default();
    Validator::validate_class_name(&class_name, "")
        .map(Value::from)
        .map_err(|e| {
            let class = Class::Other {
                class: e.class.clone(),
                exception: true,
            };
            ConfigError::new(class, e.message.as_bytes())
        })
}

impl ConfigurableExtensionInterface for MakerBundle {
    fn prepend_extension(
        &self,
        _configurator: &ContainerConfigurator,
        _container: &SharedContainer,
    ) -> Result<()> {
        Ok(())
    }

    fn load_extension(
        &self,
        config: &PhpArray,
        configurator: &ContainerConfigurator,
        container: &SharedContainer,
    ) -> Result<()> {
        configurator.import(
            "../config/services.php",
            None,
            IgnoreErrors::Bool(false),
            &Value::Null,
        )?;

        let root_namespace = config
            .get(&Key::from("root_namespace"))
            .and_then(Value::to_php_string)
            .unwrap_or_default();
        let root_namespace = PhpString::from(trim_byte(&root_namespace, b'\\'));

        let services = configurator.services()?;
        services
            .get("maker.autoloader_finder")?
            .arg(0, root_namespace.clone())?;
        services
            .get("maker.generator")?
            .arg(1, root_namespace)?;

        lock(container)
            .register_for_autoconfiguration(MAKER_INTERFACE)
            .add_tag(MakeCommandRegistrationPass::MAKER_TAG, PhpArray::new());
        Ok(())
    }

    fn php_files(&self) -> Vec<(String, PhpFile)> {
        config::php_files()
    }
}

impl AbstractBundleSubclass for MakerBundle {
    fn build(&self, container: &mut ContainerBuilder) -> Result<()> {
        // Rust only: the bundle's classes, as PHP's autoloader finds them
        // once the bundle is installed.
        let mut classes = (*container.class_registry()).clone();
        services::register_classes(&mut classes);
        container.set_class_registry(Arc::new(classes));

        // add a priority so we run before the core command pass
        container.add_compiler_pass(
            Pass::new(MakeCommandRegistrationPass),
            PassType::BeforeOptimization,
            10,
        )?;
        container.add_compiler_pass(
            Pass::new(RemoveMissingParametersPass),
            PassType::BeforeOptimization,
            0,
        )?;
        Ok(())
    }
}
