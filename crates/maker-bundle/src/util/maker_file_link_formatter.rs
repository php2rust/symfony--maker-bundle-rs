//! Port of `MakerFileLinkFormatter`: the path of a written file, as a link
//! to the editor.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Util/MakerFileLinkFormatter.php

use std::sync::Mutex;

use php2rs_compatibility_tools::value::env::getenv;
use php2rs_compatibility_tools::value::string::truthy;
use symfony_console::formatter::output_formatter_style::OutputFormatterStyle;
use symfony_error_handler::error_renderer::file_link_formatter::FileLinkFormatter;

use crate::poison::lock;

/// `final class MakerFileLinkFormatter`.
#[derive(Debug, Default)]
pub struct MakerFileLinkFormatter {
    file_link_formatter: Option<Mutex<FileLinkFormatter>>,
}

impl MakerFileLinkFormatter {
    /// `MakerFileLinkFormatter::class`.
    pub const CLASS: &'static str = "Symfony\\Bundle\\MakerBundle\\Util\\MakerFileLinkFormatter";

    /// `new MakerFileLinkFormatter($fileLinkFormatter)`.
    #[must_use]
    pub fn new(file_link_formatter: Option<FileLinkFormatter>) -> Self {
        Self {
            file_link_formatter: file_link_formatter.map(Mutex::new),
        }
    }

    /// `makeLinkedPath($absolutePath, $relativePath)`.
    #[must_use]
    pub fn make_linked_path(&self, absolute_path: &[u8], relative_path: &[u8]) -> String {
        let relative_path = String::from_utf8_lossy(relative_path).into_owned();

        let formatted = self
            .file_link_formatter
            .as_ref()
            .and_then(|formatter| lock(formatter).format(absolute_path, 1))
            .filter(|formatted| truthy(formatted));
        let Some(formatted) = formatted else {
            return relative_path;
        };

        // workaround for difficulties parsing linked file paths in appveyor
        if getenv(b"MAKER_DISABLE_FILE_LINKS").is_some_and(|value| truthy(&value)) {
            return relative_path;
        }

        let mut style = OutputFormatterStyle::empty();
        style.set_href(&formatted.to_string_lossy());
        style.apply(&relative_path)
    }
}
