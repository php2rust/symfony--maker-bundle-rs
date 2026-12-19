//! `ComposerAutoloaderFinderTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/Util/ComposerAutoloaderFinderTest.php

use std::path::PathBuf;

use maker_bundle::util::ComposerAutoloaderFinder;
use rstest::rstest;
use symfony_error_handler::engine::autoload::{ClassLoader, spl_autoload_unregister_all};

use crate::support::autoload;

const ROOT_NAMESPACE: &str = r"Fake\It\Till\You\Make\It\";

#[rstest]
#[case::configured_psr_0(Some(r"Fake\It\Till\You\Make\It"), None)]
#[case::configured_psr_4(None, Some(ROOT_NAMESPACE))]
#[case::fallback_default(None, Some(r"Symfony\Bundle\MakerBundle\"))]
fn test_get_class_loader(#[case] psr0: Option<&str>, #[case] psr4: Option<&str>) {
    let mut class_loader = ClassLoader::default();
    if let Some(prefix) = psr0 {
        class_loader.add(prefix, PathBuf::from("/tests"));
    }
    if let Some(prefix) = psr4 {
        class_loader.add_psr4(prefix, PathBuf::from("/tests"));
    }
    autoload(class_loader.clone());

    let found = ComposerAutoloaderFinder::new(ROOT_NAMESPACE.as_bytes())
        .get_class_loader()
        .unwrap();

    assert_eq!(*found, class_loader, "Wrong ClassLoader found");
}

#[test]
fn test_get_class_loader_when_it_is_empty() {
    spl_autoload_unregister_all();

    let error = ComposerAutoloaderFinder::new(ROOT_NAMESPACE.as_bytes())
        .get_class_loader()
        .unwrap_err();

    assert_eq!(error.class, "Exception");
}
