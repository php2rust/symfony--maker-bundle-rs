//! Port of `RuntimeCommandException`, the exception whose message
//! [`ConsoleErrorSubscriber`](crate::event::ConsoleErrorSubscriber) shows
//! without a stack trace.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/Exception/RuntimeCommandException.php

use php2rs_compatibility_tools::value::{PhpString, Thrown};

/// `final class RuntimeCommandException extends \RuntimeException
/// implements ExceptionInterface`.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeCommandException;

impl RuntimeCommandException {
    /// `RuntimeCommandException::class`.
    pub const CLASS: &'static str =
        "Symfony\\Bundle\\MakerBundle\\Exception\\RuntimeCommandException";

    /// `new RuntimeCommandException($message)`.
    #[must_use]
    pub fn thrown(message: impl Into<PhpString>) -> Thrown {
        Thrown::new(Self::CLASS, message, 0)
    }
}
