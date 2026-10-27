#[cfg(not(feature = "proxy-dinput8"))]
mod d3d11;
mod dinput8;
mod dxgi;

use andromeda_common::config::StartupConfig;

use crate::utils::win32::dll::RealDll;

pub(crate) static DINPUT8: RealDll = RealDll::new("dinput8.dll");
#[cfg(not(feature = "proxy-dinput8"))]
pub(crate) static D3D11: RealDll = RealDll::new("d3d11.dll");

pub(crate) use andromeda_common::InjectAndromedaEntrypointFn;
