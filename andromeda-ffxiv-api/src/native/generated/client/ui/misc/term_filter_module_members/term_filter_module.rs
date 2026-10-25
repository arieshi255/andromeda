// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TermFilterChannelFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterChannelFlag {
  #[doc = "source-name: CustomEmotes"]
  pub const CUSTOM_EMOTES: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterChannelFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterChannelFlag {
  #[doc = "source-name: Say"]
  pub const SAY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterChannelFlag {
  #[doc = "source-name: Shout"]
  pub const SHOUT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterChannelFlag {
  #[doc = "source-name: Tell"]
  pub const TELL: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterChannelFlag {
  #[doc = "source-name: Yell"]
  pub const YELL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterChannelFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TermFilterEntry {
  #[doc = "source-name: _term"]
  pub _term: [u8; 31],
  #[doc = "source-name: ChannelFlag"]
  pub channel_flag: crate::native::client::ui::misc::term_filter_module_members::TermFilterChannelFlag
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TermFilterSetting(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterSetting {
  #[doc = "source-name: DisplayFilterNumber"]
  pub const DISPLAY_FILTER_NUMBER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterSetting {
  #[doc = "source-name: HideMessageEntirety"]
  pub const HIDE_MESSAGE_ENTIRETY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TermFilterSetting {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
