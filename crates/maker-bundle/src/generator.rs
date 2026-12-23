//! Port of `Generator`: the files a maker makes, kept until
//! `writeChanges()`.
//!
//! A template is an object ([`Template`]), not a file name with an array
//! of variables, so `Cannot find template` cannot happen. `writeChanges()`
//! takes the console style the file manager tells of each file.
//!
//! Not ported, as only makers that are not ported use them:
//! `generateClassFromClassData()`, `generateFile()`, `generateTemplate()`,
//! `generateController()`, `getControllerBaseClass()` and the
//! `class_data` variable.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Generator.php

#![expect(
    clippy::disallowed_types,
    reason = "the file manager is a service, and a template outlives the lock on the pending operations (Arc)"
)]

use std::fmt;
use std::sync::{Arc, Mutex};

use php_value::{PhpString, Thrown};

use crate::console_style::ConsoleStyle;
use crate::exception::RuntimeCommandException;
use crate::file_manager::FileManager;
use crate::poison::lock;
use crate::string::{Str, rtrim, trim_byte};
use crate::template::{Template, TemplateVariables};
use crate::util::ClassNameDetails;
use crate::validator::Validator;

/// An entry of `$pendingOperations`.
#[derive(Clone)]
enum Operation {
    Contents(PhpString),
    Template(Arc<dyn Template>, TemplateVariables),
}

impl fmt::Debug for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Contents(_) => f.write_str("Contents"),
            Self::Template(template, _) => {
                f.debug_tuple("Template").field(&template.name()).finish()
            }
        }
    }
}

#[derive(Debug, Default)]
struct State {
    pending_operations: Vec<(PhpString, Operation)>,
    generated_files: Vec<PhpString>,
}

impl State {
    /// `$this->pendingOperations[$targetPath] = $operation`.
    fn add(&mut self, target_path: &[u8], operation: Operation) {
        match self
            .pending_operations
            .iter_mut()
            .find(|(path, _)| path.as_bytes() == target_path)
        {
            Some((_, pending)) => *pending = operation,
            None => self
                .pending_operations
                .push((PhpString::from(target_path), operation)),
        }
    }
}

/// `class Generator`.
#[derive(Debug)]
pub struct Generator {
    file_manager: Arc<FileManager>,
    namespace_prefix: PhpString,
    state: Mutex<State>,
}

impl Generator {
    /// `Generator::class`.
    pub const CLASS: &'static str = "Symfony\\Bundle\\MakerBundle\\Generator";

    /// `new Generator($fileManager, $namespacePrefix)`.
    #[must_use]
    pub fn new(file_manager: Arc<FileManager>, namespace_prefix: &[u8]) -> Self {
        Self {
            file_manager,
            namespace_prefix: PhpString::from(trim_byte(namespace_prefix, b'\\')),
            state: Mutex::default(),
        }
    }

    /// Generate a new file for a class from a template: the path where the
    /// file will be created.
    ///
    /// # Errors
    ///
    /// A `\LogicException` when no autoloader prefix matches the class; a
    /// `RuntimeCommandException` when the file exists.
    pub fn generate_class(
        &self,
        class_name: &[u8],
        template: Arc<dyn Template>,
    ) -> Result<PhpString, Thrown> {
        let short_class_name = Str::get_short_class_name(class_name);
        let target_path = self
            .file_manager
            .get_relative_path_for_future_class(class_name)?
            .ok_or_else(|| {
                Thrown::new(
                    "LogicException",
                    [
                        b"Could not determine where to locate the new class \"".as_slice(),
                        class_name,
                        b"\", maybe try with a full namespace like \"My\\Full\\Namespace\\",
                        &short_class_name,
                        b"\"",
                    ]
                    .concat(),
                    0,
                )
            })?;

        self.add_operation(
            &target_path,
            template,
            short_class_name,
            Str::get_namespace(class_name),
        )?;

        Ok(target_path)
    }

    /// `dumpFile($targetPath, $contents)`.
    pub fn dump_file(&self, target_path: &[u8], contents: &[u8]) {
        lock(&self.state).add(target_path, Operation::Contents(PhpString::from(contents)));
    }

    /// `getFileContentsForPendingOperation($targetPath)`.
    ///
    /// # Errors
    ///
    /// A `RuntimeCommandException` when the path is not pending, or what
    /// the template throws.
    pub fn get_file_contents_for_pending_operation(
        &self,
        target_path: &[u8],
    ) -> Result<PhpString, Thrown> {
        let operation = lock(&self.state)
            .pending_operations
            .iter()
            .find(|(path, _)| path.as_bytes() == target_path)
            .map(|(_, operation)| operation.clone());
        operation.map_or_else(
            || {
                Err(RuntimeCommandException::thrown(
                    [
                        b"File \"".as_slice(),
                        target_path,
                        b"\" is not in the Generator's pending operations",
                    ]
                    .concat(),
                ))
            },
            |operation| contents(&operation),
        )
    }

