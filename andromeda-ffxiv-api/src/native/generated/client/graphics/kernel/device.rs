// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ClearFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClearFlags {
  #[doc = "source-name: Color"]
  pub const COLOR: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClearFlags {
  #[doc = "source-name: Depth"]
  pub const DEPTH: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClearFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClearFlags {
  #[doc = "source-name: Stencil"]
  pub const STENCIL: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClearFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Device: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Device;
pub struct DeviceView<'a> {
  bytes: &'a [u8]
}
impl<'a> DeviceView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AspectRatio at source offset 148; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn aspect_ratio(&self) -> Option<f32> {
    let bytes = self.bytes.get(148..148 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ColorFilter at source offset 156; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn color_filter(&self) -> Option<i32> {
    let bytes = self.bytes.get(156..156 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ColorFilterRange at source offset 160; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn color_filter_range(&self) -> Option<f32> {
    let bytes = self.bytes.get(160..160 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContextArray at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn context_array(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContextCount at source offset 108; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn context_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(108..108 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field D3D11DeviceContext at source offset 920240; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn d3d11_device_context(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(920240..920240 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field D3D11Forwarder at source offset 920232; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn d3d11_forwarder(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(920232..920232 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field D3DFeatureLevel at source offset 920208; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn d3d_feature_level(&self) -> Option<i32> {
    let bytes = self.bytes.get(920208..920208 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DXGIFactory at source offset 920216; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn dxgi_factory(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(920216..920216 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DXGIOutput at source offset 920224; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn dxgi_output(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(920224..920224 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameRate at source offset 2544; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn frame_rate(&self) -> Option<i32> {
    let bytes = self.bytes.get(2544..2544 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameRateLimit at source offset 174; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn frame_rate_limit(&self) -> Option<i16> {
    let bytes = self.bytes.get(174..174 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameRateLimitPresent at source offset 172; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn frame_rate_limit_present(&self) -> Option<u16> {
    let bytes = self.bytes.get(172..172 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameRateLimitPreset at source offset 168; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn frame_rate_limit_preset(&self) -> Option<u32> {
    let bytes = self.bytes.get(168..168 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameRateLimitPresetPresent at source offset 164; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn frame_rate_limit_preset_present(&self) -> Option<u32> {
    let bytes = self.bytes.get(164..164 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GammaCorrection at source offset 152; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn gamma_correction(&self) -> Option<f32> {
    let bytes = self.bytes.get(152..152 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Height at source offset 144; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn height(&self) -> Option<u32> {
    let bytes = self.bytes.get(144..144 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ImmediateContext at source offset 920256; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn immediate_context(&self) -> Option<*mut crate::native::client::graphics::kernel::ImmediateContext> {
    let bytes = self.bytes.get(920256..920256 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsFrameRateLimited at source offset 168; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn is_frame_rate_limited(&self) -> Option<u8> {
    let bytes = self.bytes.get(168..168 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastResolutionChangeRequest at source offset 124; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn last_resolution_change_request(&self) -> Option<u8> {
    let bytes = self.bytes.get(124..124 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NewHeight at source offset 2540; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn new_height(&self) -> Option<u32> {
    let bytes = self.bytes.get(2540..2540 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NewWidth at source offset 2536; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn new_width(&self) -> Option<u32> {
    let bytes = self.bytes.get(2536..2536 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field OnResizeCreate at source offset 72; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn on_resize_create(
    &self
  ) -> Option<*mut crate::native::client::graphics::kernel::device_members::CallbackManager> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field OnResizeDestroy at source offset 64; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn on_resize_destroy(
    &self
  ) -> Option<*mut crate::native::client::graphics::kernel::device_members::CallbackManager> {
    let bytes = self.bytes.get(64..64 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RenderCommandBuffer at source offset 2312; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn render_command_buffer(
    &self
  ) -> Option<*mut crate::native::client::graphics::kernel::RenderCommandBufferGroup> {
    let bytes = self.bytes.get(2312..2312 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RenderCommandBufferCount at source offset 2320; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn render_command_buffer_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(2320..2320 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RenderThread at source offset 16; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn render_thread(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RequestResolutionChange at source offset 122; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn request_resolution_change(&self) -> Option<u8> {
    let bytes = self.bytes.get(122..122 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SwapChain at source offset 112; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn swap_chain(&self) -> Option<*mut crate::native::client::graphics::kernel::SwapChain> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk28 at source offset 40; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn unk28(&self) -> Option<*mut crate::native::client::graphics::kernel::device_members::CallbackManager> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk30 at source offset 48; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn unk30(&self) -> Option<*mut crate::native::client::graphics::kernel::device_members::CallbackManager> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk38 at source offset 56; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn unk38(&self) -> Option<*mut crate::native::client::graphics::kernel::device_members::CallbackManager> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnkA10 at source offset 2576; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn unk_a10(&self) -> Option<*mut crate::native::client::graphics::kernel::device_members::CallbackManager> {
    let bytes = self.bytes.get(2576..2576 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnkA18 at source offset 2584; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn unk_a18(&self) -> Option<*mut crate::native::client::graphics::kernel::device_members::CallbackManager> {
    let bytes = self.bytes.get(2584..2584 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Width at source offset 140; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn width(&self) -> Option<u32> {
    let bytes = self.bytes.get(140..140 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field hWnd at source offset 2520; provenance: FFXIVClientStructs/FFXIV/Client/Graphics/Kernel/Device.cs
impl<'a> DeviceView<'a> {
  pub fn h_wnd(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(2520..2520 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RenderCommand {
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::graphics::kernel::RenderCommandType
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderCommandBufferGroup {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: ClearCommand"]
  pub const CLEAR_COMMAND_OFFSET: usize = 8;
  #[doc = "source-name: ClearCommand"]
  pub unsafe fn clear_command(&self) -> *mut crate::native::client::graphics::kernel::RenderCommandClear {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLEAR_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: ClearCommand"]
  pub unsafe fn set_clear_command(&mut self, value: *mut crate::native::client::graphics::kernel::RenderCommandClear) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLEAR_COMMAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: ClearDepthCommand"]
  pub const CLEAR_DEPTH_COMMAND_OFFSET: usize = 8;
  #[doc = "source-name: ClearDepthCommand"]
  pub unsafe fn clear_depth_command(&self) -> *mut crate::native::client::graphics::kernel::RenderCommandClearDepth {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLEAR_DEPTH_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: ClearDepthCommand"]
  pub unsafe fn set_clear_depth_command(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::RenderCommandClearDepth
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLEAR_DEPTH_COMMAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: Command"]
  pub const COMMAND_OFFSET: usize = 8;
  #[doc = "source-name: Command"]
  pub unsafe fn command(&self) -> *mut crate::native::client::graphics::kernel::RenderCommand {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: Command"]
  pub unsafe fn set_command(&mut self, value: *mut crate::native::client::graphics::kernel::RenderCommand) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMMAND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: ScissorsRectCommand"]
  pub const SCISSORS_RECT_COMMAND_OFFSET: usize = 8;
  #[doc = "source-name: ScissorsRectCommand"]
  pub unsafe fn scissors_rect_command(
    &self
  ) -> *mut crate::native::client::graphics::kernel::RenderCommandScissorsRect {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCISSORS_RECT_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: ScissorsRectCommand"]
  pub unsafe fn set_scissors_rect_command(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::RenderCommandScissorsRect
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCISSORS_RECT_COMMAND_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: SetSaveTextureFilePathCommand"]
  pub const SET_SAVE_TEXTURE_FILE_PATH_COMMAND_OFFSET: usize = 8;
  #[doc = "source-name: SetSaveTextureFilePathCommand"]
  pub unsafe fn set_save_texture_file_path_command(
    &self
  ) -> *mut crate::native::client::graphics::kernel::RenderCommandSetSaveTextureFilePath {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SET_SAVE_TEXTURE_FILE_PATH_COMMAND_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SetSaveTextureFilePathCommand"]
  pub unsafe fn set_set_save_texture_file_path_command(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::RenderCommandSetSaveTextureFilePath
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SET_SAVE_TEXTURE_FILE_PATH_COMMAND_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: SetTargetCommand"]
  pub const SET_TARGET_COMMAND_OFFSET: usize = 8;
  #[doc = "source-name: SetTargetCommand"]
  pub unsafe fn set_target_command(&self) -> *mut crate::native::client::graphics::kernel::RenderCommandSetTarget {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SET_TARGET_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: SetTargetCommand"]
  pub unsafe fn set_set_target_command(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::RenderCommandSetTarget
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SET_TARGET_COMMAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: Unk0"]
  pub const UNK0_OFFSET: usize = 0;
  #[doc = "source-name: Unk0"]
  pub unsafe fn unk0(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK0_OFFSET).cast())
  }
  #[doc = "source-name: Unk0"]
  pub unsafe fn set_unk0(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: Unk1"]
  pub const UNK1_OFFSET: usize = 4;
  #[doc = "source-name: Unk1"]
  pub unsafe fn unk1(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1_OFFSET).cast())
  }
  #[doc = "source-name: Unk1"]
  pub unsafe fn set_unk1(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandBufferGroup {
  #[doc = "source-name: ViewportCommand"]
  pub const VIEWPORT_COMMAND_OFFSET: usize = 8;
  #[doc = "source-name: ViewportCommand"]
  pub unsafe fn viewport_command(&self) -> *mut crate::native::client::graphics::kernel::RenderCommandViewport {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIEWPORT_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: ViewportCommand"]
  pub unsafe fn set_viewport_command(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::RenderCommandViewport
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIEWPORT_COMMAND_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderCommandCallback {
  #[doc = "source-name: RenderCommand"]
  pub render_command: crate::native::client::graphics::kernel::RenderCommand,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Function"]
  pub function: u64,
  #[doc = "source-name: Argument"]
  pub argument: *mut core::ffi::c_void,
  #[doc = "source-name: Flags"]
  pub flags: u32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandCallback {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandCallback {
  pub const FUNCTION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(void))->void";
  pub const FUNCTION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderCommandClear {
  #[doc = "source-name: RenderCommand"]
  pub render_command: crate::native::client::graphics::kernel::RenderCommand,
  #[doc = "source-name: ClearFlags"]
  pub clear_flags: crate::native::client::graphics::kernel::ClearFlags,
  #[doc = "source-name: ColorR"]
  pub color_r: f32,
  #[doc = "source-name: ColorG"]
  pub color_g: f32,
  #[doc = "source-name: ColorB"]
  pub color_b: f32,
  #[doc = "source-name: ColorA"]
  pub color_a: f32,
  #[doc = "source-name: ClearDepth"]
  pub clear_depth: f32,
  #[doc = "source-name: ClearStencil"]
  pub clear_stencil: u8,
  #[doc = "source-name: StencilReference"]
  pub stencil_reference: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ClearRectanglePtr"]
  pub clear_rectangle_ptr: *mut crate::native::common::math::IntRectangle,
  #[doc = "source-name: ClearRectangle"]
  pub clear_rectangle: crate::native::common::math::IntRectangle
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandClear {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RenderCommandClearDepth {
  #[doc = "source-name: SwitchType"]
  pub switch_type: i32,
  #[doc = "source-name: ClearType"]
  pub clear_type: f32,
  #[doc = "source-name: ColorB"]
  pub color_b: f32,
  #[doc = "source-name: ColorG"]
  pub color_g: f32,
  #[doc = "source-name: ColorR"]
  pub color_r: f32,
  #[doc = "source-name: ColorA"]
  pub color_a: f32,
  #[doc = "source-name: ClearDepth"]
  pub clear_depth: f32,
  #[doc = "source-name: ClearStencil"]
  pub clear_stencil: i32,
  #[doc = "source-name: ClearCheck"]
  pub clear_check: i32,
  #[doc = "source-name: Top"]
  pub top: f32,
  #[doc = "source-name: Left"]
  pub left: f32,
  #[doc = "source-name: Width"]
  pub width: f32,
  #[doc = "source-name: Height"]
  pub height: f32,
  #[doc = "source-name: MinZ"]
  pub min_z: f32,
  #[doc = "source-name: MaxZ"]
  pub max_z: f32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RenderCommandExecuteSubCommandList {
  #[doc = "source-name: RenderCommand"]
  pub render_command: crate::native::client::graphics::kernel::RenderCommand,
  #[doc = "source-name: ListIndex"]
  pub list_index: u32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandExecuteSubCommandList {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RenderCommandMultiViewport {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandMultiViewport {
  #[doc = "source-name: RenderCommand"]
  pub const RENDER_COMMAND_OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand"]
  pub unsafe fn render_command(&self) -> crate::native::client::graphics::kernel::RenderCommand {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: RenderCommand"]
  pub unsafe fn set_render_command(&mut self, value: crate::native::client::graphics::kernel::RenderCommand) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RENDER_COMMAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandMultiViewport {
  #[doc = "source-name: SwitchType"]
  pub const SWITCH_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: SwitchType"]
  pub unsafe fn switch_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SWITCH_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SwitchType"]
  pub unsafe fn set_switch_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SWITCH_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandMultiViewport {
  #[doc = "source-name: ViewportCount"]
  pub const VIEWPORT_COUNT_OFFSET: usize = 124;
  #[doc = "source-name: ViewportCount"]
  pub unsafe fn viewport_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIEWPORT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ViewportCount"]
  pub unsafe fn set_viewport_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIEWPORT_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandMultiViewport {
  #[doc = "source-name: _maxDepths"]
  pub const _MAX_DEPTHS_OFFSET: usize = 104;
  #[doc = "source-name: _maxDepths"]
  pub unsafe fn _max_depths(&self) -> [f32; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MAX_DEPTHS_OFFSET).cast())
  }
  #[doc = "source-name: _maxDepths"]
  pub unsafe fn set__max_depths(&mut self, value: [f32; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MAX_DEPTHS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandMultiViewport {
  #[doc = "source-name: _minDepths"]
  pub const _MIN_DEPTHS_OFFSET: usize = 84;
  #[doc = "source-name: _minDepths"]
  pub unsafe fn _min_depths(&self) -> [f32; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MIN_DEPTHS_OFFSET).cast())
  }
  #[doc = "source-name: _minDepths"]
  pub unsafe fn set__min_depths(&mut self, value: [f32; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MIN_DEPTHS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandMultiViewport {
  #[doc = "source-name: _viewportRects"]
  pub const _VIEWPORT_RECTS_OFFSET: usize = 4;
  #[doc = "source-name: _viewportRects"]
  pub unsafe fn _viewport_rects(&self) -> [crate::native::common::math::IntRectangle; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VIEWPORT_RECTS_OFFSET).cast())
  }
  #[doc = "source-name: _viewportRects"]
  pub unsafe fn set__viewport_rects(&mut self, value: [crate::native::common::math::IntRectangle; 5]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_VIEWPORT_RECTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandMultiViewport {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderCommandQuery {
  #[doc = "source-name: RenderCommand"]
  pub render_command: crate::native::client::graphics::kernel::RenderCommand,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Query"]
  pub query: *mut core::ffi::c_void,
  #[doc = "source-name: Action"]
  pub action: u32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandQuery {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RenderCommandScissorsRect {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandScissorsRect {
  #[doc = "source-name: Bottom"]
  pub const BOTTOM_OFFSET: usize = 16;
  #[doc = "source-name: Bottom"]
  pub unsafe fn bottom(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOTTOM_OFFSET).cast())
  }
  #[doc = "source-name: Bottom"]
  pub unsafe fn set_bottom(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BOTTOM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandScissorsRect {
  #[doc = "source-name: Left"]
  pub const LEFT_OFFSET: usize = 4;
  #[doc = "source-name: Left"]
  pub unsafe fn left(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEFT_OFFSET).cast())
  }
  #[doc = "source-name: Left"]
  pub unsafe fn set_left(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEFT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandScissorsRect {
  #[doc = "source-name: RenderCommand"]
  pub const RENDER_COMMAND_OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand"]
  pub unsafe fn render_command(&self) -> crate::native::client::graphics::kernel::RenderCommand {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: RenderCommand"]
  pub unsafe fn set_render_command(&mut self, value: crate::native::client::graphics::kernel::RenderCommand) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RENDER_COMMAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandScissorsRect {
  #[doc = "source-name: Right"]
  pub const RIGHT_OFFSET: usize = 12;
  #[doc = "source-name: Right"]
  pub unsafe fn right(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIGHT_OFFSET).cast())
  }
  #[doc = "source-name: Right"]
  pub unsafe fn set_right(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandScissorsRect {
  #[doc = "source-name: ScissorRect"]
  pub const SCISSOR_RECT_OFFSET: usize = 4;
  #[doc = "source-name: ScissorRect"]
  pub unsafe fn scissor_rect(&self) -> crate::native::common::math::IntRectangle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCISSOR_RECT_OFFSET).cast())
  }
  #[doc = "source-name: ScissorRect"]
  pub unsafe fn set_scissor_rect(&mut self, value: crate::native::common::math::IntRectangle) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCISSOR_RECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandScissorsRect {
  #[doc = "source-name: SwitchType"]
  pub const SWITCH_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: SwitchType"]
  pub unsafe fn switch_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SWITCH_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SwitchType"]
  pub unsafe fn set_switch_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SWITCH_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandScissorsRect {
  #[doc = "source-name: Top"]
  pub const TOP_OFFSET: usize = 8;
  #[doc = "source-name: Top"]
  pub unsafe fn top(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOP_OFFSET).cast())
  }
  #[doc = "source-name: Top"]
  pub unsafe fn set_top(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandScissorsRect {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderCommandSetSaveTextureFilePath {
  #[doc = "source-name: RenderCommand"]
  pub render_command: crate::native::client::graphics::kernel::RenderCommand,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: FilePath"]
  pub file_path: *mut u8
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetSaveTextureFilePath {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderCommandSetTarget {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetTarget {
  #[doc = "source-name: DepthBuffer"]
  pub const DEPTH_BUFFER_OFFSET: usize = 48;
  #[doc = "source-name: DepthBuffer"]
  pub unsafe fn depth_buffer(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_BUFFER_OFFSET).cast())
  }
  #[doc = "source-name: DepthBuffer"]
  pub unsafe fn set_depth_buffer(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEPTH_BUFFER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetTarget {
  #[doc = "source-name: RenderCommand"]
  pub const RENDER_COMMAND_OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand"]
  pub unsafe fn render_command(&self) -> crate::native::client::graphics::kernel::RenderCommand {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: RenderCommand"]
  pub unsafe fn set_render_command(&mut self, value: crate::native::client::graphics::kernel::RenderCommand) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RENDER_COMMAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetTarget {
  #[doc = "source-name: RenderTargetCount"]
  pub const RENDER_TARGET_COUNT_OFFSET: usize = 4;
  #[doc = "source-name: RenderTargetCount"]
  pub unsafe fn render_target_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_TARGET_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: RenderTargetCount"]
  pub unsafe fn set_render_target_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RENDER_TARGET_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetTarget {
  #[doc = "source-name: SwitchType"]
  pub const SWITCH_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: SwitchType"]
  pub unsafe fn switch_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SWITCH_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SwitchType"]
  pub unsafe fn set_switch_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SWITCH_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetTarget {
  #[doc = "source-name: Unk0"]
  pub const UNK0_OFFSET: usize = 56;
  #[doc = "source-name: Unk0"]
  pub unsafe fn unk0(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK0_OFFSET).cast())
  }
  #[doc = "source-name: Unk0"]
  pub unsafe fn set_unk0(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetTarget {
  #[doc = "source-name: Unk1"]
  pub const UNK1_OFFSET: usize = 60;
  #[doc = "source-name: Unk1"]
  pub unsafe fn unk1(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1_OFFSET).cast())
  }
  #[doc = "source-name: Unk1"]
  pub unsafe fn set_unk1(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetTarget {
  #[doc = "source-name: _renderTargets"]
  pub const _RENDER_TARGETS_OFFSET: usize = 8;
  #[doc = "source-name: _renderTargets"]
  pub unsafe fn _render_targets(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RENDER_TARGETS_OFFSET).cast())
  }
  #[doc = "source-name: _renderTargets"]
  pub unsafe fn set__render_targets(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_RENDER_TARGETS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandSetTarget {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RenderCommandType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: Callback"]
  pub const CALLBACK: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: Clear"]
  pub const CLEAR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: CopyResource"]
  pub const COPY_RESOURCE: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: CopySubresourceRegion"]
  pub const COPY_SUBRESOURCE_REGION: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: CopyTexture"]
  pub const COPY_TEXTURE: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: Dispatch"]
  pub const DISPATCH: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: DispatchIndirect"]
  pub const DISPATCH_INDIRECT: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: Draw"]
  pub const DRAW: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: DrawIndexed"]
  pub const DRAW_INDEXED: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: DrawIndexedInstanced"]
  pub const DRAW_INDEXED_INSTANCED: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: ExecuteSubCommandList"]
  pub const EXECUTE_SUB_COMMAND_LIST: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: MultiViewport"]
  pub const MULTI_VIEWPORT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: None2"]
  pub const NONE2: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: Query"]
  pub const QUERY: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: RestoreRenderTargets"]
  pub const RESTORE_RENDER_TARGETS: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: SaveRenderTargets"]
  pub const SAVE_RENDER_TARGETS: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: SaveTextureToFile"]
  pub const SAVE_TEXTURE_TO_FILE: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: ScissorRect"]
  pub const SCISSOR_RECT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: SetSaveTextureFilePath"]
  pub const SET_SAVE_TEXTURE_FILE_PATH: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: SetTarget"]
  pub const SET_TARGET: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  #[doc = "source-name: Viewport"]
  pub const VIEWPORT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RenderCommandViewport {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: BottomRightX"]
  pub const BOTTOM_RIGHT_X_OFFSET: usize = 16;
  #[doc = "source-name: BottomRightX"]
  pub unsafe fn bottom_right_x(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOTTOM_RIGHT_X_OFFSET).cast())
  }
  #[doc = "source-name: BottomRightX"]
  pub unsafe fn set_bottom_right_x(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BOTTOM_RIGHT_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: BottomRightY"]
  pub const BOTTOM_RIGHT_Y_OFFSET: usize = 12;
  #[doc = "source-name: BottomRightY"]
  pub unsafe fn bottom_right_y(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOTTOM_RIGHT_Y_OFFSET).cast())
  }
  #[doc = "source-name: BottomRightY"]
  pub unsafe fn set_bottom_right_y(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BOTTOM_RIGHT_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: MaxDepth"]
  pub const MAX_DEPTH_OFFSET: usize = 24;
  #[doc = "source-name: MaxDepth"]
  pub unsafe fn max_depth(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_DEPTH_OFFSET).cast())
  }
  #[doc = "source-name: MaxDepth"]
  pub unsafe fn set_max_depth(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_DEPTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: MinDepth"]
  pub const MIN_DEPTH_OFFSET: usize = 20;
  #[doc = "source-name: MinDepth"]
  pub unsafe fn min_depth(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_DEPTH_OFFSET).cast())
  }
  #[doc = "source-name: MinDepth"]
  pub unsafe fn set_min_depth(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIN_DEPTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: RenderCommand"]
  pub const RENDER_COMMAND_OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand"]
  pub unsafe fn render_command(&self) -> crate::native::client::graphics::kernel::RenderCommand {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_COMMAND_OFFSET).cast())
  }
  #[doc = "source-name: RenderCommand"]
  pub unsafe fn set_render_command(&mut self, value: crate::native::client::graphics::kernel::RenderCommand) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RENDER_COMMAND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: SwitchType"]
  pub const SWITCH_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: SwitchType"]
  pub unsafe fn switch_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SWITCH_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SwitchType"]
  pub unsafe fn set_switch_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SWITCH_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: TopLeftX"]
  pub const TOP_LEFT_X_OFFSET: usize = 8;
  #[doc = "source-name: TopLeftX"]
  pub unsafe fn top_left_x(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOP_LEFT_X_OFFSET).cast())
  }
  #[doc = "source-name: TopLeftX"]
  pub unsafe fn set_top_left_x(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOP_LEFT_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: TopLeftY"]
  pub const TOP_LEFT_Y_OFFSET: usize = 4;
  #[doc = "source-name: TopLeftY"]
  pub unsafe fn top_left_y(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOP_LEFT_Y_OFFSET).cast())
  }
  #[doc = "source-name: TopLeftY"]
  pub unsafe fn set_top_left_y(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOP_LEFT_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: ViewportRect"]
  pub const VIEWPORT_RECT_OFFSET: usize = 4;
  #[doc = "source-name: ViewportRect"]
  pub unsafe fn viewport_rect(&self) -> crate::native::common::math::IntRectangle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIEWPORT_RECT_OFFSET).cast())
  }
  #[doc = "source-name: ViewportRect"]
  pub unsafe fn set_viewport_rect(&mut self, value: crate::native::common::math::IntRectangle) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIEWPORT_RECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderCommandViewport {
  #[doc = "source-name: RenderCommand.Type"]
  pub const BASE_RENDER_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: RenderCommand.Type"]
  pub unsafe fn base_render_command_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::kernel::RenderCommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RENDER_COMMAND_TYPE__OFFSET)
      .cast()
  }
}
