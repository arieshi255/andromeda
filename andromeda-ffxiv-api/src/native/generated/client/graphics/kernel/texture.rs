// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Texture {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::graphics::kernel::texture_members::TextureVirtualTable,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: Notifier"]
  pub notifier: crate::native::client::graphics::kernel::Notifier,
  #[doc = "source-name: ActualWidth"]
  pub actual_width: u32,
  #[doc = "source-name: ActualHeight"]
  pub actual_height: u32,
  #[doc = "source-name: AllocatedWidth"]
  pub allocated_width: u32,
  #[doc = "source-name: AllocatedHeight"]
  pub allocated_height: u32,
  #[doc = "source-name: Width3"]
  pub width3: u32,
  #[doc = "source-name: Height3"]
  pub height3: u32,
  #[doc = "source-name: Depth"]
  pub depth: u32,
  #[doc = "source-name: MipLevel"]
  pub mip_level: u8,
  #[doc = "source-name: Unk55"]
  pub unk55: u8,
  #[doc = "source-name: Unk56"]
  pub unk56: u8,
  #[doc = "source-name: Unk57"]
  pub unk57: u8,
  #[doc = "source-name: TextureFormat"]
  pub texture_format: crate::native::client::graphics::kernel::TextureFormat,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::graphics::kernel::TextureFlags,
  #[doc = "source-name: ArraySize"]
  pub array_size: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: D3D11Texture2D"]
  pub d3d11_texture2d: *mut core::ffi::c_void,
  #[doc = "source-name: D3D11ShaderResourceView"]
  pub d3d11_shader_resource_view: *mut core::ffi::c_void,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: MipRenderTargets"]
  pub mip_render_targets: *mut crate::native::client::graphics::kernel::TextureMipRenderTarget,
  pub __tail: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Texture {
  #[doc = "source-name: Notifier.Next"]
  pub const BASE_NOTIFIER_NEXT_OFFSET: usize = 40;
  #[doc = "source-name: Notifier.Next"]
  pub unsafe fn base_notifier_next_ptr(&self) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Texture {
  #[doc = "source-name: Notifier.NotifierBase"]
  pub const BASE_NOTIFIER_NOTIFIER_BASE_OFFSET: usize = 32;
  #[doc = "source-name: Notifier.NotifierBase"]
  pub unsafe fn base_notifier_notifier_base_ptr(&self) -> *const crate::native::client::graphics::kernel::NotifierBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_NOTIFIER_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Texture {
  #[doc = "source-name: Notifier.Prev"]
  pub const BASE_NOTIFIER_PREV_OFFSET: usize = 48;
  #[doc = "source-name: Notifier.Prev"]
  pub unsafe fn base_notifier_prev_ptr(&self) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_PREV_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Texture {
  #[doc = "source-name: Notifier.VirtualTable"]
  pub const BASE_NOTIFIER_VIRTUAL_TABLE_OFFSET: usize = 32;
  #[doc = "source-name: Notifier.VirtualTable"]
  pub unsafe fn base_notifier_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TextureFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: AlignedSize"]
  pub const ALIGNED_SIZE: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: CpuRead"]
  pub const CPU_READ: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: DiscardPerFrame"]
  pub const DISCARD_PER_FRAME: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: DiscardPerMap"]
  pub const DISCARD_PER_MAP: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: EdgeCulling"]
  pub const EDGE_CULLING: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: Immutable"]
  pub const IMMUTABLE: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: KeepCpuCopy"]
  pub const KEEP_CPU_COPY: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: LocationMain"]
  pub const LOCATION_MAIN: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: LocationOnion"]
  pub const LOCATION_ONION: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: Managed"]
  pub const MANAGED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: NoGpuRead"]
  pub const NO_GPU_READ: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: ReadWrite"]
  pub const READ_WRITE: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureDepthStencil"]
  pub const TEXTURE_DEPTH_STENCIL: Self = Self(2097152);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureNoSwizzle"]
  pub const TEXTURE_NO_SWIZZLE: Self = Self(2147483648);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureNoTiled"]
  pub const TEXTURE_NO_TILED: Self = Self(134217728);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureRenderTarget"]
  pub const TEXTURE_RENDER_TARGET: Self = Self(1048576);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureSwizzle"]
  pub const TEXTURE_SWIZZLE: Self = Self(67108864);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureType1D"]
  pub const TEXTURE_TYPE1D: Self = Self(4194304);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureType2D"]
  pub const TEXTURE_TYPE2D: Self = Self(8388608);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureType2DArray"]
  pub const TEXTURE_TYPE2D_ARRAY: Self = Self(268435456);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureType3D"]
  pub const TEXTURE_TYPE3D: Self = Self(16777216);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureTypeCube"]
  pub const TEXTURE_TYPE_CUBE: Self = Self(33554432);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureTypeCubeArray"]
  pub const TEXTURE_TYPE_CUBE_ARRAY: Self = Self(301989888);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: TextureTypeMask"]
  pub const TEXTURE_TYPE_MASK: Self = Self(331350016);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  #[doc = "source-name: UserManaged"]
  pub const USER_MANAGED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TextureFormat(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: A8_UNORM"]
  pub const A8_UNORM: Self = Self(4401);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: B4G4R4A4_UNORM"]
  pub const B4G4R4A4_UNORM: Self = Self(5184);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: B5G5R5A1_UNORM"]
  pub const B5G5R5A1_UNORM: Self = Self(5185);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: B8G8R8A8_UNORM"]
  pub const B8G8R8A8_UNORM: Self = Self(5200);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: B8G8R8X8_UNORM"]
  pub const B8G8R8X8_UNORM: Self = Self(5201);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: BC1_UNORM"]
  pub const BC1_UNORM: Self = Self(13344);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: BC2_UNORM"]
  pub const BC2_UNORM: Self = Self(13360);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: BC3_UNORM"]
  pub const BC3_UNORM: Self = Self(13361);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: BC4_UNORM"]
  pub const BC4_UNORM: Self = Self(24864);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: BC5_UNORM"]
  pub const BC5_UNORM: Self = Self(25136);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: BC6H_SF16"]
  pub const BC6H_SF16: Self = Self(25392);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: BC7_UNORM"]
  pub const BC7_UNORM: Self = Self(25650);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: D16_UNORM"]
  pub const D16_UNORM: Self = Self(16704);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: D16_UNORM_2"]
  pub const D16_UNORM_2: Self = Self(20800);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: D24_UNORM_S8_UINT"]
  pub const D24_UNORM_S8_UINT: Self = Self(16976);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: D24_UNORM_S8_UINT_2"]
  pub const D24_UNORM_S8_UINT_2: Self = Self(20816);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: D24_UNORM_S8_UINT_3"]
  pub const D24_UNORM_S8_UINT_3: Self = Self(33360);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: L8_UNORM"]
  pub const L8_UNORM: Self = Self(4400);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R10G10B10A2_UNORM"]
  pub const R10G10B10A2_UNORM: Self = Self(29776);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R10G10B10A2_UNORM_2"]
  pub const R10G10B10A2_UNORM_2: Self = Self(29520);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R11G11B10_FLOAT"]
  pub const R11G11B10_FLOAT: Self = Self(9040);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R16G16B16A16_FLOAT"]
  pub const R16G16B16A16_FLOAT: Self = Self(9312);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R16G16_FLOAT"]
  pub const R16G16_FLOAT: Self = Self(8784);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R16G16_UNORM"]
  pub const R16G16_UNORM: Self = Self(29264);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R16_FLOAT"]
  pub const R16_FLOAT: Self = Self(8512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R16_UINT"]
  pub const R16_UINT: Self = Self(4416);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R16_UNORM"]
  pub const R16_UNORM: Self = Self(28992);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R32G32B32A32_FLOAT"]
  pub const R32G32B32A32_FLOAT: Self = Self(9328);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R32G32_FLOAT"]
  pub const R32G32_FLOAT: Self = Self(8800);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R32_FLOAT"]
  pub const R32_FLOAT: Self = Self(8528);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R32_UINT"]
  pub const R32_UINT: Self = Self(4432);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R8G8_UNORM"]
  pub const R8G8_UNORM: Self = Self(4672);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R8_UINT"]
  pub const R8_UINT: Self = Self(4403);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  #[doc = "source-name: R8_UNORM"]
  pub const R8_UNORM: Self = Self(4402);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextureFormat {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextureMapResult {
  #[doc = "source-name: RowPitch"]
  pub row_pitch: u32,
  #[doc = "source-name: DepthPitch"]
  pub depth_pitch: u32,
  #[doc = "source-name: Data"]
  pub data: *mut core::ffi::c_void
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextureMipRenderTarget {
  #[doc = "source-name: D3D11RenderTargetViewOrDepthStencilView"]
  pub d3d11_render_target_view_or_depth_stencil_view: *mut core::ffi::c_void,
  pub __tail: [u8; 56]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: DecRef
  /// Generated native callable for DecRef.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dec_ref_d3f54ef951<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d3f54ef95106>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: GetDepthPitch
  /// Generated native callable for GetDepthPitch.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_depth_pitch_4420b14619<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4420b146190b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: GetRowPitch
  /// Generated native callable for GetRowPitch.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_row_pitch_f8c817658d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f8c817658db1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: IncRef
  /// Generated native callable for IncRef.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn inc_ref_71afdac622<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_71afdac62288>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: InitializeContents
  /// Generated native callable for InitializeContents.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_contents_6dab33ea76<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    contents: *mut core::ffi::c_void
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6dab33ea7618>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, contents) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: Map2D
  /// Generated native callable for Map2D.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn map2d_684b0af8da<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32,
    result: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_684b0af8da55>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::graphics::kernel::TextureMapResult
      ) -> *mut core::ffi::c_void = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: Map2DArray
  /// Generated native callable for Map2DArray.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn map2d_array_6a84a77949<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32,
    array_slice: u32,
    result: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6a84a77949c9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        u32,
        *mut crate::native::client::graphics::kernel::TextureMapResult
      ) -> *mut core::ffi::c_void = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level, array_slice, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: Map3D
  /// Generated native callable for Map3D.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn map3d_1998b5c478<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32,
    result: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1998b5c4788e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::graphics::kernel::TextureMapResult
      ) -> *mut core::ffi::c_void = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: MapCube
  /// Generated native callable for MapCube.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn map_cube_c3aeb7692a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32,
    face_index: u32,
    result: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c3aeb7692a7c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        u32,
        *mut crate::native::client::graphics::kernel::TextureMapResult
      ) -> *mut core::ffi::c_void = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level, face_index, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: MapCubeArray
  /// Generated native callable for MapCubeArray.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn map_cube_array_0c96947f28<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32,
    cube_index: u32,
    face_index: u32,
    result: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0c96947f288a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        u32,
        u32,
        *mut crate::native::client::graphics::kernel::TextureMapResult
      ) -> *mut core::ffi::c_void = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level, cube_index, face_index, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: Unmap2D
  /// Generated native callable for Unmap2D.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unmap2d_a3d6f603c6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a3d6f603c638>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: Unmap2DArray
  /// Generated native callable for Unmap2DArray.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unmap2d_array_01157e28a1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32,
    array_slice: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_01157e28a167>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level, array_slice) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: Unmap3D
  /// Generated native callable for Unmap3D.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unmap3d_adb5e334a1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_adb5e334a12a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: UnmapCube
  /// Generated native callable for UnmapCube.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unmap_cube_67e760bbe8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32,
    face_index: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_67e760bbe854>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level, face_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::kernel::Texture {
  /// source-name: UnmapCubeArray
  /// Generated native callable for UnmapCubeArray.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unmap_cube_array_3a9a673507<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    mip_level: u32,
    cube_index: u32,
    face_index: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3a9a6735079c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, mip_level, cube_index, face_index) });
    }
  }
}