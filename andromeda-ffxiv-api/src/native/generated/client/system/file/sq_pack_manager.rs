// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SqPackManager {
  #[doc = "source-name: FileManager"]
  pub file_manager: *mut crate::native::client::system::file::FileManager,
  #[doc = "source-name: IsLoaded"]
  pub is_loaded: u8,
  #[doc = "source-name: IsLoading"]
  pub is_loading: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: LoadedResourceCategory"]
  pub loaded_resource_category: crate::native::client::system::resource::ResourceCategory,
  #[doc = "source-name: LoadedExpansionId"]
  pub loaded_expansion_id: u32,
  #[doc = "source-name: IndexHeader"]
  pub index_header: crate::native::client::system::file::SqPackIndexHeader,
  #[doc = "source-name: SqPackHeader"]
  pub sq_pack_header: crate::native::client::system::file::SqPackHeader,
  #[doc = "source-name: ResourceCategory"]
  pub resource_category: crate::native::client::system::resource::ResourceCategory,
  #[doc = "source-name: ExpansionId"]
  pub expansion_id: u32,
  #[doc = "source-name: DataCount"]
  pub data_count: u32,
  #[doc = "source-name: SynonymDataCount"]
  pub synonym_data_count: u32,
  #[doc = "source-name: DirIndexDataCount"]
  pub dir_index_data_count: u32,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: FileSize"]
  pub file_size: u32,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: FilePath"]
  pub file_path: crate::native::client::system::file::FileAccessPath,
  #[doc = "source-name: IndexData"]
  pub index_data: *mut core::ffi::c_void,
  #[doc = "source-name: SynonymData"]
  pub synonym_data: *mut core::ffi::c_void,
  #[doc = "source-name: DirIndexData"]
  pub dir_index_data: *mut core::ffi::c_void,
  pub __pad_3: [u8; 32],
  #[doc = "source-name: _dataFiles"]
  pub _data_files: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_fileinterface; 10],
  #[doc = "source-name: IndexFile"]
  pub index_file: *mut crate::native::client::system::file::FileInterface,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: GetOffsetPtr"]
  pub get_offset_ptr: *mut core::ffi::c_void
}
