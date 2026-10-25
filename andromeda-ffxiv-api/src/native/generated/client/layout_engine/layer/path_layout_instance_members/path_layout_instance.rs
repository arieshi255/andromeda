// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ControlPointData {
    pub __pad_0: [u8; 22],
    #[doc = "source-name: Unk16"]
    pub unk16: u16,
    #[doc = "source-name: ControlPoints"]
    pub control_points: *mut crate::native::client::layout_engine::layer::path_layout_instance_members::control_point_data_members::ControlPoint,
    #[doc = "source-name: Count"]
    pub count: i16,
    #[doc = "source-name: Unk22"]
    pub unk22: u8,
    pub __pad_1: [u8; 13],
    #[doc = "source-name: Transform"]
    pub transform: crate::native::client::layout_engine::Transform,
    pub __pad_2: [u8; 12],
    #[doc = "source-name: Unk6C"]
    pub unk6c: f32,
}
