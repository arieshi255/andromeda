mod c_api;
mod chat;
mod duty_ready;
mod events;
mod game_api;
mod incoming_chat;
mod native_runtime;
mod profiles;
mod presence_state;
mod registry;
mod retainer_sale;
mod structured_chat;

#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]
#[path = "incoming_chat_integration_tests.rs"]
mod incoming_chat_integration_tests;

pub(crate) use c_api::{native_interface_owner, new_endpoint, FfxivNativeEndpoint};

pub use game_api::factory;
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
