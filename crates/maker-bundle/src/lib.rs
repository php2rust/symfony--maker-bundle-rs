//! Rust port of [symfony/maker-bundle](https://github.com/symfony/maker-bundle),
//! the Symfony bundle behind the `make:*` commands: the parts
//! zenstruck/foundry's makers use.
//!
//! Upstream: none

pub mod command;
pub mod config;
pub mod console_style;
pub mod dependency_builder;
pub mod dependency_injection;
pub mod event;
pub mod exception;
pub mod file_manager;
pub mod generator;
pub mod input_configuration;
pub mod maker;
pub mod maker_bundle;
mod poison;
pub mod services;
pub mod string;
pub mod template;
pub mod util;
pub mod validator;

pub use console_style::ConsoleStyle;
pub use dependency_builder::DependencyBuilder;
pub use exception::RuntimeCommandException;
pub use file_manager::FileManager;
pub use generator::Generator;
pub use input_configuration::InputConfiguration;
pub use maker::{AbstractMaker, ApplicationAwareMakerInterface, MakerInterface};
pub use maker_bundle::MakerBundle;
pub use string::Str;
pub use template::{Template, TemplateVariables};
pub use validator::Validator;
