//! Port of `Validator`: the checks of what a user answers.
//!
//! Ported are the methods that `Generator`, `MakerCommand` and the
//! bundle's configuration call; the others belong to makers that are not
//! ported. `class_exists()` is [`symfony_error_handler::engine`]'s: the
//! classes the application declared, after its autoloaders.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Validator.php

use std::str;

use php2rs_compatibility_tools::value::{PhpString, Thrown};
use symfony_error_handler::engine;
use symfony_error_handler::engine::ClassKind;

use crate::exception::RuntimeCommandException;
use crate::string::{Str, is_php_label, ltrim};

/// The words a class cannot have as its name.
#[rustfmt::skip]
const RESERVED_KEYWORDS: &[&str] = &[
    "__halt_compiler", "abstract", "and", "array",
    "as", "break", "callable", "case", "catch", "class",
    "clone", "const", "continue", "declare", "default", "die", "do",
    "echo", "else", "elseif", "empty", "enddeclare", "endfor",
    "endforeach", "endif", "endswitch", "endwhile", "eval",
    "exit", "extends", "final", "finally", "fn", "for", "foreach", "function",
    "global", "goto", "if", "implements", "include",
    "include_once", "instanceof", "insteadof", "interface", "isset",
    "list", "match", "namespace", "new", "or", "print", "private",
    "protected", "public", "readonly", "require", "require_once", "return",
    "static", "switch", "throw", "trait", "try", "unset",
    "use", "var", "while", "xor", "yield",
    "int", "float", "bool", "string", "true", "false", "null", "void",
    "iterable", "object", "__file__", "__line__", "__dir__", "__function__", "__class__",
    "__method__", "__namespace__", "__trait__", "self", "parent", "collection",
];

/// `final class Validator`.
#[derive(Debug, Clone, Copy)]
pub struct Validator;

impl Validator {
    /// `validateClassName($className, $errorMessage)`: the class name.
    ///
    /// # Errors
    ///
    /// A `RuntimeCommandException` for a name PHP does not accept, with
    /// `error_message` when it is not empty.
    pub fn validate_class_name(
        class_name: &[u8],
        error_message: &str,
    ) -> Result<PhpString, Thrown> {
        // $errorMessage ?: $message
        let error = |message: Vec<u8>| {
            RuntimeCommandException::thrown(if matches!(error_message, "" | "0") {
                message
            } else {
                error_message.as_bytes().to_vec()
            })
        };

        // remove potential opening slash so we don't match on it
        let short_class_name = Str::get_short_class_name(class_name);

        for piece in ltrim(class_name, b'\\').split(|b| *b == b'\\') {
            if str::from_utf8(piece).is_err() {
                return Err(error(
                    [
                        b"\"".as_slice(),
                        piece,
                        b"\" is not a UTF-8-encoded string.",
                    ]
                    .concat(),
                ));
            }

            if !is_php_label(piece) {
                return Err(error(
                    [
                        b"\"".as_slice(),
                        class_name,
                        b"\" is not valid as a PHP class name (it must start with a letter or underscore, followed by any number of letters, numbers, or underscores)",
                    ]
                    .concat(),
                ));
            }

            if RESERVED_KEYWORDS
                .iter()
                .any(|keyword| keyword.as_bytes().eq_ignore_ascii_case(&short_class_name))
            {
                return Err(RuntimeCommandException::thrown(
                    [
                        b"\"".as_slice(),
                        &short_class_name,
                        b"\" is a reserved keyword and thus cannot be used as class name in PHP.",
                    ]
                    .concat(),
                ));
            }
        }

        // return original class name
        Ok(PhpString::from(class_name))
    }

    /// `notBlank($value)`.
    ///
    /// # Errors
    ///
    /// A `RuntimeCommandException` for `null` and an empty string.
    pub fn not_blank(value: Option<&[u8]>) -> Result<PhpString, Thrown> {
        value
            .filter(|value| !value.is_empty())
            .map(PhpString::from)
            .ok_or_else(|| RuntimeCommandException::thrown("This value cannot be blank."))
    }

    /// `classDoesNotExist($className)`.
    ///
    /// # Errors
    ///
    /// A `RuntimeCommandException` when the class exists, or what an
    /// autoloader throws.
    pub fn class_does_not_exist(class_name: &[u8]) -> Result<PhpString, Thrown> {
        Self::not_blank(Some(class_name))?;

        if engine::exists(&String::from_utf8_lossy(class_name), ClassKind::Class)? {
            return Err(RuntimeCommandException::thrown(
                [b"Class \"".as_slice(), class_name, b"\" already exists."].concat(),
            ));
        }

        Ok(PhpString::from(class_name))
    }
}
