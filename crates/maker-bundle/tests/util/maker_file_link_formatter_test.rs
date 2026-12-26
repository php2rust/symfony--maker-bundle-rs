//! `MakerFileLinkFormatterTest`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle tests/Util/MakerFileLinkFormatterTest.php

use maker_bundle::util::MakerFileLinkFormatter;
use rstest::rstest;
use symfony_error_handler::error_renderer::file_link_formatter::FileLinkFormatter;

use crate::support::sublime;

#[rstest]
#[case::no_formatter(None, "./my/relative/path")]
#[case::with_formatter(
    Some(sublime()),
    "\x1b]8;;subl://open?url=file:///my/absolute/path&line=1\x1b\\./my/relative/path\x1b]8;;\x1b\\"
)]
#[case::formatter_returns_false(
    Some(FileLinkFormatter::from_parts(Vec::new())),
    "./my/relative/path"
)]
fn test_make_linked_path(#[case] formatter: Option<FileLinkFormatter>, #[case] expected: &str) {
    let formatter = MakerFileLinkFormatter::new(formatter);

    assert_eq!(
        formatter.make_linked_path(b"/my/absolute/path", b"./my/relative/path"),
        expected
    );
}
