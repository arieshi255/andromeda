// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Noun {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::component::text::localize_members::noun_members::NounVirtualTable,
  #[doc = "source-name: RowSheet"]
  pub row_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: AttributiveSheet"]
  pub attributive_sheet: *mut crate::native::common::component::excel::ExcelSheet
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NounDe {
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: AttributiveRow24"]
  pub const ATTRIBUTIVE_ROW24_OFFSET: usize = 40;
  #[doc = "source-name: AttributiveRow24"]
  pub unsafe fn attributive_row24(&self) -> *mut crate::native::component::excel::IExcelRowWrapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTRIBUTIVE_ROW24_OFFSET).cast())
  }
  #[doc = "source-name: AttributiveRow24"]
  pub unsafe fn set_attributive_row24(&mut self, value: *mut crate::native::component::excel::IExcelRowWrapper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTRIBUTIVE_ROW24_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: AttributiveRow25"]
  pub const ATTRIBUTIVE_ROW25_OFFSET: usize = 48;
  #[doc = "source-name: AttributiveRow25"]
  pub unsafe fn attributive_row25(&self) -> *mut crate::native::component::excel::IExcelRowWrapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTRIBUTIVE_ROW25_OFFSET).cast())
  }
  #[doc = "source-name: AttributiveRow25"]
  pub unsafe fn set_attributive_row25(&mut self, value: *mut crate::native::component::excel::IExcelRowWrapper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTRIBUTIVE_ROW25_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: AttributiveRow26"]
  pub const ATTRIBUTIVE_ROW26_OFFSET: usize = 56;
  #[doc = "source-name: AttributiveRow26"]
  pub unsafe fn attributive_row26(&self) -> *mut crate::native::component::excel::IExcelRowWrapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTRIBUTIVE_ROW26_OFFSET).cast())
  }
  #[doc = "source-name: AttributiveRow26"]
  pub unsafe fn set_attributive_row26(&mut self, value: *mut crate::native::component::excel::IExcelRowWrapper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTRIBUTIVE_ROW26_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: AttributiveRow37"]
  pub const ATTRIBUTIVE_ROW37_OFFSET: usize = 64;
  #[doc = "source-name: AttributiveRow37"]
  pub unsafe fn attributive_row37(&self) -> *mut crate::native::component::excel::IExcelRowWrapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTRIBUTIVE_ROW37_OFFSET).cast())
  }
  #[doc = "source-name: AttributiveRow37"]
  pub unsafe fn set_attributive_row37(&mut self, value: *mut crate::native::component::excel::IExcelRowWrapper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTRIBUTIVE_ROW37_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: AttributiveRow38"]
  pub const ATTRIBUTIVE_ROW38_OFFSET: usize = 72;
  #[doc = "source-name: AttributiveRow38"]
  pub unsafe fn attributive_row38(&self) -> *mut crate::native::component::excel::IExcelRowWrapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTRIBUTIVE_ROW38_OFFSET).cast())
  }
  #[doc = "source-name: AttributiveRow38"]
  pub unsafe fn set_attributive_row38(&mut self, value: *mut crate::native::component::excel::IExcelRowWrapper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTRIBUTIVE_ROW38_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: AttributiveRow39"]
  pub const ATTRIBUTIVE_ROW39_OFFSET: usize = 80;
  #[doc = "source-name: AttributiveRow39"]
  pub unsafe fn attributive_row39(&self) -> *mut crate::native::component::excel::IExcelRowWrapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTRIBUTIVE_ROW39_OFFSET).cast())
  }
  #[doc = "source-name: AttributiveRow39"]
  pub unsafe fn set_attributive_row39(&mut self, value: *mut crate::native::component::excel::IExcelRowWrapper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTRIBUTIVE_ROW39_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: Noun"]
  pub const NOUN_OFFSET: usize = 0;
  #[doc = "source-name: Noun"]
  pub unsafe fn noun(&self) -> crate::native::component::text::localize_members::Noun {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOUN_OFFSET).cast())
  }
  #[doc = "source-name: Noun"]
  pub unsafe fn set_noun(&mut self, value: crate::native::component::text::localize_members::Noun) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NOUN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: Offsets"]
  pub const OFFSETS_OFFSET: usize = 32;
  #[doc = "source-name: Offsets"]
  pub unsafe fn offsets(
    &self
  ) -> *mut crate::native::component::text::localize_members::noun_de_members::NounDeOffsets {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OFFSETS_OFFSET).cast())
  }
  #[doc = "source-name: Offsets"]
  pub unsafe fn set_offsets(
    &mut self,
    value: *mut crate::native::component::text::localize_members::noun_de_members::NounDeOffsets
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OFFSETS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::text::localize_members::noun_de_members::NounDeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::text::localize_members::noun_de_members::NounDeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: Noun.AttributiveSheet"]
  pub const BASE_NOUN_ATTRIBUTIVE_SHEET_OFFSET: usize = 16;
  #[doc = "source-name: Noun.AttributiveSheet"]
  pub unsafe fn base_noun_attributive_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_ATTRIBUTIVE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: Noun.RowSheet"]
  pub const BASE_NOUN_ROW_SHEET_OFFSET: usize = 8;
  #[doc = "source-name: Noun.RowSheet"]
  pub unsafe fn base_noun_row_sheet_ptr(&self) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_ROW_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounDe {
  #[doc = "source-name: Noun.VirtualTable"]
  pub const BASE_NOUN_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Noun.VirtualTable"]
  pub unsafe fn base_noun_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::text::localize_members::noun_members::NounVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NounEn {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounEn {
  #[doc = "source-name: Noun"]
  pub const NOUN_OFFSET: usize = 0;
  #[doc = "source-name: Noun"]
  pub unsafe fn noun(&self) -> crate::native::component::text::localize_members::Noun {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOUN_OFFSET).cast())
  }
  #[doc = "source-name: Noun"]
  pub unsafe fn set_noun(&mut self, value: crate::native::component::text::localize_members::Noun) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NOUN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounEn {
  #[doc = "source-name: Offsets"]
  pub const OFFSETS_OFFSET: usize = 32;
  #[doc = "source-name: Offsets"]
  pub unsafe fn offsets(
    &self
  ) -> *mut crate::native::component::text::localize_members::noun_en_members::NounEnOffsets {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OFFSETS_OFFSET).cast())
  }
  #[doc = "source-name: Offsets"]
  pub unsafe fn set_offsets(
    &mut self,
    value: *mut crate::native::component::text::localize_members::noun_en_members::NounEnOffsets
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OFFSETS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounEn {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::text::localize_members::noun_en_members::NounEnVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::text::localize_members::noun_en_members::NounEnVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounEn {
  #[doc = "source-name: Noun.AttributiveSheet"]
  pub const BASE_NOUN_ATTRIBUTIVE_SHEET_OFFSET: usize = 16;
  #[doc = "source-name: Noun.AttributiveSheet"]
  pub unsafe fn base_noun_attributive_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_ATTRIBUTIVE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounEn {
  #[doc = "source-name: Noun.RowSheet"]
  pub const BASE_NOUN_ROW_SHEET_OFFSET: usize = 8;
  #[doc = "source-name: Noun.RowSheet"]
  pub unsafe fn base_noun_row_sheet_ptr(&self) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_ROW_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounEn {
  #[doc = "source-name: Noun.VirtualTable"]
  pub const BASE_NOUN_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Noun.VirtualTable"]
  pub unsafe fn base_noun_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::text::localize_members::noun_members::NounVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NounFr {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounFr {
  #[doc = "source-name: Noun"]
  pub const NOUN_OFFSET: usize = 0;
  #[doc = "source-name: Noun"]
  pub unsafe fn noun(&self) -> crate::native::component::text::localize_members::Noun {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOUN_OFFSET).cast())
  }
  #[doc = "source-name: Noun"]
  pub unsafe fn set_noun(&mut self, value: crate::native::component::text::localize_members::Noun) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NOUN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounFr {
  #[doc = "source-name: Offsets"]
  pub const OFFSETS_OFFSET: usize = 32;
  #[doc = "source-name: Offsets"]
  pub unsafe fn offsets(
    &self
  ) -> *mut crate::native::component::text::localize_members::noun_fr_members::NounFrOffsets {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OFFSETS_OFFSET).cast())
  }
  #[doc = "source-name: Offsets"]
  pub unsafe fn set_offsets(
    &mut self,
    value: *mut crate::native::component::text::localize_members::noun_fr_members::NounFrOffsets
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OFFSETS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounFr {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::text::localize_members::noun_fr_members::NounFrVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::text::localize_members::noun_fr_members::NounFrVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounFr {
  #[doc = "source-name: Noun.AttributiveSheet"]
  pub const BASE_NOUN_ATTRIBUTIVE_SHEET_OFFSET: usize = 16;
  #[doc = "source-name: Noun.AttributiveSheet"]
  pub unsafe fn base_noun_attributive_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_ATTRIBUTIVE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounFr {
  #[doc = "source-name: Noun.RowSheet"]
  pub const BASE_NOUN_ROW_SHEET_OFFSET: usize = 8;
  #[doc = "source-name: Noun.RowSheet"]
  pub unsafe fn base_noun_row_sheet_ptr(&self) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_ROW_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounFr {
  #[doc = "source-name: Noun.VirtualTable"]
  pub const BASE_NOUN_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Noun.VirtualTable"]
  pub unsafe fn base_noun_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::text::localize_members::noun_members::NounVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NounJa {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounJa {
  #[doc = "source-name: Noun"]
  pub const NOUN_OFFSET: usize = 0;
  #[doc = "source-name: Noun"]
  pub unsafe fn noun(&self) -> crate::native::component::text::localize_members::Noun {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOUN_OFFSET).cast())
  }
  #[doc = "source-name: Noun"]
  pub unsafe fn set_noun(&mut self, value: crate::native::component::text::localize_members::Noun) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NOUN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounJa {
  #[doc = "source-name: Offsets"]
  pub const OFFSETS_OFFSET: usize = 32;
  #[doc = "source-name: Offsets"]
  pub unsafe fn offsets(
    &self
  ) -> *mut crate::native::component::text::localize_members::noun_ja_members::NounJaOffsets {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OFFSETS_OFFSET).cast())
  }
  #[doc = "source-name: Offsets"]
  pub unsafe fn set_offsets(
    &mut self,
    value: *mut crate::native::component::text::localize_members::noun_ja_members::NounJaOffsets
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OFFSETS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounJa {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::text::localize_members::noun_ja_members::NounJaVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::text::localize_members::noun_ja_members::NounJaVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounJa {
  #[doc = "source-name: Noun.AttributiveSheet"]
  pub const BASE_NOUN_ATTRIBUTIVE_SHEET_OFFSET: usize = 16;
  #[doc = "source-name: Noun.AttributiveSheet"]
  pub unsafe fn base_noun_attributive_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_ATTRIBUTIVE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounJa {
  #[doc = "source-name: Noun.RowSheet"]
  pub const BASE_NOUN_ROW_SHEET_OFFSET: usize = 8;
  #[doc = "source-name: Noun.RowSheet"]
  pub unsafe fn base_noun_row_sheet_ptr(&self) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_ROW_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NounJa {
  #[doc = "source-name: Noun.VirtualTable"]
  pub const BASE_NOUN_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Noun.VirtualTable"]
  pub unsafe fn base_noun_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::text::localize_members::noun_members::NounVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOUN_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NounParams {
  #[doc = "source-name: SheetName"]
  pub sheet_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: OffsetIndex"]
  pub offset_index: i32,
  #[doc = "source-name: RowId"]
  pub row_id: i32,
  #[doc = "source-name: Quantity"]
  pub quantity: i32,
  #[doc = "source-name: ArticleType"]
  pub article_type: i32,
  #[doc = "source-name: GrammaticalCase"]
  pub grammatical_case: i32,
  #[doc = "source-name: LinkMarker"]
  pub link_marker: i8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::text::localize_members::Noun {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_fcb667bc91<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::component::text::localize_members::Noun, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fcb667bc91dc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::component::text::localize_members::Noun = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::text::localize_members::Noun {
  /// source-name: GetColumnOffset
  /// Generated native callable for GetColumnOffset.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_column_offset_b9e338c350<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    sheet_name: *mut crate::native::client::system::string::Utf8String
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b9e338c3506c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, sheet_name) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::text::localize_members::Noun {
  /// source-name: Resolve
  /// Generated native callable for Resolve.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn resolve_bdad795339<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    noun_params: *mut crate::native::component::text::localize_members::NounParams,
    out_string: *mut crate::native::client::system::string::Utf8String
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bdad795339ca>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::text::localize_members::NounParams,
        *mut crate::native::client::system::string::Utf8String
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, noun_params, out_string) });
    }
  }
}