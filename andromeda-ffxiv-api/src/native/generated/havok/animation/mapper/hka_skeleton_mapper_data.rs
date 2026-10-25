// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaSkeletonMapperData {
    #[doc = "source-name: SkeletonA"]
    pub skeleton_a: crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaskeleton,
    #[doc = "source-name: SkeletonB"]
    pub skeleton_b: crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaskeleton,
    #[doc = "source-name: PartitionMap"]
    pub partition_map: crate::native::havok::common::base::container::array::hkArray__short,
    #[doc = "source-name: SimpleMappingPartitionRanges"]
    pub simple_mapping_partition_ranges: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_partitionmappingrange,
    #[doc = "source-name: ChainMappingPartitionRanges"]
    pub chain_mapping_partition_ranges: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_partitionmappingrange,
    #[doc = "source-name: SimpleMappings"]
    pub simple_mappings: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_simplemapping,
    #[doc = "source-name: ChainMappings"]
    pub chain_mappings: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_chainmapping,
    #[doc = "source-name: UnmappedBones"]
    pub unmapped_bones: crate::native::havok::common::base::container::array::hkArray__short,
    #[doc = "source-name: ExtractedMotionMapping"]
    pub extracted_motion_mapping: crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
    #[doc = "source-name: KeepUnmappedLocal"]
    pub keep_unmapped_local: u8,
    pub __pad_0: [u8; 3],
    #[doc = "source-name: Type"]
    pub type_: crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_mapper_hkaskeletonmapperdata_mappingtype__int,
}
