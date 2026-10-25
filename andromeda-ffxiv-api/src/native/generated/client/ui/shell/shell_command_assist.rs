// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShellCommandAssist {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandAssist {
  #[doc = "source-name: ShellCommandInterface"]
  pub const SHELL_COMMAND_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ShellCommandInterface"]
  pub unsafe fn shell_command_interface(&self) -> crate::native::component::shell::ShellCommandInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHELL_COMMAND_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ShellCommandInterface"]
  pub unsafe fn set_shell_command_interface(&mut self, value: crate::native::component::shell::ShellCommandInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHELL_COMMAND_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandAssist {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::shell::shell_command_assist_members::ShellCommandAssistVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::shell::shell_command_assist_members::ShellCommandAssistVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandAssist {
  #[doc = "source-name: ShellCommandInterface.VirtualTable"]
  pub const BASE_SHELL_COMMAND_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ShellCommandInterface.VirtualTable"]
  pub unsafe fn base_shell_command_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::shell::shell_command_interface_members::ShellCommandInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
