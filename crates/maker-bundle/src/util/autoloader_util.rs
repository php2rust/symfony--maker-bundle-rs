//! Port of `AutoloaderUtil`: where the file of a new class goes, by
//! Composer's prefixes.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Util/AutoloaderUtil.php

#![expect(
    clippy::disallowed_types,
    reason = "the finder is a service (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php_value::{PhpString, Thrown, path};
use symfony_error_handler::engine::autoload::ClassLoader;

use super::ComposerAutoloaderFinder;
use crate::string::trim_byte;

/// `class AutoloaderUtil`.
#[derive(Debug)]
pub struct AutoloaderUtil {
    autoloader_finder: Arc<ComposerAutoloaderFinder>,
}

impl AutoloaderUtil {
    /// `AutoloaderUtil::class`.
    pub const CLASS: &'static str = "Symfony\\Bundle\\MakerBundle\\Util\\AutoloaderUtil";

    /// `new AutoloaderUtil($autoloaderFinder)`.
    #[must_use]
    pub const fn new(autoloader_finder: Arc<ComposerAutoloaderFinder>) -> Self {
        Self { autoloader_finder }
    }

    /// Returns the relative path to where a new class should live.
    ///
    /// # Errors
    ///
    /// When no class loader is found.
    pub fn get_path_for_future_class(
        &self,
        class_name: &[u8],
    ) -> Result<Option<PhpString>, Thrown> {
        let class_loader = self.get_class_loader()?;
        // lookup is obviously modeled off of Composer's autoload logic
        let psr4 = class_loader
            .get_prefixes_psr4()
            .iter()
            .find_map(|(prefix, paths)| {
                Some((paths.first()?, class_name.strip_prefix(prefix.as_bytes())?))
            });
        let found = psr4.or_else(|| {
            class_loader
                .get_prefixes()
                .iter()
                .filter(|(prefix, _)| class_name.starts_with(prefix.as_bytes()))
                .find_map(|(_, paths)| paths.first())
                .or_else(|| class_loader.get_fallback_dirs_psr4().first())
                .or_else(|| class_loader.get_fallback_dirs().first())
                .map(|directory| (directory, class_name))
        });

        Ok(found.map(|(directory, class)| {
            let mut file = path::from_path(directory);
            file.push(b'/');
            file.extend(class.iter().map(|b| if *b == b'\\' { b'/' } else { *b }));
            file.extend_from_slice(b".php");
            PhpString::from(file)
        }))
    }

    /// `getNamespacePrefixForClass()`.
    ///
    /// # Errors
    ///
    /// When no class loader is found.
    pub fn get_namespace_prefix_for_class(&self, class_name: &[u8]) -> Result<PhpString, Thrown> {
        Ok(self
            .get_class_loader()?
            .get_prefixes_psr4()
            .iter()
            .find(|(prefix, _)| class_name.starts_with(prefix.as_bytes()))
            .map(|(prefix, _)| PhpString::from(prefix.as_str()))
            .unwrap_or_default())
    }

    /// Returns if the namespace is configured by composer autoloader.
    ///
    /// # Errors
    ///
    /// When no class loader is found.
    pub fn is_namespace_configured_to_autoload(&self, namespace: &[u8]) -> Result<bool, Thrown> {
        let namespace = [trim_byte(namespace, b'\\'), b"\\"].concat();
        let class_loader = self.get_class_loader()?;
        Ok(class_loader
            .get_prefixes_psr4()
            .iter()
            .chain(class_loader.get_prefixes())
            .any(|(prefix, _)| namespace.starts_with(prefix.as_bytes())))
    }

    fn get_class_loader(&self) -> Result<Arc<ClassLoader>, Thrown> {
        self.autoloader_finder.get_class_loader()
    }
}
