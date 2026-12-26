//! `DependencyBuilderTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/DependencyBuilderTest.php

use maker_bundle::DependencyBuilder;
use maker_bundle::dependency_builder::Requirement::{self, Optional, Required};
use maker_bundle::dependency_builder::Section::{self, Require, RequireDev};
use rstest::rstest;
use symfony_error_handler::engine::{ClassEntry, ClassKind, declare_class};

fn builder(dependencies: &[(&str, &str, Requirement, Section)]) -> DependencyBuilder {
    let mut builder = DependencyBuilder::new();
    for (class, package, requirement, section) in dependencies {
        builder.add_class_dependency(class, package, *requirement, *section);
    }
    builder
}

fn declare(name: &str, kind: ClassKind) {
    declare_class(ClassEntry {
        kind,
        ..ClassEntry::class(name)
    });
}

#[test]
fn test_get_all_required_dependencies() {
    let builder = builder(&[
        ("Foo", "foo-package", Required, Require),
        ("Bar", "bar-package", Required, Require),
        ("DevStuff", "dev-stuff-package", Required, RequireDev),
        ("DevStuff2", "dev-stuff2-package", Required, RequireDev),
        ("DevStuff3", "dev-stuff2-package", Required, RequireDev),
    ]);

    assert_eq!(
        builder.get_all_required_dependencies(),
        ["foo-package", "bar-package"]
    );
    assert_eq!(
        builder.get_all_required_dev_dependencies(),
        ["dev-stuff-package", "dev-stuff2-package"]
    );
}

#[test]
fn test_get_missing_dependencies() {
    let builder = builder(&[
        ("Foo", "foo-package", Required, Require),
        ("Bar", "bar-package", Optional, Require),
        ("DevStuff", "dev-stuff-package", Required, RequireDev),
        ("DevStuff2", "dev-stuff2-package", Optional, RequireDev),
    ]);

    assert_eq!(
        builder.get_missing_dependencies().unwrap(),
        ["foo-package", "bar-package"]
    );
    assert_eq!(
        builder.get_missing_dev_dependencies().unwrap(),
        ["dev-stuff-package", "dev-stuff2-package"]
    );
}

#[test]
fn test_get_missing_dependencies_no_missing_required() {
    const CLASS: &str = "Symfony\\Bundle\\MakerBundle\\Tests\\DependencyBuilderTest";
    declare(CLASS, ClassKind::Class);
    let builder = builder(&[
        (CLASS, "foo-package", Required, Require),
        ("Bar", "bar-package", Optional, Require),
    ]);

    assert_eq!(
        builder.get_missing_dependencies().unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn test_get_missing_dependencies_based_on_traits_and_interfaces() {
    let builder = builder(&[
        (
            "DummyInterface",
            "dummy-interface-package",
            Required,
            Require,
        ),
        ("DummyTrait", "dummy-trait-package", Required, Require),
    ]);

    assert_eq!(
        builder.get_missing_dependencies().unwrap(),
        ["dummy-interface-package", "dummy-trait-package"]
    );

    declare("DummyInterface", ClassKind::Interface);
    declare("DummyTrait", ClassKind::Trait);

    assert_eq!(
        builder.get_missing_dependencies().unwrap(),
        Vec::<String>::new()
    );
}

#[rstest]
#[case::nothing_missing(&[], &[], "")]
#[case::missing_one_package(
    &["bar-package"],
    &[],
    "Missing package: to use the make:something command, run:\n\ncomposer require bar-package"
)]
#[case::missing_multiple_packages(
    &["bar-package", "other-package"],
    &[],
    "Missing packages: to use the make:something command, run:\n\ncomposer require bar-package other-package"
)]
#[case::missing_dev_packages(
    &[],
    &["bar-package", "other-package"],
    "Missing packages: to use the make:something command, run:\n\ncomposer require bar-package other-package --dev"
)]
fn test_get_missing_packages_message(
    #[case] missing_packages: &[&str],
    #[case] missing_dev_packages: &[&str],
    #[case] expected: &str,
) {
    let mut builder = DependencyBuilder::new();
    for package in missing_packages {
        builder.add_class_dependency("Foo", package, Required, Require);
    }
    for package in missing_dev_packages {
        builder.add_class_dependency("Foo", package, Required, RequireDev);
    }

    assert_eq!(
        builder
            .get_missing_packages_message("make:something", None)
            .unwrap(),
        expected
    );
}
