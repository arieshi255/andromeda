// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkUICommand {
  #[doc = "source-name: Type"]
  pub type_: crate::native::component::gui::AtkUICommandType,
  #[doc = "source-name: Format"]
  pub format: crate::native::component::gui::AtkUICommandFormat,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUICommandClipMask {
  #[doc = "source-name: AtkUICommand"]
  pub atk_ui_command: crate::native::component::gui::AtkUICommand,
  #[doc = "source-name: Flags"]
  pub flags: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: MaskTexture"]
  pub mask_texture: *mut crate::native::client::graphics::kernel::Texture,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: Transform"]
  pub transform: crate::native::common::math::Matrix4x4
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandClipMask {
  #[doc = "source-name: AtkUICommand.Format"]
  pub const BASE_ATK_UI_COMMAND_FORMAT_OFFSET: usize = 4;
  #[doc = "source-name: AtkUICommand.Format"]
  pub unsafe fn base_atk_ui_command_format_ptr(&self) -> *const crate::native::component::gui::AtkUICommandFormat {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UI_COMMAND_FORMAT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandClipMask {
  #[doc = "source-name: AtkUICommand.Type"]
  pub const BASE_ATK_UI_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: AtkUICommand.Type"]
  pub unsafe fn base_atk_ui_command_type__ptr(&self) -> *const crate::native::component::gui::AtkUICommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UI_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUICommandDraw {
  #[doc = "source-name: AtkUICommand"]
  pub atk_ui_command: crate::native::component::gui::AtkUICommand,
  #[doc = "source-name: BlendState"]
  pub blend_state: crate::native::client::graphics::kernel::PackedBlendStateDesc,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Texture"]
  pub texture: *mut crate::native::client::graphics::kernel::Texture,
  #[doc = "source-name: Unk18"]
  pub unk18: u32,
  #[doc = "source-name: Unk1C"]
  pub unk1c: u32,
  #[doc = "source-name: VertexCount"]
  pub vertex_count: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: VertexData"]
  pub vertex_data: *mut core::ffi::c_void,
  #[doc = "source-name: Unk30"]
  pub unk30: u32,
  pub __tail: [u8; 12]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandDraw {
  #[doc = "source-name: AtkUICommand.Format"]
  pub const BASE_ATK_UI_COMMAND_FORMAT_OFFSET: usize = 4;
  #[doc = "source-name: AtkUICommand.Format"]
  pub unsafe fn base_atk_ui_command_format_ptr(&self) -> *const crate::native::component::gui::AtkUICommandFormat {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UI_COMMAND_FORMAT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandDraw {
  #[doc = "source-name: AtkUICommand.Type"]
  pub const BASE_ATK_UI_COMMAND_TYPE__OFFSET: usize = 0;
  #[doc = "source-name: AtkUICommand.Type"]
  pub unsafe fn base_atk_ui_command_type__ptr(&self) -> *const crate::native::component::gui::AtkUICommandType {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UI_COMMAND_TYPE__OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUICommandEntry {
  #[doc = "source-name: SortKey"]
  pub sort_key: u32,
  #[doc = "source-name: Unk04"]
  pub unk04: u32,
  #[doc = "source-name: Command"]
  pub command: *mut crate::native::component::gui::AtkUICommand
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkUICommandFormat(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandFormat {
  #[doc = "source-name: ClipMask"]
  pub const CLIP_MASK: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandFormat {
  #[doc = "source-name: Default"]
  pub const DEFAULT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandFormat {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkUICommandType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  #[doc = "source-name: ClipMask"]
  pub const CLIP_MASK: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  #[doc = "source-name: ClipRect"]
  pub const CLIP_RECT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  #[doc = "source-name: DrawLineList"]
  pub const DRAW_LINE_LIST: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  #[doc = "source-name: DrawLineStrip"]
  pub const DRAW_LINE_STRIP: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  #[doc = "source-name: DrawQuadList"]
  pub const DRAW_QUAD_LIST: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  #[doc = "source-name: DrawTriangleFan"]
  pub const DRAW_TRIANGLE_FAN: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  #[doc = "source-name: DrawTriangleList"]
  pub const DRAW_TRIANGLE_LIST: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  #[doc = "source-name: DrawTriangleStrip"]
  pub const DRAW_TRIANGLE_STRIP: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUICommandType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
