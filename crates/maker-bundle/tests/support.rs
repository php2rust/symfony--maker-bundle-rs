//! What PHPUnit's mocks stand for: the services over an autoloader of the
//! test. The autoloaders are a thread's own.
//!
//! Upstream: none

use std::path::PathBuf;
use std::sync::Arc;

use maker_bundle::FileManager;
use maker_bundle::util::{AutoloaderUtil, ComposerAutoloaderFinder, MakerFileLinkFormatter};
use symfony_error_handler::engine::autoload::{
    Autoloader, ClassLoader, spl_autoload_register, spl_autoload_unregister_all,
};
use symfony_error_handler::error_renderer::file_link_formatter::FileLinkFormatter;

/// Makes `class_loader` the only autoloader.
pub fn autoload(class_loader: ClassLoader) {
    spl_autoload_unregister_all();
    spl_autoload_register(Autoloader::Composer(Arc::new(class_loader)));
}

/// A class loader with these PSR-4 prefixes.
pub fn psr4(prefixes: &[&str]) -> ClassLoader {
    let mut class_loader = ClassLoader::default();
    for prefix in prefixes {
        class_loader.add_psr4(prefix, PathBuf::from("/src"));
    }
    class_loader
}

/// An `AutoloaderUtil` that finds the class loader of `App\`.
pub fn autoloader_util() -> Arc<AutoloaderUtil> {
    Arc::new(AutoloaderUtil::new(Arc::new(ComposerAutoloaderFinder::new(
        b"App\\",
    ))))
}

pub fn file_manager(root_directory: &str, twig_default_path: Option<&str>) -> FileManager {
    FileManager::new(
        autoloader_util(),
        Arc::new(MakerFileLinkFormatter::new(None)),
        root_directory.as_bytes(),
        twig_default_path.map(str::as_bytes),
    )
    .unwrap()
}

/// `sprintf('subl://open?url=file://%s&line=%d', $path, $line)`.
pub fn sublime() -> FileLinkFormatter {
    FileLinkFormatter::new(Some(b"subl://open?url=file://%f&line=%l"))
}
