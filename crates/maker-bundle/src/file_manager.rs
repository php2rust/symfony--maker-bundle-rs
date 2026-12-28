//! Port of `FileManager`: the paths and the files of the generated code.
//!
//! `setIO()` is not here: a Rust console style borrows the output, so
//! [`FileManager::dump_file`] takes the style its comment goes to.
//! `parseTemplate()` is [`Template::render`](crate::template::Template::render).
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/FileManager.php

#![expect(
    clippy::disallowed_types,
    reason = "the collaborators are services (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::string::{str_replace, truthy};
use php2rs_compatibility_tools::value::{PhpString, Thrown};
use symfony_console::exception::ConsoleError;
use symfony_filesystem::{Filesystem, php};
use symfony_finder::fs;

use crate::console_style::ConsoleStyle;
use crate::string::{ltrim, rtrim};
use crate::util::{AutoloaderUtil, MakerFileLinkFormatter};

/// `class FileManager`.
#[derive(Debug)]
pub struct FileManager {
    autoloader_util: Arc<AutoloaderUtil>,
    maker_file_link_formatter: Arc<MakerFileLinkFormatter>,
    root_directory: PhpString,
    twig_default_path: Option<PhpString>,
}

impl FileManager {
    /// `FileManager::class`.
    pub const CLASS: &'static str = "Symfony\\Bundle\\MakerBundle\\FileManager";

    /// `new FileManager(new Filesystem(), $autoloaderUtil,
    /// $makerFileLinkFormatter, $rootDirectory, $twigDefaultPath)`.
    ///
    /// # Errors
    ///
    /// An `\Exception` for a path with more `..` than directories.
    pub fn new(
        autoloader_util: Arc<AutoloaderUtil>,
        maker_file_link_formatter: Arc<MakerFileLinkFormatter>,
        root_directory: &[u8],
        twig_default_path: Option<&[u8]>,
    ) -> Result<Self, Thrown> {
        let root_directory = real_path(root_directory)?;
        let mut file_manager = Self {
            autoloader_util,
            maker_file_link_formatter,
            root_directory: PhpString::from(rtrim(&root_directory, b'/')),
            twig_default_path: None,
        };
        if let Some(path) = twig_default_path.filter(|path| truthy(path)) {
            let path = file_manager.relativize_path(path)?;
            file_manager.twig_default_path = Some(PhpString::from(rtrim(&path, b'/')));
        }
        Ok(file_manager)
    }

    /// `dumpFile($filename, $content)`, whose comment goes to `io`
    /// (`setIO()`).
    ///
    /// # Errors
    ///
    /// What reading, writing or the console throws.
    pub fn dump_file(
        &self,
        filename: &[u8],
        content: &[u8],
        io: Option<&mut ConsoleStyle<'_>>,
    ) -> Result<(), Thrown> {
        let absolute_path = self.absolutize_path(filename);
        let new_file = !self.file_exists(filename);
        let existing_content = if new_file {
            Vec::new()
        } else {
            file_get_contents(&absolute_path)?
        };

        let comment = match (existing_content == content, new_file) {
            (true, _) => "<fg=green>no change</>",
            (false, true) => "<fg=blue>created</>",
            (false, false) => "<fg=yellow>updated</>",
        };

        Filesystem::new()
            .dump_file(&absolute_path, content)
            .map_err(|e| Thrown::new(e.class().name(), e.message(), 0))?;
        let relative_path = self.relativize_path(filename)?;

        io.map_or(Ok(()), |io| {
            let path = self
                .maker_file_link_formatter
                .make_linked_path(&absolute_path, &relative_path);
            io.comment(&format!("{comment}: {path}"))
                .map_err(ConsoleError::into_thrown)
        })
    }

    /// `fileExists($path)`.
    #[must_use]
    pub fn file_exists(&self, path: &[u8]) -> bool {
        fs::file_exists(&self.absolutize_path(path))
    }

    /// Attempts to make the path relative to the root directory.
    ///
    /// # Errors
    ///
    /// An `\Exception` for a path with more `..` than directories.
    pub fn relativize_path(&self, absolute_path: &[u8]) -> Result<PhpString, Thrown> {
        let absolute_path = normalize_slashes(absolute_path);

        // see if the path is even in the root
        if position(&absolute_path, &self.root_directory).is_none() {
            return Ok(PhpString::from(absolute_path));
        }

        let absolute_path = real_path(&absolute_path)?;

        // str_replace but only the first occurrence
        let relative_path = position(&absolute_path, &self.root_directory).map_or_else(
            || absolute_path.clone(),
            |start| {
                let end = start + self.root_directory.len();
                [&absolute_path[..start], &absolute_path[end..]].concat()
            },
        );
        let relative_path = ltrim(&relative_path, b'/');
        let relative_path = relative_path.strip_prefix(b"./").unwrap_or(relative_path);

        Ok(if fs::is_dir(&absolute_path) {
            PhpString::from([rtrim(relative_path, b'/'), b"/"].concat())
        } else {
            PhpString::from(relative_path)
        })
    }

