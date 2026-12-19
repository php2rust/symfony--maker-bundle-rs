//! `ValidatorTest`: the tests of the ported methods.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/ValidatorTest.php

use maker_bundle::{RuntimeCommandException, Validator};

#[test]
fn test_validate_class_name() {
    for class_name in [r"\App\Service\Foo", "Foo"] {
        assert_eq!(
            Validator::validate_class_name(class_name.as_bytes(), "").unwrap(),
            class_name
        );
    }
}

#[test]
fn test_invalid_class_name() {
    let error = Validator::validate_class_name(br"App\Entity\Class", "").unwrap_err();

    assert_eq!(error.class, RuntimeCommandException::CLASS);
    assert_eq!(
        error.message,
        "\"Class\" is a reserved keyword and thus cannot be used as class name in PHP."
    );
}

#[test]
fn test_invalid_encoding_in_class_name() {
    // mb_convert_encoding('ŚController', 'ISO-8859-2', 'UTF-8')
    let error = Validator::validate_class_name(b"\xa6Controller", "").unwrap_err();

    assert_eq!(error.class, RuntimeCommandException::CLASS);
    assert_eq!(
        error.message.as_bytes(),
        b"\"\xa6Controller\" is not a UTF-8-encoded string."
    );
}
