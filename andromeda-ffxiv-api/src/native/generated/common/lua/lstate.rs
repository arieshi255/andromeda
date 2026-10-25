// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CallInfo {
  #[doc = "source-name: _base"]
  pub _base: *mut crate::native::common::lua::TValue,
  #[doc = "source-name: func"]
  pub func: *mut crate::native::common::lua::TValue,
  #[doc = "source-name: top"]
  pub top: *mut crate::native::common::lua::TValue,
  #[doc = "source-name: savedpc"]
  pub savedpc: *mut u32,
  #[doc = "source-name: nresults"]
  pub nresults: i32,
  #[doc = "source-name: tailcalls"]
  pub tailcalls: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.GCObject: by-value-dependency:by-value-dependency:by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct GCObject;
pub struct GCObjectView<'a> {
  bytes: &'a [u8]
}
impl<'a> GCObjectView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field cl at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> GCObjectView<'a> {
  pub fn cl(&self) -> Option<crate::native::common::lua::Closure> {
    let bytes = self.bytes.get(0..0 + 56)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> GCObjectView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field h at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> GCObjectView<'a> {
  pub fn h(&self) -> Option<crate::native::common::lua::Table> {
    let bytes = self.bytes.get(0..0 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field p at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> GCObjectView<'a> {
  pub fn p(&self) -> Option<crate::native::common::lua::Proto> {
    let bytes = self.bytes.get(0..0 + 120)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field th at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> GCObjectView<'a> {
  pub fn th(&self) -> Option<crate::native::common::lua::lua_State> {
    let bytes = self.bytes.get(0..0 + 184)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ts at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> GCObjectView<'a> {
  pub fn ts(&self) -> Option<crate::native::common::lua::TString> {
    let bytes = self.bytes.get(0..0 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field u at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> GCObjectView<'a> {
  pub fn u(&self) -> Option<crate::native::common::lua::Udata> {
    let bytes = self.bytes.get(0..0 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field uv at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> GCObjectView<'a> {
  pub fn uv(&self) -> Option<crate::native::common::lua::UpVal> {
    let bytes = self.bytes.get(0..0 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.LG: by-value-dependency:by-value-dependency:by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct LG;
pub struct LGView<'a> {
  bytes: &'a [u8]
}
impl<'a> LGView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field g at source offset 184; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> LGView<'a> {
  pub fn g(&self) -> Option<crate::native::common::lua::global_State> {
    let bytes = self.bytes.get(184..184 + 432)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field l at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> LGView<'a> {
  pub fn l(&self) -> Option<crate::native::common::lua::lua_State> {
    let bytes = self.bytes.get(0..0 + 184)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.global_State: by-value-dependency:by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct global_State;
pub struct global_StateView<'a> {
  bytes: &'a [u8]
}
impl<'a> global_StateView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field GCthreshold at source offset 112; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn g_cthreshold(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _mt at source offset 224; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn _mt(&self) -> Option<[crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_lua_table; 9]> {
    let bytes = self.bytes.get(224..224 + 72)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _tmname at source offset 296; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn _tmname(&self) -> Option<[crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_lua_tstring; 17]> {
    let bytes = self.bytes.get(296..296 + 136)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field buff at source offset 88; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn buff(&self) -> Option<crate::native::common::lua::Mbuffer> {
    let bytes = self.bytes.get(88..88 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field currentwhite at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn currentwhite(&self) -> Option<u8> {
    let bytes = self.bytes.get(32..32 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field estimate at source offset 128; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn estimate(&self) -> Option<u64> {
    let bytes = self.bytes.get(128..128 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field frealloc at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn frealloc(&self) -> Option<u64> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gcdept at source offset 136; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn gcdept(&self) -> Option<u64> {
    let bytes = self.bytes.get(136..136 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gcpause at source offset 144; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn gcpause(&self) -> Option<i32> {
    let bytes = self.bytes.get(144..144 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gcstate at source offset 33; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn gcstate(&self) -> Option<u8> {
    let bytes = self.bytes.get(33..33 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gcstepmul at source offset 148; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn gcstepmul(&self) -> Option<i32> {
    let bytes = self.bytes.get(148..148 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gray at source offset 56; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn gray(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field grayagain at source offset 64; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn grayagain(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(64..64 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field l_registry at source offset 160; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn l_registry(&self) -> Option<crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(160..160 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field mainthread at source offset 176; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn mainthread(&self) -> Option<*mut crate::native::common::lua::lua_State> {
    let bytes = self.bytes.get(176..176 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field panic at source offset 152; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn panic(&self) -> Option<u64> {
    let bytes = self.bytes.get(152..152 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field rootgc at source offset 40; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn rootgc(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field strt at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn strt(&self) -> Option<crate::native::common::lua::stringtable> {
    let bytes = self.bytes.get(0..0 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sweepgc at source offset 48; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn sweepgc(&self) -> Option<*mut *mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sweepstrgc at source offset 36; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn sweepstrgc(&self) -> Option<i32> {
    let bytes = self.bytes.get(36..36 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field tmudata at source offset 80; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn tmudata(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(80..80 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field totalbytes at source offset 120; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn totalbytes(&self) -> Option<u64> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ud at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn ud(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field uvhead at source offset 184; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn uvhead(&self) -> Option<crate::native::common::lua::UpVal> {
    let bytes = self.bytes.get(184..184 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field weak at source offset 72; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> global_StateView<'a> {
  pub fn weak(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.lua_State: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct lua_State;
pub struct lua_StateView<'a> {
  bytes: &'a [u8]
}
impl<'a> lua_StateView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _base at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn _base(&self) -> Option<*mut crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field allowhook at source offset 101; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn allowhook(&self) -> Option<u8> {
    let bytes = self.bytes.get(101..101 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field baseCcalls at source offset 98; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn base_ccalls(&self) -> Option<u16> {
    let bytes = self.bytes.get(98..98 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field base_ci at source offset 80; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn base_ci(&self) -> Option<*mut crate::native::common::lua::CallInfo> {
    let bytes = self.bytes.get(80..80 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field basehookcount at source offset 104; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn basehookcount(&self) -> Option<i32> {
    let bytes = self.bytes.get(104..104 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ci at source offset 40; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn ci(&self) -> Option<*mut crate::native::common::lua::CallInfo> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field end_ci at source offset 72; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn end_ci(&self) -> Option<*mut crate::native::common::lua::CallInfo> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field env at source offset 136; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn env(&self) -> Option<crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(136..136 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field errfunc at source offset 176; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn errfunc(&self) -> Option<i64> {
    let bytes = self.bytes.get(176..176 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field errorJmp at source offset 168; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn error_jmp(&self) -> Option<*mut crate::native::common::lua::lua_longjmp> {
    let bytes = self.bytes.get(168..168 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gclist at source offset 160; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn gclist(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(160..160 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field hook at source offset 112; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn hook(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field hookcount at source offset 108; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn hookcount(&self) -> Option<i32> {
    let bytes = self.bytes.get(108..108 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field hookmask at source offset 100; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn hookmask(&self) -> Option<u8> {
    let bytes = self.bytes.get(100..100 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field l_G at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn l_g(&self) -> Option<*mut crate::native::common::lua::global_State> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field l_gt at source offset 120; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn l_gt(&self) -> Option<crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(120..120 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field nCcalls at source offset 96; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn n_ccalls(&self) -> Option<u16> {
    let bytes = self.bytes.get(96..96 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field openupval at source offset 152; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn openupval(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(152..152 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field savedpc at source offset 48; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn savedpc(&self) -> Option<*mut u32> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field size_ci at source offset 92; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn size_ci(&self) -> Option<i32> {
    let bytes = self.bytes.get(92..92 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field stack at source offset 64; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn stack(&self) -> Option<*mut crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(64..64 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field stack_last at source offset 56; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn stack_last(&self) -> Option<*mut crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field stacksize at source offset 88; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn stacksize(&self) -> Option<i32> {
    let bytes = self.bytes.get(88..88 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field status at source offset 10; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn status(&self) -> Option<u8> {
    let bytes = self.bytes.get(10..10 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field top at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lstate.cs
impl<'a> lua_StateView<'a> {
  pub fn top(&self) -> Option<*mut crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct stringtable {
  #[doc = "source-name: hash"]
  pub hash: *mut *mut crate::native::common::lua::GCObject,
  #[doc = "source-name: nuse"]
  pub nuse: u32,
  #[doc = "source-name: size"]
  pub size: i32
}
