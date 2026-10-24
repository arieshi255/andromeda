pub(crate) mod interfaces;

use std::sync::{Mutex, OnceLock};

use crate::internal::interfaces::Interfaces;

pub(crate) static INTERFACES: OnceLock<Mutex<Interfaces>> = OnceLock::new();
