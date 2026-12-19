//! Run-time constructors of the services `MakerBundle` defines.
//!
//! Not upstream's: PHP's container runs `new $class(...$arguments)`; a Rust
//! container calls these. [`MakerBundle`](crate::MakerBundle)'s `build()`
//! adds them to the container's classes.
//!
//! An application's maker is a service too: its constructor gives
//! [`maker_value`], and its class metadata names its command
//! ([`with_command`]).
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "services are shared by the container and the services that get them (Arc), as PHP shares objects"
)]

pub mod object;

use std::sync::Arc;

use php_value::{PhpArray, PhpString, Thrown, Value};
use symfony_console::application::SharedCommand;
use symfony_console::exception::ConsoleError;
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry, MethodMetadata};
use symfony_dependency_injection::{Error, ErrorKind, Result};
use symfony_event_dispatcher::dependency_injection::CallableObject;
use symfony_http_kernel::services::{FileLinkFormatterObject, argument};

pub use self::object::ServiceObject;
use crate::command::MakerCommand;
use crate::event::ConsoleErrorSubscriber;
use crate::file_manager::FileManager;
use crate::generator::Generator;
use crate::maker::{MAKER_INTERFACE, MakerInterface};
use crate::util::{AutoloaderUtil, ComposerAutoloaderFinder, MakerFileLinkFormatter};

const COMMAND: &str = "Symfony\\Component\\Console\\Command\\Command";
const EVENT_SUBSCRIBER_INTERFACE: &str =
    "Symfony\\Component\\EventDispatcher\\EventSubscriberInterface";

/// The service of the maker class `class`, for its constructor to give.
#[must_use]
pub fn maker_value(class: &str, maker: Arc<dyn MakerInterface>) -> Value {
    ServiceObject::value(class, &[MAKER_INTERFACE], maker)
}

/// The metadata of a maker class with its static `getCommandName()` and
/// `getCommandDescription()`, which `MakeCommandRegistrationPass` calls.
#[must_use]
pub fn with_command(metadata: ClassMetadata, name: &str, description: &str) -> ClassMetadata {
    [("getCommandName", name), ("getCommandDescription", description)]
        .into_iter()
        .fold(metadata, |metadata, (method, value)| {
            metadata.with_method(
                MethodMetadata::public(method)
                    .with_static(true)
                    .with_return_type("string")
                    .with_returns(Value::from(value)),
            )
        })
}

/// A thrown PHP error as the container's error.
fn error(e: &Thrown) -> Error {
    Error::new(
        ErrorKind::Other(e.class.clone()),
        e.message.to_string_lossy().into_owned(),
    )
}

/// The service of type `T` a constructor's argument holds.
fn service<T: ?Sized + Send + Sync + 'static>(
    arguments: &PhpArray,
    class: &str,
    position: i64,
    name: &str,
    type_name: &str,
) -> Result<Arc<T>> {
    let value = argument(arguments, position, name);
    ServiceObject::<T>::of(&value).ok_or_else(|| {
        Error::new(
            ErrorKind::Other("TypeError".to_owned()),
            format!(
                "{class}::__construct(): Argument #{} (${name}) must be of type {type_name}, {} given",
                position + 1,
                value.debug_type()
            ),
        )
    })
}

fn string(arguments: &PhpArray, position: i64, name: &str) -> PhpString {
    argument(arguments, position, name)
        .to_php_string()
        .unwrap_or_default()
}

/// Adds the bundle's classes with their constructors to `registry`; a
/// class it has keeps its metadata.
pub fn register_classes(registry: &mut ClassRegistry) {
    for class in [
        ClassMetadata::class(FileManager::CLASS).with_constructor(file_manager),
        ClassMetadata::class(ComposerAutoloaderFinder::CLASS).with_constructor(|arguments| {
            let finder = ComposerAutoloaderFinder::new(&string(arguments, 0, "rootNamespace"));
            Ok(ServiceObject::value(
                ComposerAutoloaderFinder::CLASS,
                &[],
                Arc::new(finder),
            ))
        }),
        ClassMetadata::class(AutoloaderUtil::CLASS).with_constructor(|arguments| {
            let finder = service(
                arguments,
                AutoloaderUtil::CLASS,
                0,
                "autoloaderFinder",
                ComposerAutoloaderFinder::CLASS,
            )?;
            Ok(ServiceObject::value(
                AutoloaderUtil::CLASS,
                &[],
                Arc::new(AutoloaderUtil::new(finder)),
            ))
        }),
        ClassMetadata::class(MakerFileLinkFormatter::CLASS).with_constructor(|arguments| {
            let formatter = argument(arguments, 0, "fileLinkFormatter")
                .as_object()
                .and_then(|object| object.downcast_ref::<FileLinkFormatterObject>())
                .map(|object| object.0.clone());
            Ok(ServiceObject::value(
                MakerFileLinkFormatter::CLASS,
                &[],
                Arc::new(MakerFileLinkFormatter::new(formatter)),
            ))
        }),
        ClassMetadata::class(ConsoleErrorSubscriber::CLASS)
            .with_interfaces(&[EVENT_SUBSCRIBER_INTERFACE])
            .with_method(ConsoleErrorSubscriber::get_subscribed_events_method())
            .with_constructor(|_| {
                let subscriber = Arc::new(ConsoleErrorSubscriber::default());
                Ok(CallableObject::subscriber(subscriber).into_value())
            }),
        ClassMetadata::class(MakerCommand::CLASS)
            .with_parent(COMMAND)
            .with_constructor(maker_command),
        ClassMetadata::class(Generator::CLASS).with_constructor(|arguments| {
            let file_manager = service(
                arguments,
                Generator::CLASS,
                0,
                "fileManager",
                FileManager::CLASS,
            )?;
            let generator = Generator::new(file_manager, &string(arguments, 1, "namespacePrefix"));
            Ok(ServiceObject::value(
                Generator::CLASS,
                &[],
                Arc::new(generator),
            ))
        }),
    ] {
        registry.add_implementation(class);
    }
}

fn file_manager(arguments: &PhpArray) -> Result<Value> {
    let class = FileManager::CLASS;
    let twig_default_path = argument(arguments, 4, "twigDefaultPath").to_php_string();
    let file_manager = FileManager::new(
        service(
            arguments,
            class,
            1,
            "autoloaderUtil",
            AutoloaderUtil::CLASS,
        )?,
        service(
            arguments,
            class,
            2,
            "makerFileLinkFormatter",
            MakerFileLinkFormatter::CLASS,
        )?,
        &string(arguments, 3, "rootDirectory"),
        twig_default_path.as_deref(),
    )
    .map_err(|e| error(&e))?;
    Ok(ServiceObject::value(class, &[], Arc::new(file_manager)))
}

fn maker_command(arguments: &PhpArray) -> Result<Value> {
    let class = MakerCommand::CLASS;
    let command = MakerCommand::command(
        service::<dyn MakerInterface>(arguments, class, 0, "maker", MAKER_INTERFACE)?,
        service(arguments, class, 1, "fileManager", FileManager::CLASS)?,
        service(arguments, class, 2, "generator", Generator::CLASS)?,
    )
    .map_err(|e| error(&ConsoleError::into_thrown(e)))?;
    Ok(SharedCommand::new(command).to_value())
}
