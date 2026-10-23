//! DX11 adapter notes live with `UiHost`: egui-directx11 owns device-scoped shader
//! resources, while the host owns target RTV lifetime and state restoration.

#[derive(Default)]
pub(crate) struct Dx11Renderer;
