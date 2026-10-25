// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Alarm {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ClockTime"]
  pub clock_time: crate::native::client::ui::agent::AlarmClockTime,
  #[doc = "source-name: Index"]
  pub index: u8,
  #[doc = "source-name: Hour"]
  pub hour: u8,
  #[doc = "source-name: Minute"]
  pub minute: u8,
  #[doc = "source-name: Reminder"]
  pub reminder: u8,
  #[doc = "source-name: SoundEffect"]
  pub sound_effect: crate::native::client::ui::agent::AlarmSoundEffect,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Timestamp"]
  pub timestamp: i32,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::agent::AlarmFlag,
  pub __tail: [u8; 7]
}
