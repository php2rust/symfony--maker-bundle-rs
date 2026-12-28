//! Port of `ComposerAutoloaderFinder`: the Composer autoloader that loads
//! the application's classes.
//!
//! The autoloaders are those of [`symfony_error_handler::engine`]:
//! an application registers a `ClassLoader` with its Composer prefixes
//! there.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Util/ComposerAutoloaderFinder.php

#![expect(
    clippy::disallowed_types,
    reason = "the class loader is the one the autoloader functions share"
)]

use std::sync::{Arc, OnceLock};

use php2rs_compatibility_tools::value::{PhpString, Thrown};
use symfony_error_handler::engine::{Autoloader, ClassLoader, spl_autoload_functions};

use crate::string::rtrim;

/// `class ComposerAutoloaderFinder`.
#[derive(Debug)]
pub struct ComposerAutoloaderFinder {
    psr0: PhpString,
    psr4: PhpString,
    class_loader: OnceLock<Arc<ClassLoader>>,
}

impl ComposerAutoloaderFinder {
    /// `ComposerAutoloaderFinder::class`.
    pub const CLASS: &'static str = "Symfony\\Bundle\\MakerBundle\\Util\\ComposerAutoloaderFinder";

    /// `new ComposerAutoloaderFinder($rootNamespace)`.
    #[must_use]
    pub fn new(root_namespace: &[u8]) -> Self {
        let namespace = rtrim(root_namespace, b'\\');
        Self {
            psr0: PhpString::from(namespace),
            psr4: PhpString::from([namespace, b"\\"].concat()),
            class_loader: OnceLock::new(),
        }
    }

    /// `getClassLoader()`.
    ///
    /// # Errors
    ///
    /// An `\Exception` when no Composer autoloader is registered that loads
    /// the root namespace or `MakerBundle`.
    pub fn get_class_loader(&self) -> Result<Arc<ClassLoader>, Thrown> {
        if let Some(class_loader) = self.class_loader.get() {
            return Ok(Arc::clone(class_loader));
        }
        let found = self.find_composer_class_loader().ok_or_else(|| {
            Thrown::new(
                "Exception",
                [
                    b"Could not find a Composer autoloader that autoloads from '".as_slice(),
                    &self.psr4,
                    b"'",
                ]
                .concat(),
                0,
            )
        })?;
        Ok(Arc::clone(self.class_loader.get_or_init(|| found)))
    }

    fn find_composer_class_loader(&self) -> Option<Arc<ClassLoader>> {
        spl_autoload_functions()
            .iter()
            .filter_map(extract_composer_class_loader)
            .find(|class_loader| self.matches(class_loader))
    }

    /// `locateMatchingClassLoader($classLoader)`: whether it gives one.
    ///
    /// Without a prefix of the root namespace, it is the class loader
    /// where `MakerBundle` is.
    fn matches(&self, class_loader: &ClassLoader) -> bool {
        class_loader.get_prefixes_psr4().iter().any(|(prefix, _)| {
            prefix == "Symfony\\Bundle\\MakerBundle\\" || self.psr4.starts_with(prefix.as_bytes())
        }) || class_loader
            .get_prefixes()
            .iter()
            .any(|(prefix, _)| self.psr0.starts_with(prefix.as_bytes()))
    }
}

fn extract_composer_class_loader(autoloader: &Autoloader) -> Option<Arc<ClassLoader>> {
    match autoloader {
        Autoloader::Composer(class_loader) => Some(Arc::clone(class_loader)),
        Autoloader::Debug(debug) => match debug.get_class_loader() {
            Autoloader::Composer(class_loader) => Some(Arc::clone(class_loader)),
            _ => None,
        },
        _ => None,
    }
}
