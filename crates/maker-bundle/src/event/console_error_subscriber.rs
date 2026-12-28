//! Port of `ConsoleErrorSubscriber`: shows a `RuntimeCommandException`'s
//! message as an error block.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Event/ConsoleErrorSubscriber.php

use std::result::Result as EventResult;
use std::sync::atomic::{AtomicBool, Ordering};

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use symfony_console::console_events;
use symfony_console::event::console_error_event::ConsoleErrorEvent;
use symfony_console::event::console_terminate_event::ConsoleTerminateEvent;
use symfony_console::exception::Result;
use symfony_console::style::symfony_style::SymfonyStyle;
use symfony_dependency_injection::class_metadata::MethodMetadata;
use symfony_event_dispatcher::{
    Callable, EventDispatcherInterface, EventObject, EventSubscriber, Subscription, Throwable,
    UndefinedMethod,
};

use crate::exception::RuntimeCommandException;

/// Prints certain exceptions in a pretty way and silences normal exception handling.
///
/// `final class ConsoleErrorSubscriber implements EventSubscriberInterface`.
#[derive(Debug, Default)]
pub struct ConsoleErrorSubscriber {
    set_exit_code: AtomicBool,
}

impl ConsoleErrorSubscriber {
    /// `ConsoleErrorSubscriber::class`.
    pub const CLASS: &'static str = "Symfony\\Bundle\\MakerBundle\\Event\\ConsoleErrorSubscriber";

    const SUBSCRIBED_EVENTS: [(&'static str, &'static str); 2] = [
        (console_events::ERROR, "onConsoleError"),
        (console_events::TERMINATE, "onConsoleTerminate"),
    ];

    /// `onConsoleError($event)`.
    ///
    /// # Errors
    ///
    /// What writing the message throws.
    pub fn on_console_error(&self, event: &mut ConsoleErrorEvent) -> Result<()> {
        if event.get_error().class() != RuntimeCommandException::CLASS {
            return Ok(());
        }

        // prevent any visual logging from appearing
        event.stop_propagation();
        // prevent the exception from actually being thrown
        event.set_exit_code(0);
        self.set_exit_code.store(true, Ordering::Relaxed);

        let message = event.get_error().message().to_owned();
        let input = event.input().clone();
        SymfonyStyle::new(&input, event.get_output())?.error(&[&message])
    }

    /// `onConsoleTerminate($event)`.
    pub fn on_console_terminate(&self, event: &mut ConsoleTerminateEvent) {
        if !self.set_exit_code.load(Ordering::Relaxed) {
            return;
        }

        // finally set a non-zero exit code
        event.set_exit_code(1);
    }

    /// `getSubscribedEvents()` as method metadata, for
    /// `RegisterListenersPass`.
    #[must_use]
    pub fn get_subscribed_events_method() -> MethodMetadata {
        let mut events = PhpArray::new();
        for (event, method) in Self::SUBSCRIBED_EVENTS {
            events.insert(event, Value::from(method));
        }
        MethodMetadata::public("getSubscribedEvents")
            .with_static(true)
            .with_return_type("array")
            .with_returns(Value::Array(events))
    }
}

fn type_error(method: &str, class: &str) -> Throwable {
    Box::new(Thrown::new(
        "TypeError",
        format!(
            "{}::{method}(): Argument #1 ($event) must be of type {class}",
            ConsoleErrorSubscriber::CLASS
        ),
        0,
    ))
}

impl Callable for ConsoleErrorSubscriber {
    fn class(&self) -> &'static str {
        Self::CLASS
    }

    fn call(
        &self,
        method: &str,
        event: &mut dyn EventObject,
        _event_name: &str,
        _dispatcher: &dyn EventDispatcherInterface,
    ) -> EventResult<(), Throwable> {
        match method {
            "onConsoleError" => {
                let event = event
                    .downcast_mut::<ConsoleErrorEvent>()
                    .ok_or_else(|| type_error(method, ConsoleErrorEvent::CLASS))?;
                self.on_console_error(event)?;
                Ok(())
            }
            "onConsoleTerminate" => {
                let event = event
                    .downcast_mut::<ConsoleTerminateEvent>()
                    .ok_or_else(|| type_error(method, ConsoleTerminateEvent::CLASS))?;
                self.on_console_terminate(event);
                Ok(())
            }
            other => Err(UndefinedMethod::error(Self::CLASS, other)),
        }
    }
}

impl EventSubscriber for ConsoleErrorSubscriber {
    fn subscribed_events(&self) -> Vec<(&'static str, Subscription)> {
        Self::SUBSCRIBED_EVENTS
            .into_iter()
            .map(|(event, method)| (event, Subscription::Method(method)))
            .collect()
    }
}
