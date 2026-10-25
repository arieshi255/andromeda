// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct hkJob {
    #[doc = "source-name: JobSubType"]
    pub job_sub_type: u8,
    #[doc = "source-name: JobType"]
    pub job_type: crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobtype__byte,
    #[doc = "source-name: SpuType"]
    pub spu_type: crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_common_base_thread_jobqueue_hkjob_hkjobsputype__byte,
    pub __pad_0: [u8; 1],
    #[doc = "source-name: Size"]
    pub size: u16,
    #[doc = "source-name: ThreadAffinity"]
    pub thread_affinity: i16,
}
