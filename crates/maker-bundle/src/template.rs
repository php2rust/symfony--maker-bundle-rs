//! The templates of generated classes.
//!
//! PHP names a template file and includes it with an array of variables.
//! A Rust template is compiled in: an object that has upstream's template
//! name, holds the variables of its maker and renders itself with the ones
//! [`Generator`](crate::Generator) adds. A template whose output must be
//! PHP's byte for byte sets askama's `escape = "none"`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpString, Thrown};

/// The variables `Generator` adds to a template's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateVariables {
    /// `$class_name`: the short name of the generated class.
    pub class_name: PhpString,
    /// `$namespace`.
    pub namespace: PhpString,
    /// `$relative_path`: the file's path in the project.
    pub relative_path: PhpString,
}

/// A template file and the variables its maker passes.
pub trait Template: Send + Sync {
    /// The template name upstream's maker gives (`$templateName`).
    fn name(&self) -> &str;

    /// `parseTemplate($templatePath, $parameters)`: the file's contents.
    ///
    /// # Errors
    ///
    /// What the template's code throws.
    fn render(&self, variables: &TemplateVariables) -> Result<PhpString, Thrown>;
}