    /// `getFileContents($path)`.
    ///
    /// # Errors
    ///
    /// An `\InvalidArgumentException` when the file does not exist.
    pub fn get_file_contents(&self, path: &[u8]) -> Result<PhpString, Thrown> {
        if !self.file_exists(path) {
            return Err(Thrown::new(
                "InvalidArgumentException",
                [b"Cannot find file \"".as_slice(), path, b"\""].concat(),
                0,
            ));
        }

        file_get_contents(&self.absolutize_path(path)).map(PhpString::from)
    }

    /// `isPathInVendor($path)`.
    #[must_use]
    pub fn is_path_in_vendor(&self, path: &[u8]) -> bool {
        let vendor = [self.root_directory.as_bytes(), b"/vendor/"].concat();
        normalize_slashes(path).starts_with(&normalize_slashes(&vendor))
    }

    /// `absolutizePath($path)`.
    #[must_use]
    pub fn absolutize_path(&self, path: &[u8]) -> PhpString {
        // support windows drive paths: C:\ or C:/
        if path.starts_with(b"/") || matches!(path.get(1..3), Some(b":\\" | b":/")) {
            return PhpString::from(path);
        }

        PhpString::from([self.root_directory.as_bytes(), b"/", path].concat())
    }

    /// `getRelativePathForFutureClass($className)`.
    ///
    /// # Errors
    ///
    /// When no class loader is found, or for a path with more `..` than
    /// directories.
    pub fn get_relative_path_for_future_class(
        &self,
        class_name: &[u8],
    ) -> Result<Option<PhpString>, Thrown> {
        self.autoloader_util
            .get_path_for_future_class(class_name)?
            .map(|path| self.relativize_path(&path))
            .transpose()
    }

    /// `getNamespacePrefixForClass($className)`.
    ///
    /// # Errors
    ///
    /// When no class loader is found.
    pub fn get_namespace_prefix_for_class(&self, class_name: &[u8]) -> Result<PhpString, Thrown> {
        self.autoloader_util
            .get_namespace_prefix_for_class(class_name)
    }

    /// `isNamespaceConfiguredToAutoload($namespace)`.
    ///
    /// # Errors
    ///
    /// When no class loader is found.
    pub fn is_namespace_configured_to_autoload(&self, namespace: &[u8]) -> Result<bool, Thrown> {
        self.autoloader_util
            .is_namespace_configured_to_autoload(namespace)
    }

    /// `getRootDirectory()`.
    #[must_use]
    pub const fn get_root_directory(&self) -> &PhpString {
        &self.root_directory
    }

    /// `getPathForTemplate($filename)`.
    ///
    /// # Errors
    ///
    /// A `\RuntimeException` without Twig's default path.
    pub fn get_path_for_template(&self, filename: &[u8]) -> Result<PhpString, Thrown> {
        self.twig_default_path.as_ref().map_or_else(
            || {
                Err(Thrown::new(
                    "RuntimeException",
                    "Cannot get path for template: is Twig installed?",
                    0,
                ))
            },
            |path| Ok(PhpString::from([path.as_bytes(), b"/", filename].concat())),
        )
    }
}

/// Resolve '../' in paths (like `real_path`), but for non-existent files.
fn real_path(absolute_path: &[u8]) -> Result<Vec<u8>, Thrown> {
    let absolute_path = normalize_slashes(absolute_path);

    // PHP's list keeps its next index when an entry is unset, while
    // $currentIndex goes back: after a "..", the entries that follow it
    // are no longer the ones $currentIndex counts.
    let mut final_parts: Vec<Option<&[u8]>> = Vec::new();
    let mut entries = 0_usize;
    for path_part in absolute_path.split(|b| *b == b'/') {
        if path_part == b".." {
            // we need to remove the previous entry
            entries = entries.checked_sub(1).ok_or_else(|| {
                Thrown::new(
                    "Exception",
                    [
                        b"Problem making path relative - is the path \"".as_slice(),
                        &absolute_path,
                        b"\" absolute?",
                    ]
                    .concat(),
                    0,
                )
            })?;
            if let Some(part) = final_parts.get_mut(entries) {
                *part = None;
            }
            continue;
        }

        final_parts.push(Some(path_part));
        entries += 1;
    }

    let final_path: Vec<&[u8]> = final_parts.into_iter().flatten().collect();
    // Normalize: // => /
    // Normalize: /./ => /
    let (path, _) = str_replace(b"//", b"/", &final_path.join(&b'/'));
    Ok(str_replace(b"/./", b"/", &path).0)
}

fn normalize_slashes(path: &[u8]) -> Vec<u8> {
    str_replace(b"\\", b"/", path).0
}

/// `strpos($haystack, $needle)`.
fn position(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// `file_get_contents($path)`; its warning is an `\ErrorException`, as
/// Symfony's error handler makes it.
fn file_get_contents(path: &[u8]) -> Result<Vec<u8>, Thrown> {
    php::file_get_contents(path)
        .map_err(|warning| Thrown::new("ErrorException", format!("Warning: {warning}"), 0))
}