    /// Creates a helper object to get data about a class name.
    ///
    /// Examples:
    ///
    /// ```text
    /// // App\Entity\FeaturedProduct
    /// createClassNameDetails('FeaturedProduct', 'Entity');
    /// createClassNameDetails('featured product', 'Entity');
    ///
    /// // App\Controller\FooController
    /// createClassNameDetails('foo', 'Controller', 'Controller');
    ///
    /// // Full class names can also be passed. Imagine the user has an autoload
    /// // rule where Cool\Stuff lives in a "lib/" directory
    /// // Cool\Stuff\BalloonController
    /// createClassNameDetails('Cool\\Stuff\\Balloon', 'Controller', 'Controller');
    /// ```
    ///
    /// # Errors
    ///
    /// A `RuntimeCommandException` for a name PHP does not accept (with
    /// `validation_error_message` when it is not empty).
    pub fn create_class_name_details(
        &self,
        name: &[u8],
        namespace_prefix: &[u8],
        suffix: &[u8],
        validation_error_message: &str,
    ) -> Result<ClassNameDetails, Thrown> {
        let full_namespace_prefix = PhpString::from(
            [self.namespace_prefix.as_bytes(), b"\\", namespace_prefix].concat(),
        );
        let class_name = if let Some(class_name) = name.strip_prefix(b"\\") {
            // class is already "absolute" - leave it alone (but strip opening \)
            PhpString::from(class_name)
        } else {
            let class_name = Str::as_class_name(name, suffix);

            match Validator::class_does_not_exist(&class_name) {
                Ok(_) => PhpString::from(
                    [rtrim(&full_namespace_prefix, b'\\'), b"\\", &class_name].concat(),
                ),
                Err(e) if e.class == RuntimeCommandException::CLASS => class_name,
                Err(e) => return Err(e),
            }
        };

        Validator::validate_class_name(&class_name, validation_error_message)?;

        // if this is a custom class, we may be completely different than the namespace prefix
        // the best way can do, is find the PSR4 prefix and use that
        let full_namespace_prefix = if class_name.starts_with(&full_namespace_prefix) {
            full_namespace_prefix
        } else {
            self.file_manager
                .get_namespace_prefix_for_class(&class_name)?
        };

        Ok(ClassNameDetails::new(
            &class_name,
            &full_namespace_prefix,
            suffix,
        ))
    }

    /// `getRootNamespace()`.
    #[must_use]
    pub const fn get_root_namespace(&self) -> &PhpString {
        &self.namespace_prefix
    }

    /// `getRootDirectory()`.
    #[must_use]
    pub fn get_root_directory(&self) -> &PhpString {
        self.file_manager.get_root_directory()
    }

    /// `hasPendingOperations()`.
    #[must_use]
    pub fn has_pending_operations(&self) -> bool {
        !lock(&self.state).pending_operations.is_empty()
    }

    /// Actually writes and file changes that are pending; `io` is told of
    /// each file.
    ///
    /// # Errors
    ///
    /// What a template, the filesystem or the console throws; the
    /// operations are still pending then.
    pub fn write_changes(&self, mut io: Option<&mut ConsoleStyle<'_>>) -> Result<(), Thrown> {
        let pending = lock(&self.state).pending_operations.clone();
        for (target_path, operation) in &pending {
            lock(&self.state).generated_files.push(target_path.clone());
            self.file_manager
                .dump_file(target_path, &contents(operation)?, io.as_deref_mut())?;
        }

        lock(&self.state).pending_operations.clear();
        Ok(())
    }

    /// `getRootNamespace()`.
    #[must_use]
    pub const fn get_root_namespace(&self) -> &PhpString {
        &self.namespace_prefix
    }

    /// Get the full path of each file created by the Generator.
    #[must_use]
    pub fn get_generated_files(&self) -> Vec<PhpString> {
        lock(&self.state).generated_files.clone()
    }

    fn add_operation(
        &self,
        target_path: &[u8],
        template: Arc<dyn Template>,
        class_name: PhpString,
        namespace: PhpString,
    ) -> Result<(), Thrown> {
        let relative_path = self.file_manager.relativize_path(target_path)?;
        if self.file_manager.file_exists(target_path) {
            return Err(RuntimeCommandException::thrown(
                [
                    b"The file \"".as_slice(),
                    &relative_path,
                    b"\" can't be generated because it already exists.",
                ]
                .concat(),
            ));
        }

        let variables = TemplateVariables {
            class_name,
            namespace,
            relative_path,
        };
        lock(&self.state).add(target_path, Operation::Template(template, variables));
        Ok(())
    }
}

/// The contents of the file an operation writes.
fn contents(operation: &Operation) -> Result<PhpString, Thrown> {
    match operation {
        Operation::Contents(contents) => Ok(contents.clone()),
        Operation::Template(template, variables) => template.render(variables),
    }
}
