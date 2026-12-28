//! Port of `Str`: the string functions of the generators.
//!
//! Strings are PHP's: bytes in, [`PhpString`] out.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Str.php

use std::sync::OnceLock;

use doctrine_inflector::{Inflector, InflectorError, InflectorFactory};
use php2rs_compatibility_tools::value::string::{
    WORD_SEPARATORS, lcfirst, str_replace, trim, truthy, ucfirst, ucwords,
};
use php2rs_compatibility_tools::value::{PhpString, Thrown, Value, compare, ops, random};
use symfony_dependency_injection::Container;

/// `final class Str`.
#[derive(Debug, Clone, Copy)]
pub struct Str;

impl Str {
    /// Looks for suffixes in strings in a case-insensitive way.
    #[must_use]
    pub fn has_suffix(value: &[u8], suffix: &[u8]) -> bool {
        let tail = if suffix.is_empty() {
            value // substr($value, -0)
        } else {
            &value[value.len().saturating_sub(suffix.len())..]
        };
        tail.eq_ignore_ascii_case(suffix)
    }

    /// Ensures that the given string ends with the given suffix. If the string
    /// already contains the suffix, it's not added twice. It's case-insensitive
    /// (e.g. value: 'Foocommand' suffix: 'Command' -> result: `'FooCommand'`).
    #[must_use]
    pub fn add_suffix(value: &[u8], suffix: &[u8]) -> PhpString {
        PhpString::from([Self::without_suffix(value, suffix), suffix].concat())
    }

    /// Ensures that the given string doesn't end with the given suffix. If the
    /// string contains the suffix multiple times, only the last one is removed.
    /// It's case-insensitive (e.g. value: 'Foocommand' suffix: 'Command' -> result: 'Foo'.
    #[must_use]
    pub fn remove_suffix(value: &[u8], suffix: &[u8]) -> PhpString {
        PhpString::from(Self::without_suffix(value, suffix))
    }

