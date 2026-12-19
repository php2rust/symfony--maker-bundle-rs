//! `MakerBundle`'s service files (`config/*.php`): each file is embedded
//! under [`CONFIG_DIR`] (see [`symfony_finder::embedded`]) and its Rust
//! port is what the `PhpFileLoader` that loads it runs.
//!
//! `makers.php`, the bundle's own makers, is not ported.
//!
//! Upstream: none

mod services;

use symfony_dependency_injection::loader::{ConfigCallable, PhpFile};
use symfony_finder::embedded;

/// `vendor/symfony/maker-bundle/config`, relative to the embedded vendor
/// directory.
pub const CONFIG_DIR: &str = "symfony/maker-bundle/config";

/// The service files, embedded, with their Rust ports: each file's URL
/// (`vendor://symfony/maker-bundle/config/<name>.php`) and the port, for
/// `PhpFileLoader::register()`.
#[must_use]
pub fn php_files() -> Vec<(String, PhpFile)> {
    vec![(
        embedded::embed(&format!("{CONFIG_DIR}/services.php"), b""),
        PhpFile::callable(ConfigCallable::new(|arguments| {
            services::configure(&arguments.configurator)
        })),
    )]
}
