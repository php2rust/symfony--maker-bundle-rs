//! `GeneratorTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/GeneratorTest.php

use std::sync::Arc;

use maker_bundle::Generator;
use rstest::rstest;
use symfony_error_handler::engine::classes::{ClassEntry, declare_class};

use crate::support::{autoload, file_manager, psr4};

#[rstest]
#[case::simple_class("foo", r"Controller\", "", r"App\Controller\Foo", "Foo")]
#[case::with_suffix(
    "foo",
    "Controller",
    "Controller",
    r"App\Controller\FooController",
    "FooController"
)]
#[case::custom_class(r"\Foo\Bar\Baz", "Controller", "", r"Foo\Bar\Baz", r"Bar\Baz")]
#[case::custom_class_with_suffix(
    r"\Foo\Bar\Baz",
    "Controller",
    "Controller",
    r"Foo\Bar\Baz",
    r"Bar\Baz"
)]
#[case::enty_fqcn(r"\App\Entity\User", r"Entity\", "", r"App\Entity\User", "User")]
#[case::non_prefixed_fake_fqcn(
    r"App\Entity\User",
    "",
    "",
    r"App\App\Entity\User",
    r"Entity\User"
)]
#[case::real_fqcn_with_suffix(
    r"Symfony\Bundle\MakerBundle\Tests\Generator",
    "Test",
    "Test",
    r"Symfony\Bundle\MakerBundle\Tests\GeneratorTest",
    r"Symfony\Bundle\MakerBundle\Tests\GeneratorTest"
)]
#[case::real_fqcn_without_suffix(
    r"Symfony\Bundle\MakerBundle\Tests\GeneratorTest",
    "",
    "",
    r"Symfony\Bundle\MakerBundle\Tests\GeneratorTest",
    r"Symfony\Bundle\MakerBundle\Tests\GeneratorTest"
)]
fn test_create_class_name_details(
    #[case] name: &str,
    #[case] prefix: &str,
    #[case] suffix: &str,
    #[case] expected_full_class_name: &str,
    #[case] expected_relative_class_name: &str,
) {
    declare_class(ClassEntry::class(
        r"Symfony\Bundle\MakerBundle\Tests\GeneratorTest",
    ));
    // Upstream's mock gives the namespace prefix "Foo" for every class. For
    // the Symfony class, whose name that prefix is not in, a prefix does the
    // same that no backslash follows in the name.
    autoload(psr4(&[r"App\", "Foo", "Symf"]));
    let file_manager = Arc::new(file_manager("/", None));

    let generator = Generator::new(file_manager, br"App\");

    let class_name_details = generator
        .create_class_name_details(name.as_bytes(), prefix.as_bytes(), suffix.as_bytes(), "")
        .unwrap();

    assert_eq!(*class_name_details.get_full_name(), expected_full_class_name);
    assert_eq!(
        class_name_details.get_relative_name(),
        expected_relative_class_name
    );
}
