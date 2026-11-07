#[cfg(windows)]
mod anchored_archive;
#[cfg(windows)]
mod archive_identity;
mod c_api;
mod chat;
mod duty_ready;
mod events;
mod game_api;
mod incoming_chat;
mod native_runtime;
mod presence_state;
mod profiles;
mod recovered33;
mod registry;
mod retainer_sale;
#[cfg(windows)]
mod sheet_admission;
#[cfg(windows)]
mod sheet_data_encode;
#[cfg(windows)]
mod sheet_data_provider;
#[cfg(windows)]
mod sheet_families;
#[cfg(windows)]
mod sheet_reader;
#[cfg(windows)]
mod sheet_schema;
#[cfg(windows)]
mod sheet_schema_gate;
mod structured_chat;
#[cfg(windows)]
mod world_admission;
mod world_resource_capture;
#[cfg(windows)]
mod world_resource_preflight;

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
#[path = "incoming_chat_integration_tests.rs"]
mod incoming_chat_integration_tests;

pub(crate) use c_api::{FfxivNativeEndpoint, native_interface_owner, new_endpoint};

pub use game_api::factory;
#[cfg(all(windows, feature = "host-test-seam"))]
#[doc(hidden)]
pub mod host_test;
pub use registry::{FFXIV_CHAT_SOURCE_URL, FFXIV_SOURCE_COMMIT, FFXIV_SOURCE_PROFILE};

#[cfg(test)]
#[path = "factory_runtime_tests.rs"]
mod factory_runtime_tests;

#[cfg(test)]
#[path = "c_api_publication_tests.rs"]
mod c_api_publication_tests;

#[cfg(test)]
#[path = "c_api_client_tests.rs"]
mod c_api_client_tests;

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
#[path = "clock_example_tests.rs"]
mod clock_example_tests;

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
#[path = "archive_identity_tests.rs"]
mod archive_identity_tests;

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
#[path = "anchored_archive_tests.rs"]
mod anchored_archive_tests;

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
#[path = "world_resource_preflight_tests.rs"]
mod world_resource_preflight_tests;

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
#[path = "world_resource_capture_tests.rs"]
mod world_resource_capture_tests;

#[cfg(test)]
#[path = "world_admission_tests.rs"]
mod world_admission_tests;
