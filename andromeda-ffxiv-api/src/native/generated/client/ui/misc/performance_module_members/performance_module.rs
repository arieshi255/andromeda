// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PerformanceSetting1Flag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  #[doc = "source-name: AccentEachMeasure"]
  pub const ACCENT_EACH_MEASURE: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  #[doc = "source-name: AssignAllNotesToKeyboard"]
  pub const ASSIGN_ALL_NOTES_TO_KEYBOARD: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  #[doc = "source-name: ControllerMode"]
  pub const CONTROLLER_MODE: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  #[doc = "source-name: DisplayControlGuide"]
  pub const DISPLAY_CONTROL_GUIDE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  #[doc = "source-name: EnableCountIn"]
  pub const ENABLE_COUNT_IN: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  #[doc = "source-name: KeyboardMode"]
  pub const KEYBOARD_MODE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  #[doc = "source-name: MuteOtherPerformers"]
  pub const MUTE_OTHER_PERFORMERS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  #[doc = "source-name: PlaybackTypeAllMembers"]
  pub const PLAYBACK_TYPE_ALL_MEMBERS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting1Flag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PerformanceSetting2Flag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  #[doc = "source-name: DisplayMetronome"]
  pub const DISPLAY_METRONOME: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  #[doc = "source-name: SoundEffectsOnlyDuringCountIn"]
  pub const SOUND_EFFECTS_ONLY_DURING_COUNT_IN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  #[doc = "source-name: Unk128"]
  pub const UNK128: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  #[doc = "source-name: Unk16"]
  pub const UNK16: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  #[doc = "source-name: Unk32"]
  pub const UNK32: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  #[doc = "source-name: Unk64"]
  pub const UNK64: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  #[doc = "source-name: Unk8"]
  pub const UNK8: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PerformanceSetting2Flag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
