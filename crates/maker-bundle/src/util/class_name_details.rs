//! Port of `ClassNameDetails`: the forms of a generated class's name.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Util/ClassNameDetails.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_compatibility_tools::value::string::str_replace;

use crate::string::{Str, trim_byte};

/// `final class ClassNameDetails`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassNameDetails {
    full_class_name: PhpString,
    namespace_prefix: PhpString,
    suffix: PhpString,
}

impl ClassNameDetails {
    /// `new ClassNameDetails($fullClassName, $namespacePrefix, $suffix)`.
    #[must_use]
    pub fn new(full_class_name: &[u8], namespace_prefix: &[u8], suffix: &[u8]) -> Self {
        Self {
            full_class_name: PhpString::from(full_class_name),
            namespace_prefix: PhpString::from(trim_byte(namespace_prefix, b'\\')),
            suffix: PhpString::from(suffix),
        }
    }

    /// `getFullName()`.
    #[must_use]
    pub const fn get_full_name(&self) -> &PhpString {
        &self.full_class_name
    }

    /// `getShortName()`.
    #[must_use]
    pub fn get_short_name(&self) -> PhpString {
        Str::get_short_class_name(&self.full_class_name)
    }

    /// Returns the original class name the user entered (after
    /// being cleaned up).
    ///
    /// For example, assuming the namespace is `App\Entity`:
    /// `App\Entity\Admin\User` => `Admin\User`.
    #[must_use]
    pub fn get_relative_name(&self) -> PhpString {
        let prefix = [self.namespace_prefix.as_bytes(), b"\\"].concat();
        PhpString::from(str_replace(&prefix, b"", &self.full_class_name).0)
    }

    /// `getRelativeNameWithoutSuffix()`.
    #[must_use]
    pub fn get_relative_name_without_suffix(&self) -> PhpString {
        Str::remove_suffix(&self.get_relative_name(), &self.suffix)
    }
}
