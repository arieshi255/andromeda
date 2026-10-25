// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaSampleBlendJob {
  #[doc = "source-name: hkJob"]
  pub hk_job: crate::native::havok::common::base::thread::job_queue::hkJob,
  #[doc = "source-name: Skeleton"]
  pub skeleton: *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  #[doc = "source-name: ReferenceBones"]
  pub reference_bones: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  #[doc = "source-name: ReferenceFloats"]
  pub reference_floats: *mut f32,
  #[doc = "source-name: Bones"]
  pub bones: *mut crate::native::havok::animation::rig::hkaBone,
  #[doc = "source-name: ParentIndices"]
  pub parent_indices: *mut i16,
  #[doc = "source-name: Animations"]
  pub animations:
    *mut crate::native::havok::animation::playback::sample_and_blend::hka_sample_blend_job_members::SingleAnimation,
  #[doc = "source-name: BonesOut"]
  pub bones_out: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  #[doc = "source-name: FloatsOut"]
  pub floats_out: *mut f32,
  #[doc = "source-name: JobDoneNotifier"]
  pub job_done_notifier: crate::native::havok::animation::playback::multithreaded::hkaJobDoneNotifier,
  #[doc = "source-name: NumBones"]
  pub num_bones: i16,
  #[doc = "source-name: NumSkeletonBones"]
  pub num_skeleton_bones: i16,
  #[doc = "source-name: NumFloats"]
  pub num_floats: i32,
  #[doc = "source-name: ChunkBufferSize"]
  pub chunk_buffer_size: i32,
  #[doc = "source-name: ReferencePoseWeightThreshold"]
  pub reference_pose_weight_threshold: f32,
  #[doc = "source-name: NumAnimationsAllocated"]
  pub num_animations_allocated: u16,
  #[doc = "source-name: NumAnims"]
  pub num_anims: u16,
  #[doc = "source-name: ConvertToModel"]
  pub convert_to_model: u8,
  #[doc = "source-name: SampleOnly"]
  pub sample_only: u8,
  #[doc = "source-name: UseSlerpForQuantized"]
  pub use_slerp_for_quantized: u8,
  pub __tail: [u8; 1]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSampleBlendJob {
  #[doc = "source-name: hkJob.JobSubType"]
  pub const BASE_HK_JOB_JOB_SUB_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: hkJob.JobSubType"]
  pub unsafe fn base_hk_job_job_sub_type_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_JOB_JOB_SUB_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSampleBlendJob {
  #[doc = "source-name: hkJob.JobType"]
  pub const BASE_HK_JOB_JOB_TYPE_OFFSET: usize = 1;
  #[doc = "source-name: hkJob.JobType"]  pub unsafe fn base_hk_job_job_type_ptr(&self) -> *const crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobtype__byte{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_JOB_JOB_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSampleBlendJob {
  #[doc = "source-name: hkJob.Size"]
  pub const BASE_HK_JOB_SIZE_OFFSET: usize = 4;
  #[doc = "source-name: hkJob.Size"]
  pub unsafe fn base_hk_job_size_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_JOB_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSampleBlendJob {
  #[doc = "source-name: hkJob.SpuType"]
  pub const BASE_HK_JOB_SPU_TYPE_OFFSET: usize = 2;
  #[doc = "source-name: hkJob.SpuType"]  pub unsafe fn base_hk_job_spu_type_ptr(&self) -> *const crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobsputype__byte{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_JOB_SPU_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSampleBlendJob {
  #[doc = "source-name: hkJob.ThreadAffinity"]
  pub const BASE_HK_JOB_THREAD_AFFINITY_OFFSET: usize = 6;
  #[doc = "source-name: hkJob.ThreadAffinity"]
  pub unsafe fn base_hk_job_thread_affinity_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_JOB_THREAD_AFFINITY_OFFSET)
      .cast()
  }
}
