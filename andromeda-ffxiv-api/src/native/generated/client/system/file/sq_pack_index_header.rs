// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(4))]
pub struct SqPackIndexHeader {
  #[doc = "source-name: Size"]
  pub size: u32,
  #[doc = "source-name: Version"]
  pub version: u32,
  #[doc = "source-name: IndexDataOffset"]
  pub index_data_offset: u32,
  #[doc = "source-name: IndexDataSize"]
  pub index_data_size: u32,
  #[doc = "source-name: _indexDataHash"]
  pub _index_data_hash: [u8; 20],
  pub __pad_0: [u8; 44],
  #[doc = "source-name: NumberOfDataFile"]
  pub number_of_data_file: u32,
  #[doc = "source-name: SynonymDataOffset"]
  pub synonym_data_offset: u32,
  #[doc = "source-name: SynonymDataSize"]
  pub synonym_data_size: u32,
  #[doc = "source-name: _synonymDataHash"]
  pub _synonym_data_hash: [u8; 20],
  pub __pad_1: [u8; 44],
  #[doc = "source-name: EmptyBlockDataOffset"]
  pub empty_block_data_offset: u32,
  #[doc = "source-name: EmptyBlockDataSize"]
  pub empty_block_data_size: u32,
  #[doc = "source-name: _emptyBlockDataHash"]
  pub _empty_block_data_hash: [u8; 20],
  pub __pad_2: [u8; 44],
  #[doc = "source-name: DirIndexDataOffset"]
  pub dir_index_data_offset: u32,
  #[doc = "source-name: DirIndexDataSize"]
  pub dir_index_data_size: u32,
  #[doc = "source-name: _dirIndexDataHash"]
  pub _dir_index_data_hash: [u8; 20],
  pub __pad_3: [u8; 44],
  #[doc = "source-name: IndexType"]
  pub index_type: u32,
  #[doc = "source-name: Reserved"]
  pub reserved: *mut u8,
  pub __pad_4: [u8; 648],
  #[doc = "source-name: _selfHash"]
  pub _self_hash: [u8; 20],
  pub __tail: [u8; 44]
}
