//! `StrTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/StrTest.php

use maker_bundle::Str;
use rstest::rstest;

#[rstest]
#[case("", "", true)]
#[case("GenerateCommand", "", false)]
#[case("GenerateCommand", "Command", true)]
#[case("GenerateCommand", "command", true)]
#[case("Generatecommand", "Command", true)]
#[case("Generatecommand", "command", true)]
#[case("Generate", "command", false)]
#[case("Generate", "Command", false)]
fn test_has_suffix(#[case] value: &str, #[case] suffix: &str, #[case] expected: bool) {
    assert_eq!(
        Str::has_suffix(value.as_bytes(), suffix.as_bytes()),
        expected
    );
}

#[rstest]
#[case("", "", "")]
#[case("GenerateCommand", "", "GenerateCommand")]
#[case("GenerateCommand", "Command", "GenerateCommand")]
#[case("GenerateCommand", "command", "Generatecommand")]
#[case("Generatecommand", "Command", "GenerateCommand")]
#[case("Generatecommand", "command", "Generatecommand")]
#[case("GenerateCommandCommand", "Command", "GenerateCommandCommand")]
#[case("GenerateCommandcommand", "Command", "GenerateCommandCommand")]
#[case("Generate", "command", "Generatecommand")]
#[case("Generate", "Command", "GenerateCommand")]
fn test_add_suffix(#[case] value: &str, #[case] suffix: &str, #[case] expected: &str) {
    assert_eq!(
        Str::add_suffix(value.as_bytes(), suffix.as_bytes()),
        expected
    );
}

#[rstest]
#[case("", "", "")]
#[case("GenerateCommand", "", "GenerateCommand")]
#[case("GenerateCommand", "Command", "Generate")]
#[case("GenerateCommand", "command", "Generate")]
#[case("Generatecommand", "Command", "Generate")]
#[case("Generatecommand", "command", "Generate")]
#[case("GenerateCommandCommand", "Command", "GenerateCommand")]
#[case("GenerateCommandcommand", "Command", "GenerateCommand")]
#[case("Generate", "Command", "Generate")]
fn test_remove_suffix(#[case] value: &str, #[case] suffix: &str, #[case] expected: &str) {
    assert_eq!(
        Str::remove_suffix(value.as_bytes(), suffix.as_bytes()),
        expected
    );
}

#[rstest]
#[case("", "", "")]
#[case("GenerateCommand", "", "GenerateCommand")]
#[case("Generate Command", "", "GenerateCommand")]
#[case("Generate-Command", "", "GenerateCommand")]
#[case("Generate:Command", "", "GenerateCommand")]
#[case("gen-erate:Co-mman-d", "", "GenErateCoMmanD")]
#[case("generate", "Command", "GenerateCommand")]
#[case("app:generate", "Command", "AppGenerateCommand")]
#[case("app:generate:command", "Command", "AppGenerateCommand")]
fn test_as_class_name(#[case] value: &str, #[case] suffix: &str, #[case] expected: &str) {
    assert_eq!(
        Str::as_class_name(value.as_bytes(), suffix.as_bytes()),
        expected
    );
}

#[rstest]
#[case("", "")]
#[case("GenerateCommand", "generate_command")]
#[case("Generate Command", "generate_command")]
#[case("Generate-Command", "generate_command")]
#[case("Generate:Command", "generate_command")]
#[case("gen-erate:Co-mman-d", "gen_erate_co_mman_d")]
#[case("generate", "generate")]
fn test_as_twig_variable(#[case] value: &str, #[case] expected: &str) {
    assert_eq!(Str::as_twig_variable(value.as_bytes()), expected);
}

#[rstest]
#[case("bar", "bars")]
#[case("fooBar", "fooBars")]
#[case("FooBar", "fooBars")]
#[case("FooABar", "fooABars")]
fn test_camel_case_to_plural_camel_case(#[case] value: &str, #[case] expected: &str) {
    assert_eq!(
        Str::singular_camel_case_to_plural_camel_case(value.as_bytes()).unwrap(),
        expected
    );
}

#[rstest]
#[case("bar", "bar")]
#[case("bars", "bar")]
#[case("fooBars", "fooBar")]
#[case("FooBars", "fooBar")]
#[case("FooABars", "fooABar")]
fn test_plural_camel_case_to_singular(#[case] value: &str, #[case] expected: &str) {
    assert_eq!(
        Str::plural_camel_case_to_singular(value.as_bytes()).unwrap(),
        expected
    );
}

#[rstest]
#[case("App\\Entity\\Foo", "App\\Entity")]
#[case("DateTime", "")]
fn test_get_namespace(#[case] value: &str, #[case] expected: &str) {
    assert_eq!(Str::get_namespace(value.as_bytes()), expected);
}

#[rstest]
#[case("foo", "Foo")]
#[case("foo_bar.baz\\pizza", "FooBarBazPizza")]
fn test_as_camel_case(#[case] value: &str, #[case] expected: &str) {
    assert_eq!(Str::as_camel_case(value.as_bytes()), expected);
}

#[rstest]
#[case("App\\Entity\\Foo", "Foo")]
#[case("Foo", "Foo")]
fn test_short_class_name(#[case] value: &str, #[case] expected: &str) {
    assert_eq!(Str::get_short_class_name(value.as_bytes()), expected);
}

#[rstest]
#[case("\\User", "App\\Entity\\User", ["", "App\\Entity"])]
#[case("App\\Entity\\User", "App\\Entity\\Friend\\User", ["", "Friend"])]
#[case("App\\Entity\\User", "Custom\\Entity\\User", ["App\\Entity", "Custom\\Entity"])]
#[case("App\\Entity\\User", "App\\Bundle\\Entity\\User", ["Entity", "Bundle\\Entity"])]
#[case("App\\Entity\\User", "App\\Bundle\\User", ["Entity", "Bundle"])]
#[case("App\\Entity\\User", "Custom\\Bundle\\Friend\\Entity\\User", ["App\\Entity", "Custom\\Bundle\\Friend\\Entity"])]
fn test_human_discriminator_between_two_classes(
    #[case] class_name: &str,
    #[case] class_name_other: &str,
    #[case] expected: [&str; 2],
) {
    assert_eq!(
        Str::get_human_discriminator_between_two_classes(
            class_name.as_bytes(),
            class_name_other.as_bytes(),
        ),
        expected
    );
}

#[rstest]
#[case("fooBar", "Foo Bar")]
#[case("FooBar", "Foo Bar")]
#[case(" FooBar", "Foo Bar")]
#[case(" Foo Bar ", "Foo Bar")]
fn test_as_human_words(#[case] value: &str, #[case] expected: &str) {
    assert_eq!(Str::as_human_words(value.as_bytes()), expected);
}

#[rstest]
#[case("Example", "app_example")]
#[case("AppExample", "app_example")]
#[case("Apple", "app_apple")]
fn test_as_route_name(#[case] value: &str, #[case] expected: &str) {
    assert_eq!(Str::as_route_name(value.as_bytes()), expected);
}
