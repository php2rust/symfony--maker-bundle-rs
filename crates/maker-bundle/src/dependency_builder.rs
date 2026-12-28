//! Port of `DependencyBuilder`: the packages a maker needs, and the
//! message that names the missing ones.
//!
//! `class_exists()` is [`symfony_error_handler::engine`]'s: an application
//! declares there the classes of the packages it has. `requirePHP71()` is
//! not here (deprecated, and it does nothing).
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/DependencyBuilder.php

use php2rs_compatibility_tools::value::Thrown;
use symfony_error_handler::engine;
use symfony_error_handler::engine::ClassKind;

/// `$required`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Requirement {
    /// The package is reported when its class is missing.
    #[default]
    Required,
    /// The package is reported only with a missing required one.
    Optional,
}

/// `$devDependency`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Section {
    /// `composer require`.
    #[default]
    Require,
    /// `composer require --dev`.
    RequireDev,
}

#[derive(Debug, Clone)]
struct Dependency {
    class: String,
    name: String,
    requirement: Requirement,
}

/// `final class DependencyBuilder`.
#[derive(Debug, Clone, Default)]
pub struct DependencyBuilder {
    dependencies: Vec<Dependency>,
    dev_dependencies: Vec<Dependency>,
}

impl DependencyBuilder {
    /// `new DependencyBuilder()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a dependency that will be reported if the given class is missing.
    ///
    /// If the dependency is *optional*, then it will only be reported to
    /// the user if other required dependencies are missing. An example
    /// is the "validator" when trying to work with forms.
    pub fn add_class_dependency(
        &mut self,
        class: &str,
        package: &str,
        requirement: Requirement,
        section: Section,
    ) {
        let dependencies = match section {
            Section::Require => &mut self.dependencies,
            Section::RequireDev => &mut self.dev_dependencies,
        };
        dependencies.push(Dependency {
            class: class.to_owned(),
            name: package.to_owned(),
            requirement,
        });
    }

    /// `getMissingDependencies()`.
    ///
    /// # Errors
    ///
    /// What an autoloader throws.
    pub fn get_missing_dependencies(&self) -> Result<Vec<String>, Thrown> {
        calculate_missing_dependencies(&self.dependencies)
    }

    /// `getMissingDevDependencies()`.
    ///
    /// # Errors
    ///
    /// What an autoloader throws.
    pub fn get_missing_dev_dependencies(&self) -> Result<Vec<String>, Thrown> {
        calculate_missing_dependencies(&self.dev_dependencies)
    }

    /// `getAllRequiredDependencies()`.
    #[must_use]
    pub fn get_all_required_dependencies(&self) -> Vec<String> {
        get_required_dependency_names(&self.dependencies)
    }

    /// `getAllRequiredDevDependencies()`.
    #[must_use]
    pub fn get_all_required_dev_dependencies(&self) -> Vec<String> {
        get_required_dependency_names(&self.dev_dependencies)
    }

    /// `getMissingPackagesMessage($commandName, $message)`: empty when
    /// nothing is missing.
    ///
    /// # Errors
    ///
    /// What an autoloader throws.
    pub fn get_missing_packages_message(
        &self,
        command_name: &str,
        message: Option<&str>,
    ) -> Result<String, Thrown> {
        let packages = self.get_missing_dependencies()?;
        let packages_dev = self.get_missing_dev_dependencies()?;

        if packages.is_empty() && packages_dev.is_empty() {
            return Ok(String::new());
        }

        let plural = if packages.len() + packages_dev.len() > 1 {
            "s"
        } else {
            ""
        };
        let reason = message
            .filter(|message| !matches!(*message, "" | "0"))
            .map_or_else(
                || format!("to use the {command_name} command"),
                str::to_owned,
            );
        let mut text = format!("Missing package{plural}: {reason}, run:\n");

        if !packages.is_empty() {
            text.push_str("\ncomposer require ");
            text.push_str(&packages.join(" "));
        }

        if !packages_dev.is_empty() {
            text.push_str("\ncomposer require ");
            text.push_str(&packages_dev.join(" "));
            text.push_str(" --dev");
        }

        Ok(text)
    }
}

fn get_required_dependency_names(dependencies: &[Dependency]) -> Vec<String> {
    array_unique(
        dependencies
            .iter()
            .filter(|dependency| dependency.requirement == Requirement::Required),
    )
}

fn calculate_missing_dependencies(dependencies: &[Dependency]) -> Result<Vec<String>, Thrown> {
    let mut missing = Vec::new();
    for dependency in dependencies {
        if !exists(&dependency.class)? {
            missing.push(dependency);
        }
    }

    let (required, optional): (Vec<&Dependency>, Vec<&Dependency>) = missing
        .into_iter()
        .partition(|dependency| dependency.requirement == Requirement::Required);
    if required.is_empty() {
        return Ok(Vec::new());
    }

    Ok(array_unique(required.into_iter().chain(optional)))
}

/// `class_exists($class) || interface_exists($class) || trait_exists($class)`.
fn exists(class: &str) -> Result<bool, Thrown> {
    for kind in [ClassKind::Class, ClassKind::Interface, ClassKind::Trait] {
        if engine::exists(class, kind)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The names, each once (`array_unique()`).
fn array_unique<'a>(dependencies: impl Iterator<Item = &'a Dependency>) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for dependency in dependencies {
        if !names.contains(&dependency.name) {
            names.push(dependency.name.clone());
        }
    }
    names
}
