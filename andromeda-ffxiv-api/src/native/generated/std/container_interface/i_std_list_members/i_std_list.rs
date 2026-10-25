// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.STD.ContainerInterface.IStdList`1.Enumerator: missing-layout-oracle
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum Enumerator {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.STD.ContainerInterface.IStdList`1.Node: missing-layout-oracle
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum Node {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Node__ulong {
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::std::container_interface::i_std_list_members::Node__ulong,
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::std::container_interface::i_std_list_members::Node__ulong,
  #[doc = "source-name: Value"]
  pub value: u64
}
