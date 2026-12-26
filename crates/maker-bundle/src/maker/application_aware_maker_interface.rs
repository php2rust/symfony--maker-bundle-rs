//! Port of `ApplicationAwareMakerInterface`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/ApplicationAwareMakerInterface.php

use symfony_console::application::ApplicationHandle;

/// Implement this interface if your Maker needs access to the Application,
/// and return it from
/// [`MakerInterface::application_aware`](super::MakerInterface::application_aware).
pub trait ApplicationAwareMakerInterface {
    /// `setApplication($application)`.
    fn set_application(&self, application: &ApplicationHandle);
}
