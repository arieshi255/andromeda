use std::{fs, io::Write, str::FromStr};

use log::info;

pub mod adapters;
pub mod bootstrap;
mod callbacks;
pub mod chat;
pub mod commands;
pub mod config;
pub mod errors;
pub mod exports;
pub mod framework;
pub mod interception;
pub mod lifecycle;
pub mod native_api;
pub mod notifications;
pub mod object_lifecycle;
pub mod plugin_messages;
pub mod services;
pub mod startup;
pub mod utils;

/// Export signature shared by the bootstrap and payload without a crate-level
/// dependency between their DLL implementations.
pub type InjectAndromedaEntrypointFn = unsafe extern "system" fn(config::StartupConfig) -> bool;

pub mod logging {
  use std::fmt;

  use chrono::Local;
  use fern::FormatCallback;

  pub fn andromeda_stdout_logging_format(out: FormatCallback, message: &fmt::Arguments, record: &log::Record) {
    out.finish(format_args!(
      "[Andromeda] [{}] [{}] {}",
      record.level(),
      record.target(),
      message
    ))
  }

  pub fn andromeda_file_logging_format(out: FormatCallback, message: &fmt::Arguments, record: &log::Record) {
    out.finish(format_args!(
      "[Andromeda] {} [{}] [{}] {}",
      Local::now().format("%Y-%m-%d %H:%M:%S %:z"),
      record.level(),
      record.target(),
      message
    ))
  }
}
