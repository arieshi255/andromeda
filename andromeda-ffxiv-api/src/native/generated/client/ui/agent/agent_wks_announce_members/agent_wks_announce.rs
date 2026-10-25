// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AnnounceData {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: EmergencyInfoRowId"]
  pub emergency_info_row_id: u8,
  #[doc = "source-name: EmergencyInfoSubRowId"]
  pub emergency_info_sub_row_id: u8,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: _emergencyProgress"]
  pub _emergency_progress: [u32; 2],
  pub __pad_2: [u8; 4],
  #[doc = "source-name: FormattedString"]
  pub formatted_string: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _emergencyProgressRequired"]
  pub _emergency_progress_required: [u32; 2],
  #[doc = "source-name: UnkFloat88"]
  pub unk_float88: f32,
  #[doc = "source-name: EndTime"]
  pub end_time: u32,
  #[doc = "source-name: ClassJobTypeFlags"]
  pub class_job_type_flags: u32,
  #[doc = "source-name: StateProgress"]
  pub state_progress: u32,
  #[doc = "source-name: Unk98"]
  pub unk98: u32,
  #[doc = "source-name: DevGrade"]
  pub dev_grade: u32,
  #[doc = "source-name: State"]
  pub state: u8,
  #[doc = "source-name: AddonState"]
  pub addon_state: u8,
  #[doc = "source-name: HasUpdate"]
  pub has_update: u8,
  pub __tail: [u8; 5]
}
