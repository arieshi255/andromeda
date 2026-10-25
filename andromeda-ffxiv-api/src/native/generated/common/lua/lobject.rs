// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.CClosure: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct CClosure;
pub struct CClosureView<'a> {
  bytes: &'a [u8]
}
impl<'a> CClosureView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _upvalue at source offset 40; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> CClosureView<'a> {
  pub fn _upvalue(&self) -> Option<crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(40..40 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field env at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> CClosureView<'a> {
  pub fn env(&self) -> Option<*mut crate::native::common::lua::Table> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field f at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> CClosureView<'a> {
  pub fn f(&self) -> Option<u64> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> CClosureView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gclist at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> CClosureView<'a> {
  pub fn gclist(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field isC at source offset 10; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> CClosureView<'a> {
  pub fn is_c(&self) -> Option<u8> {
    let bytes = self.bytes.get(10..10 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field nupvalues at source offset 11; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> CClosureView<'a> {
  pub fn nupvalues(&self) -> Option<u8> {
    let bytes = self.bytes.get(11..11 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.Closure: by-value-dependency:by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Closure;
pub struct ClosureView<'a> {
  bytes: &'a [u8]
}
impl<'a> ClosureView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field c at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ClosureView<'a> {
  pub fn c(&self) -> Option<crate::native::common::lua::CClosure> {
    let bytes = self.bytes.get(0..0 + 56)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field l at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ClosureView<'a> {
  pub fn l(&self) -> Option<crate::native::common::lua::LClosure> {
    let bytes = self.bytes.get(0..0 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct GCheader {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GCheader {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GCheaderBytes {
  pub __storage: [u8; 10]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GCheaderBytes {
  pub const SOURCE_EXTENT: usize = 10;
  pub const SOURCE_STRIDE: usize = 10;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GCheaderBytes {
  #[doc = "source-name: marked"]
  pub const MARKED_OFFSET: usize = 9;
  #[doc = "source-name: marked"]
  pub fn marked(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::MARKED_OFFSET..Self::MARKED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: marked"]
  pub fn set_marked(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::MARKED_OFFSET..Self::MARKED_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GCheaderBytes {
  #[doc = "source-name: next"]
  pub const NEXT_OFFSET: usize = 0;
  #[doc = "source-name: next"]
  pub fn next(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.__storage.get(Self::NEXT_OFFSET..Self::NEXT_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: next"]
  pub fn set_next(&mut self, value: *mut crate::native::common::lua::GCObject) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::NEXT_OFFSET..Self::NEXT_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GCheaderBytes {
  #[doc = "source-name: tt"]
  pub const TT_OFFSET: usize = 8;
  #[doc = "source-name: tt"]
  pub fn tt(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::TT_OFFSET..Self::TT_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: tt"]
  pub fn set_tt(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::TT_OFFSET..Self::TT_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.LClosure: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct LClosure;
pub struct LClosureView<'a> {
  bytes: &'a [u8]
}
impl<'a> LClosureView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _upvals at source offset 40; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> LClosureView<'a> {
  pub fn _upvals(&self) -> Option<*mut crate::native::common::lua::UpVal> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field env at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> LClosureView<'a> {
  pub fn env(&self) -> Option<*mut crate::native::common::lua::Table> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> LClosureView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gclist at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> LClosureView<'a> {
  pub fn gclist(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field isC at source offset 10; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> LClosureView<'a> {
  pub fn is_c(&self) -> Option<u8> {
    let bytes = self.bytes.get(10..10 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field nupvalues at source offset 11; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> LClosureView<'a> {
  pub fn nupvalues(&self) -> Option<u8> {
    let bytes = self.bytes.get(11..11 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field p at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> LClosureView<'a> {
  pub fn p(&self) -> Option<*mut crate::native::common::lua::Proto> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LocVar {
  #[doc = "source-name: varname"]
  pub varname: *mut crate::native::common::lua::TString,
  #[doc = "source-name: startpc"]
  pub startpc: i32,
  #[doc = "source-name: endpc"]
  pub endpc: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Node {
  #[doc = "source-name: i_val"]
  pub i_val: crate::native::common::lua::TValue,
  #[doc = "source-name: i_key"]
  pub i_key: crate::native::common::lua::TKey
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.Proto: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Proto;
pub struct ProtoView<'a> {
  bytes: &'a [u8]
}
impl<'a> ProtoView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field code at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn code(&self) -> Option<*mut u32> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gclist at source offset 104; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn gclist(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field is_vararg at source offset 114; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn is_vararg(&self) -> Option<u8> {
    let bytes = self.bytes.get(114..114 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field k at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn k(&self) -> Option<*mut crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field lastlinedefined at source offset 100; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn lastlinedefined(&self) -> Option<i32> {
    let bytes = self.bytes.get(100..100 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field linedefined at source offset 96; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn linedefined(&self) -> Option<i32> {
    let bytes = self.bytes.get(96..96 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field lineinfo at source offset 40; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn lineinfo(&self) -> Option<*mut i32> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field locvars at source offset 48; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn locvars(&self) -> Option<*mut crate::native::common::lua::LocVar> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field maxstacksize at source offset 115; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn maxstacksize(&self) -> Option<u8> {
    let bytes = self.bytes.get(115..115 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field numparams at source offset 113; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn numparams(&self) -> Option<u8> {
    let bytes = self.bytes.get(113..113 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field nups at source offset 112; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn nups(&self) -> Option<u8> {
    let bytes = self.bytes.get(112..112 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field p at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn p(&self) -> Option<*mut *mut crate::native::common::lua::Proto> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sizecode at source offset 80; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn sizecode(&self) -> Option<i32> {
    let bytes = self.bytes.get(80..80 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sizek at source offset 76; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn sizek(&self) -> Option<i32> {
    let bytes = self.bytes.get(76..76 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sizelineinfo at source offset 84; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn sizelineinfo(&self) -> Option<i32> {
    let bytes = self.bytes.get(84..84 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sizelocvars at source offset 92; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn sizelocvars(&self) -> Option<i32> {
    let bytes = self.bytes.get(92..92 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sizep at source offset 88; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn sizep(&self) -> Option<i32> {
    let bytes = self.bytes.get(88..88 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sizeupvalues at source offset 72; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn sizeupvalues(&self) -> Option<i32> {
    let bytes = self.bytes.get(72..72 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field source at source offset 64; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn source(&self) -> Option<*mut crate::native::common::lua::TString> {
    let bytes = self.bytes.get(64..64 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field upvalues at source offset 56; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> ProtoView<'a> {
  pub fn upvalues(&self) -> Option<*mut *mut crate::native::common::lua::TString> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TKey {
  #[doc = "source-name: tvk"]
  pub tvk: crate::native::common::lua::TValue,
  #[doc = "source-name: next"]
  pub next: *mut crate::native::common::lua::Node
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.TString: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct TString;
pub struct TStringView<'a> {
  bytes: &'a [u8]
}
impl<'a> TStringView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TStringView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field hash at source offset 12; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TStringView<'a> {
  pub fn hash(&self) -> Option<u32> {
    let bytes = self.bytes.get(12..12 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field len at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TStringView<'a> {
  pub fn len(&self) -> Option<u64> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field reserved at source offset 10; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TStringView<'a> {
  pub fn reserved(&self) -> Option<u8> {
    let bytes = self.bytes.get(10..10 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TValue {
  #[doc = "source-name: value"]
  pub value: crate::native::common::lua::Value,
  #[doc = "source-name: tt"]
  pub tt: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.Table: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Table;
pub struct TableView<'a> {
  bytes: &'a [u8]
}
impl<'a> TableView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field array at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn array(&self) -> Option<*mut crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field flags at source offset 10; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(10..10 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gclist at source offset 48; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn gclist(&self) -> Option<*mut crate::native::common::lua::GCObject> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field lastfree at source offset 40; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn lastfree(&self) -> Option<*mut crate::native::common::lua::Node> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field lsizenode at source offset 11; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn lsizenode(&self) -> Option<u8> {
    let bytes = self.bytes.get(11..11 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field metatable at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn metatable(&self) -> Option<*mut crate::native::common::lua::Table> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field node at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn node(&self) -> Option<*mut crate::native::common::lua::Node> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field sizearray at source offset 56; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> TableView<'a> {
  pub fn sizearray(&self) -> Option<i32> {
    let bytes = self.bytes.get(56..56 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.Udata: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Udata;
pub struct UdataView<'a> {
  bytes: &'a [u8]
}
impl<'a> UdataView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field env at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UdataView<'a> {
  pub fn env(&self) -> Option<*mut crate::native::common::lua::Table> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UdataView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field len at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UdataView<'a> {
  pub fn len(&self) -> Option<u64> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field metatable at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UdataView<'a> {
  pub fn metatable(&self) -> Option<*mut crate::native::common::lua::Table> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Lua.UpVal: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Lua.GCheader
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct UpVal;
pub struct UpValView<'a> {
  bytes: &'a [u8]
}
impl<'a> UpValView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field gch at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UpValView<'a> {
  pub fn gch(&self) -> Option<crate::native::common::lua::GCheaderBytes> {
    let bytes = self.bytes.get(0..0 + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field next at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UpValView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::lua::UpVal> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field prev at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UpValView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::lua::UpVal> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field v at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UpValView<'a> {
  pub fn v(&self) -> Option<*mut crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field value at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Lua/lobject.cs
impl<'a> UpValView<'a> {
  pub fn value(&self) -> Option<crate::native::common::lua::TValue> {
    let bytes = self.bytes.get(24..24 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Value {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Value {
  #[doc = "source-name: b"]
  pub const B_OFFSET: usize = 0;
  #[doc = "source-name: b"]
  pub unsafe fn b(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::B_OFFSET).cast())
  }
  #[doc = "source-name: b"]
  pub unsafe fn set_b(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::B_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Value {
  #[doc = "source-name: gc"]
  pub const GC_OFFSET: usize = 0;
  #[doc = "source-name: gc"]
  pub unsafe fn gc(&self) -> *mut crate::native::common::lua::GCObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GC_OFFSET).cast())
  }
  #[doc = "source-name: gc"]
  pub unsafe fn set_gc(&mut self, value: *mut crate::native::common::lua::GCObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Value {
  #[doc = "source-name: n"]
  pub const N_OFFSET: usize = 0;
  #[doc = "source-name: n"]
  pub unsafe fn n(&self) -> f64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::N_OFFSET).cast())
  }
  #[doc = "source-name: n"]
  pub unsafe fn set_n(&mut self, value: f64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::N_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Value {
  #[doc = "source-name: p"]
  pub const P_OFFSET: usize = 0;
  #[doc = "source-name: p"]
  pub unsafe fn p(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::P_OFFSET).cast())
  }
  #[doc = "source-name: p"]
  pub unsafe fn set_p(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::P_OFFSET).cast(), value);
  }
}
