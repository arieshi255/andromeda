// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ResourceCategory(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Bg"]
  pub const BG: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: BgCommon"]
  pub const BG_COMMON: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Chara"]
  pub const CHARA: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Common"]
  pub const COMMON: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Cut"]
  pub const CUT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Debug"]
  pub const DEBUG: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Exd"]
  pub const EXD: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: GameScript"]
  pub const GAME_SCRIPT: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: MaxCount"]
  pub const MAX_COUNT: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Music"]
  pub const MUSIC: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Shader"]
  pub const SHADER: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Sound"]
  pub const SOUND: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: SqpackTest"]
  pub const SQPACK_TEST: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Ui"]
  pub const UI: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: UiScript"]
  pub const UI_SCRIPT: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  #[doc = "source-name: Vfx"]
  pub const VFX: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ResourceCategory {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ResourceManager {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ResourceGraph"]
  pub resource_graph: *mut crate::native::client::system::resource::ResourceGraph,
  pub __tail: [u8; 5912]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::ResourceManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_98b96b02d1<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_98b96b02d10e>()?;
    __andromeda_prepared.revalidate(context)
  }
}