//! `BundleConfigurationTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/BundleConfigurationTest.php

use std::sync::Arc;

use maker_bundle::MakerBundle;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use symfony_config::definition::Configuration;
use symfony_config::{Class, Error, Processor};

/// `processConfiguration($configs)`.
fn process_configuration(configs: &PhpArray) -> Result<PhpArray, Error> {
    let configuration = Configuration::new(Arc::new(MakerBundle), None, "maker");
    Processor::new().process_configuration(&configuration, configs)
}

/// `$config`'s root namespace, and the options that make final classes and
/// final entities.
fn assert_config(config: &PhpArray, namespace: &str, finals: [bool; 2]) {
    let get = |key: &str| config.get(&Key::from(key)).cloned();
    assert_eq!(get("root_namespace"), Some(Value::from(namespace)));
    assert_eq!(
        ["generate_final_classes", "generate_final_entities"].map(get),
        finals.map(|value| Some(Value::Bool(value)))
    );
}

#[test]
fn test_default_configuration() {
    let config = process_configuration(&PhpArray::new()).unwrap();

    assert_config(&config, "App", [true, false]);
}

#[test]
fn test_all_options_configured() {
    let config = process_configuration(&php_array![
        "maker" => php_array![
            "root_namespace" => "Custom\\Name\\Space",
            "generate_final_classes" => false,
            "generate_final_entities" => true,
        ],
    ])
    .unwrap();

    assert_config(&config, "Custom\\Name\\Space", [false, true]);
}

#[test]
fn test_invalid_root_namespace_with_reserved_keyword() {
    let error = process_configuration(&php_array![
        "maker" => php_array!["root_namespace" => "App\\Class"],
    ])
    .unwrap_err();

    assert_eq!(*error.class(), Class::InvalidConfiguration);
    let message = String::from_utf8_lossy(error.get_message());
    assert!(
        message.contains("\"Class\" is a reserved keyword"),
        "{message}"
    );
}
