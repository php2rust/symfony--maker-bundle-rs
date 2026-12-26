//! `AutoloaderUtilTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/Util/AutoloaderUtilTest.php

use std::path::PathBuf;

use symfony_error_handler::engine::ClassLoader;

use crate::support::{autoload, autoloader_util};

/// `createComposerAutoloaderFinder()`: the class loader its mock gives.
fn set_up() {
    let mut class_loader = ClassLoader::default();
    for (prefix, path) in [
        (r"Also\In\Src\", "/project/src/SubDir"),
        (r"App\", "/project/src"),
        (r"Other\Namespace\", "/project/lib"),
        ("", "/project/fallback_dir"),
    ] {
        class_loader.add_psr4(prefix, PathBuf::from(path));
    }
    class_loader.add(r"Psr0\Package", PathBuf::from("/project/lib/other"));
    autoload(class_loader);
}

#[test]
fn test_get_path_for_future_class() {
    set_up();
    let autoloader_util = autoloader_util();

    for (class_name, expected_path) in [
        (r"App\Foo", "src/Foo.php"),
        (r"App\Entity\Product", "src/Entity/Product.php"),
        (r"Totally\Weird", "fallback_dir/Totally/Weird.php"),
        (
            r"Also\In\Src\Some\OtherClass",
            "src/SubDir/Some/OtherClass.php",
        ),
        (r"Other\Namespace\Admin\Foo", "lib/Admin/Foo.php"),
        (
            r"Psr0\Package\Admin\Bar",
            "lib/other/Psr0/Package/Admin/Bar.php",
        ),
        (
            r"App\Controller\App\MyController",
            "src/Controller/App/MyController.php",
        ),
    ] {
        let path = autoloader_util
            .get_path_for_future_class(class_name.as_bytes())
            .unwrap()
            .unwrap();
        assert_eq!(
            path,
            format!("/project/{expected_path}").as_str(),
            "class \"{class_name}\" should have been in path \"{expected_path}\""
        );
    }
}

#[test]
fn test_is_namespace_configured_to_autoload() {
    set_up();
    let autoloader_util = autoloader_util();

    for (namespace, expected) in [
        ("App", true),
        (r"App\", true),
        (r"\App", true),
        (r"\App\", true),
        (r"App\Entity", true),
        (r"Also\In\Src\Some", true),
        (r"Other\Namespace\Admin", true),
        (r"Psr0\Package", true),
        (r"Psr0\Package\Some", true),
        ("Unknown", false),
    ] {
        assert_eq!(
            autoloader_util
                .is_namespace_configured_to_autoload(namespace.as_bytes())
                .unwrap(),
            expected,
            "namespace \"{namespace}\""
        );
    }
}