    fn without_suffix<'a>(value: &'a [u8], suffix: &[u8]) -> &'a [u8] {
        if Self::has_suffix(value, suffix) {
            &value[..value.len().saturating_sub(suffix.len())]
        } else {
            value
        }
    }

    /// Transforms the given string into the format commonly used by PHP classes,
    /// (e.g. `app:do_this-and_that` -> `AppDoThisAndThat`) but it doesn't check
    /// the validity of the class name.
    #[must_use]
    pub fn as_class_name(value: &[u8], suffix: &[u8]) -> PhpString {
        let value: Vec<u8> = trim(value)
            .iter()
            .map(|b| match b {
                b'-' | b'_' | b'.' | b':' => b' ',
                other => *other,
            })
            .collect();
        let value = ucwords(&value, WORD_SEPARATORS);
        let (value, _) = str_replace(b" ", b"", &value);
        Self::add_suffix(&ucfirst(&value), suffix)
    }

    /// Transforms the given string into the format commonly used by Twig variables
    /// (e.g. `BlogPostType` -> `blog_post_type`).
    #[must_use]
    pub fn as_twig_variable(value: &[u8]) -> PhpString {
        let mut variable: Vec<u8> = Vec::with_capacity(value.len() + 4);
        for &byte in trim(value) {
            // preg_replace('/[^a-zA-Z0-9_]/', '_', $value), then
            // preg_replace('/(?<=\\w)([A-Z])/', '_$1', $value)
            let byte = if byte.is_ascii_alphanumeric() {
                byte
            } else {
                b'_'
            };
            if byte.is_ascii_uppercase() && !variable.is_empty() {
                variable.push(b'_');
            }
            variable.push(byte.to_ascii_lowercase());
        }
        // preg_replace('/_{2,}/', '_', $value)
        variable.dedup_by(|a, b| *a == b'_' && *b == b'_');
        PhpString::from(variable)
    }

    /// `asLowerCamelCase()`.
    #[must_use]
    pub fn as_lower_camel_case(str: &[u8]) -> PhpString {
        PhpString::from(lcfirst(&Self::as_camel_case(str)))
    }

    /// `asCamelCase()`.
    #[must_use]
    pub fn as_camel_case(str: &[u8]) -> PhpString {
        let words: Vec<u8> = str
            .iter()
            .map(|b| match b {
                b'_' | b'.' | b'\\' => b' ',
                other => *other,
            })
            .collect();
        PhpString::from(str_replace(b" ", b"", &ucwords(&words, WORD_SEPARATORS)).0)
    }

    /// `asRoutePath()`.
    #[must_use]
    pub fn as_route_path(value: &[u8]) -> PhpString {
        let (path, _) = str_replace(b"_", b"/", &Self::as_twig_variable(value));
        PhpString::from([b"/".as_slice(), &path].concat())
    }

    /// `asRouteName()`.
    #[must_use]
    pub fn as_route_name(value: &[u8]) -> PhpString {
        let route_name = Self::as_twig_variable(value);
        if route_name.starts_with(b"app_") {
            route_name
        } else {
            PhpString::from([b"app_".as_slice(), &route_name].concat())
        }
    }

    /// `asSnakeCase()`.
    #[must_use]
    pub fn as_snake_case(value: &[u8]) -> PhpString {
        Self::as_twig_variable(value)
    }

    /// `asCommand()`.
    #[must_use]
    pub fn as_command(value: &[u8]) -> PhpString {
        PhpString::from(str_replace(b"_", b"-", &Self::as_twig_variable(value)).0)
    }

    /// `asEventMethod()`.
    #[must_use]
    pub fn as_event_method(event_name: &[u8]) -> PhpString {
        PhpString::from([b"on".as_slice(), &Self::as_class_name(event_name, b"")].concat())
    }

    /// `getShortClassName()`.
    #[must_use]
    pub fn get_short_class_name(full_class_name: &[u8]) -> PhpString {
        if !truthy(&Self::get_namespace(full_class_name)) {
            return PhpString::from(full_class_name);
        }
        PhpString::from(
            full_class_name
                .iter()
                .rposition(|b| *b == b'\\')
                .map_or(full_class_name, |position| &full_class_name[position + 1..]),
        )
    }

    /// `getHumanDiscriminatorBetweenTwoClasses()`.
    #[must_use]
    pub fn get_human_discriminator_between_two_classes(
        class_name: &[u8],
        class_name_other: &[u8],
    ) -> [PhpString; 2] {
        let namespace = Self::get_namespace(class_name);
        let namespace_other = Self::get_namespace(class_name_other);
        if !truthy(&namespace) || !truthy(&namespace_other) {
            return [namespace, namespace_other];
        }

        let parts: Vec<&[u8]> = namespace.split(|b| *b == b'\\').collect();
        let parts_other: Vec<&[u8]> = namespace_other.split(|b| *b == b'\\').collect();

        let common = parts
            .iter()
            .zip(&parts_other)
            .take_while(|(part, other)| part == other)
            .count();

        [&parts, &parts_other].map(|parts| {
            let different: Vec<&[u8]> = parts[common..]
                .iter()
                .copied()
                .filter(|part| truthy(part)) // array_filter()
                .collect();
            PhpString::from(different.join(&b'\\'))
        })
    }

    /// `getNamespace()`.
    #[must_use]
    pub fn get_namespace(full_class_name: &[u8]) -> PhpString {
        // strrpos() gives false (0) without a backslash
        let length = full_class_name
            .iter()
            .rposition(|b| *b == b'\\')
            .unwrap_or(0);
        PhpString::from(&full_class_name[..length])
    }

    /// `asFilePath()`.
    #[must_use]
    pub fn as_file_path(value: &[u8]) -> PhpString {
        let value = Container::underscore(&String::from_utf8_lossy(trim(value)));
        PhpString::from(value.replace('\\', "/"))
    }

    /// `singularCamelCaseToPluralCamelCase()`.
    ///
    /// # Errors
    ///
    /// What making the inflector throws.
    pub fn singular_camel_case_to_plural_camel_case(
        camel_case: &[u8],
    ) -> Result<PhpString, Thrown> {
        Self::inflect_last_word(camel_case, Inflector::pluralize)
    }

    /// `pluralCamelCaseToSingular()`.
    ///
    /// # Errors
    ///
    /// What making the inflector throws.
    pub fn plural_camel_case_to_singular(camel_case: &[u8]) -> Result<PhpString, Thrown> {
        Self::inflect_last_word(camel_case, Inflector::singularize)
    }

    fn inflect_last_word(
        camel_case: &[u8],
        inflect: impl Fn(&Inflector, &[u8]) -> PhpString,
    ) -> Result<PhpString, Thrown> {
        let snake = Self::as_snake_case(camel_case);
        let start = snake
            .iter()
            .rposition(|b| *b == b'_')
            .map_or(0, |position| position + 1);
        let word = inflect(Self::get_inflector()?, &snake[start..]);
        Ok(Self::as_lower_camel_case(
            &[&snake[..start], &word].concat(),
        ))
    }

    /// `getRandomTerm()`.
    #[must_use]
    pub fn get_random_term() -> PhpString {
        const ADJECTIVES: [&str; 9] = [
            "tiny",
            "delicious",
            "gentle",
            "agreeable",
            "brave",
            "orange",
            "grumpy",
            "fierce",
            "victorious",
        ];
        const NOUNS: [&str; 7] = [
            "elephant", "pizza", "popsicle", "chef", "puppy", "gnome", "kangaroo",
        ];

        PhpString::from(format!("{} {}", pick(&ADJECTIVES), pick(&NOUNS)))
    }

    /// Checks if the given name is a valid PHP variable name.
    ///
    /// See <http://php.net/manual/en/language.variables.basics.php>.
    #[must_use]
    pub fn is_valid_php_variable_name(name: &[u8]) -> bool {
        is_php_label(name)
    }

    /// `areClassesAlphabetical()`.
    #[must_use]
    pub fn are_classes_alphabetical(class1: &[u8], class2: &[u8]) -> bool {
        let [first, second] = [class1, class2].map(|class| Value::from(PhpString::from(class)));
        // sort(), then `==` of the first elements
        ops::compare(&first, &second).is_le() || compare::loose_equals(&first, &second)
    }

    /// `asHumanWords()`.
    #[must_use]
    pub fn as_human_words(variable_name: &[u8]) -> PhpString {
        // implode(' ', preg_split('/(?=[A-Z])/', $variableName))
        let mut words: Vec<u8> = Vec::with_capacity(variable_name.len() + 4);
        for &byte in variable_name {
            if byte.is_ascii_uppercase() && !words.is_empty() {
                words.push(b' ');
            }
            words.push(byte);
        }
        PhpString::from(str_replace(b"  ", b" ", &ucfirst(trim(&words))).0)
    }

    fn get_inflector() -> Result<&'static Inflector, Thrown> {
        static INFLECTOR: OnceLock<Result<Inflector, Thrown>> = OnceLock::new();
        INFLECTOR
            .get_or_init(|| {
                InflectorFactory::create()
                    .and_then(|factory| factory.build())
                    .map_err(|error| match error {
                        InflectorError::Thrown(thrown) => thrown,
                        unsupported @ InflectorError::Unsupported(_) => {
                            Thrown::new("LogicException", unsupported.to_string(), 0)
                        }
                    })
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}

/// `$array[array_rand($array)]`.
fn pick(words: &[&'static str]) -> &'static str {
    let last = i64::try_from(words.len()).unwrap_or(i64::MAX) - 1;
    random::mt_rand_range(0, last)
        .ok()
        .and_then(|key| words.get(usize::try_from(key).ok()?))
        .copied()
        .unwrap_or_default()
}

/// `preg_match('/^[a-zA-Z_\x7f-\xff][a-zA-Z0-9_\x7f-\xff]*$/', $string)`:
/// `$` also matches before a newline at the end.
pub(crate) fn is_php_label(string: &[u8]) -> bool {
    let string = string.strip_suffix(b"\n").unwrap_or(string);
    let letter = |b: &u8| b.is_ascii_alphabetic() || *b == b'_' || *b >= 0x7f;
    string.split_first().is_some_and(|(first, rest)| {
        letter(first) && rest.iter().all(|b| letter(b) || b.is_ascii_digit())
    })
}

/// `rtrim($string, $byte)`.
pub(crate) fn rtrim(string: &[u8], byte: u8) -> &[u8] {
    let end = string.iter().rposition(|b| *b != byte).map_or(0, |i| i + 1);
    &string[..end]
}

/// `ltrim($string, $byte)`.
pub(crate) fn ltrim(string: &[u8], byte: u8) -> &[u8] {
    let start = string.iter().position(|b| *b != byte);
    &string[start.unwrap_or(string.len())..]
}

/// `trim($string, $byte)`.
pub(crate) fn trim_byte(string: &[u8], byte: u8) -> &[u8] {
    ltrim(rtrim(string, byte), byte)
}
