//! `FileManagerTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/FileManagerTest.php

use std::sync::Arc;
use std::{env, fs, process};

use maker_bundle::util::MakerFileLinkFormatter;
use maker_bundle::{ConsoleStyle, FileManager};
use php2rs_compatibility_tools::value::{PhpArray, path};
use rstest::rstest;
use symfony_console::input::input::Input;
use symfony_console::output::output::BufferedOutput;

use crate::support::{autoloader_util, file_manager, sublime};

#[rstest]
#[case("/home/project", "/some/other/path", "/some/other/path")]
#[case("/home/project", "/home/project/foo/bar", "foo/bar")]
#[case("/home/project", "/home/project//foo/./bar", "foo/bar")]
#[case::relative_dot_path(
    "/home/project",
    "/home/project/foo/bar/../../src/Baz.php",
    "src/Baz.php"
)]
#[case::windows_path(
    r"D:\path\to\project",
    r"D:\path\to\project\vendor\composer/../../src/Controller/TestController.php",
    "src/Controller/TestController.php"
)]
#[case::double_src(
    "/src",
    "/src/vendor/composer/../../src/Command/FooCommand.php",
    "src/Command/FooCommand.php"
)]
fn test_relativize_path(#[case] root: &str, #[case] absolute: &str, #[case] expected: &str) {
    assert_eq!(
        file_manager(root, None)
            .relativize_path(absolute.as_bytes())
            .unwrap(),
        expected
    );
}

#[rstest]
#[case::normal_path_change("/home/project/", "foo/bar", "/home/project/foo/bar")]
#[case::already_absolute_path("/home/project/", "/foo/bar", "/foo/bar")]
#[case::windows_already_absolute_path(r"D:\path\to\project", r"D:\foo\bar", r"D:\foo\bar")]
#[case::windows_already_absolute_path_bis(r"D:\path\to\project", "D:/foo/bar", "D:/foo/bar")]
fn test_absolutize_path(#[case] root: &str, #[case] path: &str, #[case] expected: &str) {
    assert_eq!(
        file_manager(root, None).absolutize_path(path.as_bytes()),
        expected
    );
}

#[rstest]
#[case::not_in_vendor("/home/project/", "/home/project/foo/bar", false)]
#[case::in_vendor("/home/project/", "/home/project/vendor/foo", true)]
#[case::not_in_this_vendor("/home/project/", "/other/path/vendor/foo", false)]
#[case::windows_not_in_vendor(r"D:\path\to\project", r"D:\path\to\project\src\foo", false)]
#[case::windows_in_vendor(r"D:\path\to\project", r"D:\path\to\project\vendor\foo", true)]
fn test_is_path_in_vendor(#[case] root: &str, #[case] path: &str, #[case] expected: bool) {
    assert_eq!(
        file_manager(root, None).is_path_in_vendor(path.as_bytes()),
        expected
    );
}

#[rstest]
#[case::its_a_folder(
    "/home/project/",
    "/home/project/templates",
    "templates/template.html.twig"
)]
fn test_path_for_template(
    #[case] root: &str,
    #[case] twig_default_path: &str,
    #[case] expected: &str,
) {
    assert_eq!(
        file_manager(root, Some(twig_default_path))
            .get_path_for_template(b"template.html.twig")
            .unwrap(),
        expected
    );
}

/// Upstream mocks the file system and the style. Here the file is empty
/// already, so the same message is written to a decorated output.
#[test]
fn test_with_maker_file_link_formatter() {
    let root = env::temp_dir().join(format!("maker-file-manager-{}", process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("myfile"), "").unwrap();
    let root_directory = path::from_path(&root);
    let file_manager = FileManager::new(
        autoloader_util(),
        Arc::new(MakerFileLinkFormatter::new(Some(sublime()))),
        &root_directory,
        None,
    )
    .unwrap();

    let input = Input::array(PhpArray::new(), None).unwrap();
    let mut output = BufferedOutput::new(None, true, None);
    let mut io = ConsoleStyle::new(&input, &mut output).unwrap();
    file_manager
        .dump_file(b"myfile", b"", Some(&mut io))
        .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let directory = String::from_utf8(root_directory).unwrap();
    assert_eq!(
        output.fetch(),
        format!(
            " \x1b[32mno change\x1b[39m: \x1b]8;;subl://open?url=file://{directory}/myfile&line=1\x1b\\myfile\x1b]8;;\x1b\\\n"
        )
    );
}
