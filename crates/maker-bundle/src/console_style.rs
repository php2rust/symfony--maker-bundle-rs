//! Port of `ConsoleStyle`: the console style of the makers.
//!
//! The methods of `SymfonyStyle` that upstream does not override are
//! reached through `Deref`.
//!
//! Symfony `MakerBundle` source copyright (c) Fabien Potencier; distributed
//! under MIT.
//!
//! Upstream: symfony/maker-bundle src/ConsoleStyle.php

use std::ops::{Deref, DerefMut};

use symfony_console::exception::Result;
use symfony_console::input::input::Input;
use symfony_console::output::output::{OUTPUT_NORMAL, OutputInterface};
use symfony_console::style::symfony_style::SymfonyStyle;

/// `final class ConsoleStyle extends SymfonyStyle`.
pub struct ConsoleStyle<'a>(SymfonyStyle<'a>);

impl<'a> ConsoleStyle<'a> {
    /// `new ConsoleStyle($input, $output)`.
    ///
    /// # Errors
    ///
    /// What `SymfonyStyle`'s constructor throws.
    pub fn new(input: &'a Input, output: &'a mut dyn OutputInterface) -> Result<Self> {
        SymfonyStyle::new(input, output).map(Self)
    }

    /// `success($message)`.
    ///
    /// # Errors
    ///
    /// What writing throws.
    pub fn success(&mut self, message: &str) -> Result<()> {
        self.0.writeln_all(
            &[format!("<fg=green;options=bold,underscore>OK</> {message}")],
            OUTPUT_NORMAL,
        )
    }

    /// `comment($message)`.
    ///
    /// # Errors
    ///
    /// What writing throws.
    pub fn comment(&mut self, message: &str) -> Result<()> {
        self.0.text(&[message])
    }

    /// `getOutput()`.
    pub fn get_output(&mut self) -> &mut dyn OutputInterface {
        self.0.output()
    }
}

impl<'a> Deref for ConsoleStyle<'a> {
    type Target = SymfonyStyle<'a>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ConsoleStyle<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
