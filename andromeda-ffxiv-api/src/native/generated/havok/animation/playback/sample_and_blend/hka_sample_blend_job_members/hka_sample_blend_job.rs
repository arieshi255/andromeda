// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SingleAnimation {
    #[doc = "source-name: FrameIndex"]
    pub frame_index: u32,
    #[doc = "source-name: FrameDelta"]
    pub frame_delta: f32,
    #[doc = "source-name: Weight"]
    pub weight: f32,
    #[doc = "source-name: Type"]
    pub type_: crate::native::havok::animation::animation::hka_animation_members::AnimationType,
    #[doc = "source-name: Chunks"]
    pub chunks: *mut u8,
    pub __pad_0: [u8; 328],
    #[doc = "source-name: NumChunks"]
    pub num_chunks: i32,
    #[doc = "source-name: Flags"]
    pub flags: crate::native::havok::common::base::types::hkFlags__ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob_singleanimation_sampleflags__int,
    #[doc = "source-name: NumBones"]
    pub num_bones: i32,
    #[doc = "source-name: NumFloats"]
    pub num_floats: i32,
    #[doc = "source-name: BonesOut"]
    pub bones_out: *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    #[doc = "source-name: FloatsOut"]
    pub floats_out: *mut f32,
    #[doc = "source-name: PartitionArray"]
    pub partition_array: *mut crate::native::havok::animation::rig::hka_skeleton_members::Partition,
    #[doc = "source-name: NumPartitions"]
    pub num_partitions: i16,
    pub __tail: [u8; 6],
}
