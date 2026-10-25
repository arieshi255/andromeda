// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EffectContainer {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: ContainerInterface"]
  pub const CONTAINER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn container_interface(&self) -> crate::native::client::game::character::ContainerInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerInterface"]
  pub unsafe fn set_container_interface(&mut self, value: crate::native::client::game::character::ContainerInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: CurrentFloatHeight"]
  pub const CURRENT_FLOAT_HEIGHT_OFFSET: usize = 16;
  #[doc = "source-name: CurrentFloatHeight"]
  pub unsafe fn current_float_height(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_FLOAT_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: CurrentFloatHeight"]
  pub unsafe fn set_current_float_height(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_FLOAT_HEIGHT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: FlightTiltAngle"]
  pub const FLIGHT_TILT_ANGLE_OFFSET: usize = 80;
  #[doc = "source-name: FlightTiltAngle"]
  pub unsafe fn flight_tilt_angle(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLIGHT_TILT_ANGLE_OFFSET).cast())
  }
  #[doc = "source-name: FlightTiltAngle"]
  pub unsafe fn set_flight_tilt_angle(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FLIGHT_TILT_ANGLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: FlightTiltSpeed"]
  pub const FLIGHT_TILT_SPEED_OFFSET: usize = 84;
  #[doc = "source-name: FlightTiltSpeed"]
  pub unsafe fn flight_tilt_speed(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLIGHT_TILT_SPEED_OFFSET).cast())
  }
  #[doc = "source-name: FlightTiltSpeed"]
  pub unsafe fn set_flight_tilt_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FLIGHT_TILT_SPEED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: FloatHeightChangeSpeed"]
  pub const FLOAT_HEIGHT_CHANGE_SPEED_OFFSET: usize = 24;
  #[doc = "source-name: FloatHeightChangeSpeed"]
  pub unsafe fn float_height_change_speed(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FLOAT_HEIGHT_CHANGE_SPEED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FloatHeightChangeSpeed"]
  pub unsafe fn set_float_height_change_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FLOAT_HEIGHT_CHANGE_SPEED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: GroundTiltAngle"]
  pub const GROUND_TILT_ANGLE_OFFSET: usize = 64;
  #[doc = "source-name: GroundTiltAngle"]
  pub unsafe fn ground_tilt_angle(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUND_TILT_ANGLE_OFFSET).cast())
  }
  #[doc = "source-name: GroundTiltAngle"]
  pub unsafe fn set_ground_tilt_angle(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GROUND_TILT_ANGLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: GroundTiltSpeed"]
  pub const GROUND_TILT_SPEED_OFFSET: usize = 68;
  #[doc = "source-name: GroundTiltSpeed"]
  pub unsafe fn ground_tilt_speed(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUND_TILT_SPEED_OFFSET).cast())
  }
  #[doc = "source-name: GroundTiltSpeed"]
  pub unsafe fn set_ground_tilt_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GROUND_TILT_SPEED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountFlightSwimTiltAngle"]
  pub const MOUNT_FLIGHT_SWIM_TILT_ANGLE_OFFSET: usize = 80;
  #[doc = "source-name: MountFlightSwimTiltAngle"]
  pub unsafe fn mount_flight_swim_tilt_angle(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_TILT_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MountFlightSwimTiltAngle"]
  pub unsafe fn set_mount_flight_swim_tilt_angle(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_TILT_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountFlightSwimTiltFlags"]
  pub const MOUNT_FLIGHT_SWIM_TILT_FLAGS_OFFSET: usize = 88;
  #[doc = "source-name: MountFlightSwimTiltFlags"]
  pub unsafe fn mount_flight_swim_tilt_flags(
    &self
  ) -> crate::native::client::game::character::effect_container_members::TiltFlags {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_TILT_FLAGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MountFlightSwimTiltFlags"]
  pub unsafe fn set_mount_flight_swim_tilt_flags(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::TiltFlags
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_TILT_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountFlightSwimTiltOrigin"]
  pub const MOUNT_FLIGHT_SWIM_TILT_ORIGIN_OFFSET: usize = 76;
  #[doc = "source-name: MountFlightSwimTiltOrigin"]
  pub unsafe fn mount_flight_swim_tilt_origin(
    &self
  ) -> crate::native::client::game::character::effect_container_members::TiltOrigin {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_TILT_ORIGIN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MountFlightSwimTiltOrigin"]
  pub unsafe fn set_mount_flight_swim_tilt_origin(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::TiltOrigin
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_TILT_ORIGIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountFlightSwimTiltSpeed"]
  pub const MOUNT_FLIGHT_SWIM_TILT_SPEED_OFFSET: usize = 84;
  #[doc = "source-name: MountFlightSwimTiltSpeed"]
  pub unsafe fn mount_flight_swim_tilt_speed(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_TILT_SPEED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MountFlightSwimTiltSpeed"]
  pub unsafe fn set_mount_flight_swim_tilt_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_TILT_SPEED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountFlightSwimUnk1"]
  pub const MOUNT_FLIGHT_SWIM_UNK1_OFFSET: usize = 77;
  #[doc = "source-name: MountFlightSwimUnk1"]
  pub unsafe fn mount_flight_swim_unk1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_FLIGHT_SWIM_UNK1_OFFSET).cast())
  }
  #[doc = "source-name: MountFlightSwimUnk1"]
  pub unsafe fn set_mount_flight_swim_unk1(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_UNK1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountFlightSwimUnk2"]
  pub const MOUNT_FLIGHT_SWIM_UNK2_OFFSET: usize = 78;
  #[doc = "source-name: MountFlightSwimUnk2"]
  pub unsafe fn mount_flight_swim_unk2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_FLIGHT_SWIM_UNK2_OFFSET).cast())
  }
  #[doc = "source-name: MountFlightSwimUnk2"]
  pub unsafe fn set_mount_flight_swim_unk2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_FLIGHT_SWIM_UNK2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountGroundTiltAngle"]
  pub const MOUNT_GROUND_TILT_ANGLE_OFFSET: usize = 64;
  #[doc = "source-name: MountGroundTiltAngle"]
  pub unsafe fn mount_ground_tilt_angle(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_GROUND_TILT_ANGLE_OFFSET).cast())
  }
  #[doc = "source-name: MountGroundTiltAngle"]
  pub unsafe fn set_mount_ground_tilt_angle(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_GROUND_TILT_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountGroundTiltFlags"]
  pub const MOUNT_GROUND_TILT_FLAGS_OFFSET: usize = 72;
  #[doc = "source-name: MountGroundTiltFlags"]
  pub unsafe fn mount_ground_tilt_flags(
    &self
  ) -> crate::native::client::game::character::effect_container_members::TiltFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_GROUND_TILT_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: MountGroundTiltFlags"]
  pub unsafe fn set_mount_ground_tilt_flags(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::TiltFlags
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_GROUND_TILT_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountGroundTiltOrigin"]
  pub const MOUNT_GROUND_TILT_ORIGIN_OFFSET: usize = 60;
  #[doc = "source-name: MountGroundTiltOrigin"]
  pub unsafe fn mount_ground_tilt_origin(
    &self
  ) -> crate::native::client::game::character::effect_container_members::TiltOrigin {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOUNT_GROUND_TILT_ORIGIN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MountGroundTiltOrigin"]
  pub unsafe fn set_mount_ground_tilt_origin(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::TiltOrigin
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_GROUND_TILT_ORIGIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountGroundTiltSpeed"]
  pub const MOUNT_GROUND_TILT_SPEED_OFFSET: usize = 68;
  #[doc = "source-name: MountGroundTiltSpeed"]
  pub unsafe fn mount_ground_tilt_speed(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_GROUND_TILT_SPEED_OFFSET).cast())
  }
  #[doc = "source-name: MountGroundTiltSpeed"]
  pub unsafe fn set_mount_ground_tilt_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_GROUND_TILT_SPEED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountGroundUnk1"]
  pub const MOUNT_GROUND_UNK1_OFFSET: usize = 61;
  #[doc = "source-name: MountGroundUnk1"]
  pub unsafe fn mount_ground_unk1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_GROUND_UNK1_OFFSET).cast())
  }
  #[doc = "source-name: MountGroundUnk1"]
  pub unsafe fn set_mount_ground_unk1(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUNT_GROUND_UNK1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountGroundUnk2"]
  pub const MOUNT_GROUND_UNK2_OFFSET: usize = 62;
  #[doc = "source-name: MountGroundUnk2"]
  pub unsafe fn mount_ground_unk2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_GROUND_UNK2_OFFSET).cast())
  }
  #[doc = "source-name: MountGroundUnk2"]
  pub unsafe fn set_mount_ground_unk2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUNT_GROUND_UNK2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountTiltSetupState1"]
  pub const MOUNT_TILT_SETUP_STATE1_OFFSET: usize = 52;
  #[doc = "source-name: MountTiltSetupState1"]
  pub unsafe fn mount_tilt_setup_state1(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_TILT_SETUP_STATE1_OFFSET).cast())
  }
  #[doc = "source-name: MountTiltSetupState1"]
  pub unsafe fn set_mount_tilt_setup_state1(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_TILT_SETUP_STATE1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: MountTiltSetupState2"]
  pub const MOUNT_TILT_SETUP_STATE2_OFFSET: usize = 56;
  #[doc = "source-name: MountTiltSetupState2"]
  pub unsafe fn mount_tilt_setup_state2(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_TILT_SETUP_STATE2_OFFSET).cast())
  }
  #[doc = "source-name: MountTiltSetupState2"]
  pub unsafe fn set_mount_tilt_setup_state2(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUNT_TILT_SETUP_STATE2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderFlightSwimReverseTilt"]
  pub const RIDER_FLIGHT_SWIM_REVERSE_TILT_OFFSET: usize = 120;
  #[doc = "source-name: RiderFlightSwimReverseTilt"]
  pub unsafe fn rider_flight_swim_reverse_tilt(
    &self
  ) -> crate::native::client::game::character::effect_container_members::TiltFlags {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_REVERSE_TILT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RiderFlightSwimReverseTilt"]
  pub unsafe fn set_rider_flight_swim_reverse_tilt(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::TiltFlags
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_REVERSE_TILT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderFlightSwimTiltAngle"]
  pub const RIDER_FLIGHT_SWIM_TILT_ANGLE_OFFSET: usize = 112;
  #[doc = "source-name: RiderFlightSwimTiltAngle"]
  pub unsafe fn rider_flight_swim_tilt_angle(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_TILT_ANGLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RiderFlightSwimTiltAngle"]
  pub unsafe fn set_rider_flight_swim_tilt_angle(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_TILT_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderFlightSwimTiltOrigin"]
  pub const RIDER_FLIGHT_SWIM_TILT_ORIGIN_OFFSET: usize = 108;
  #[doc = "source-name: RiderFlightSwimTiltOrigin"]
  pub unsafe fn rider_flight_swim_tilt_origin(
    &self
  ) -> crate::native::client::game::character::effect_container_members::TiltOrigin {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_TILT_ORIGIN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RiderFlightSwimTiltOrigin"]
  pub unsafe fn set_rider_flight_swim_tilt_origin(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::TiltOrigin
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_TILT_ORIGIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderFlightSwimTiltSpeed"]
  pub const RIDER_FLIGHT_SWIM_TILT_SPEED_OFFSET: usize = 116;
  #[doc = "source-name: RiderFlightSwimTiltSpeed"]
  pub unsafe fn rider_flight_swim_tilt_speed(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_TILT_SPEED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RiderFlightSwimTiltSpeed"]
  pub unsafe fn set_rider_flight_swim_tilt_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_TILT_SPEED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderFlightSwimUnk1"]
  pub const RIDER_FLIGHT_SWIM_UNK1_OFFSET: usize = 109;
  #[doc = "source-name: RiderFlightSwimUnk1"]
  pub unsafe fn rider_flight_swim_unk1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIDER_FLIGHT_SWIM_UNK1_OFFSET).cast())
  }
  #[doc = "source-name: RiderFlightSwimUnk1"]
  pub unsafe fn set_rider_flight_swim_unk1(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_UNK1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderFlightSwimUnk2"]
  pub const RIDER_FLIGHT_SWIM_UNK2_OFFSET: usize = 110;
  #[doc = "source-name: RiderFlightSwimUnk2"]
  pub unsafe fn rider_flight_swim_unk2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIDER_FLIGHT_SWIM_UNK2_OFFSET).cast())
  }
  #[doc = "source-name: RiderFlightSwimUnk2"]
  pub unsafe fn set_rider_flight_swim_unk2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_FLIGHT_SWIM_UNK2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderGroundTiltAngle"]
  pub const RIDER_GROUND_TILT_ANGLE_OFFSET: usize = 96;
  #[doc = "source-name: RiderGroundTiltAngle"]
  pub unsafe fn rider_ground_tilt_angle(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIDER_GROUND_TILT_ANGLE_OFFSET).cast())
  }
  #[doc = "source-name: RiderGroundTiltAngle"]
  pub unsafe fn set_rider_ground_tilt_angle(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_GROUND_TILT_ANGLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderGroundTiltFlags"]
  pub const RIDER_GROUND_TILT_FLAGS_OFFSET: usize = 104;
  #[doc = "source-name: RiderGroundTiltFlags"]
  pub unsafe fn rider_ground_tilt_flags(
    &self
  ) -> crate::native::client::game::character::effect_container_members::TiltFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIDER_GROUND_TILT_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: RiderGroundTiltFlags"]
  pub unsafe fn set_rider_ground_tilt_flags(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::TiltFlags
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_GROUND_TILT_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderGroundTiltOrigin"]
  pub const RIDER_GROUND_TILT_ORIGIN_OFFSET: usize = 92;
  #[doc = "source-name: RiderGroundTiltOrigin"]
  pub unsafe fn rider_ground_tilt_origin(
    &self
  ) -> crate::native::client::game::character::effect_container_members::TiltOrigin {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RIDER_GROUND_TILT_ORIGIN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RiderGroundTiltOrigin"]
  pub unsafe fn set_rider_ground_tilt_origin(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::TiltOrigin
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_GROUND_TILT_ORIGIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderGroundTiltSpeed"]
  pub const RIDER_GROUND_TILT_SPEED_OFFSET: usize = 100;
  #[doc = "source-name: RiderGroundTiltSpeed"]
  pub unsafe fn rider_ground_tilt_speed(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIDER_GROUND_TILT_SPEED_OFFSET).cast())
  }
  #[doc = "source-name: RiderGroundTiltSpeed"]
  pub unsafe fn set_rider_ground_tilt_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RIDER_GROUND_TILT_SPEED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderGroundUnk1"]
  pub const RIDER_GROUND_UNK1_OFFSET: usize = 93;
  #[doc = "source-name: RiderGroundUnk1"]
  pub unsafe fn rider_ground_unk1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIDER_GROUND_UNK1_OFFSET).cast())
  }
  #[doc = "source-name: RiderGroundUnk1"]
  pub unsafe fn set_rider_ground_unk1(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RIDER_GROUND_UNK1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: RiderGroundUnk2"]
  pub const RIDER_GROUND_UNK2_OFFSET: usize = 94;
  #[doc = "source-name: RiderGroundUnk2"]
  pub unsafe fn rider_ground_unk2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RIDER_GROUND_UNK2_OFFSET).cast())
  }
  #[doc = "source-name: RiderGroundUnk2"]
  pub unsafe fn set_rider_ground_unk2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RIDER_GROUND_UNK2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: StatusEffects"]
  pub const STATUS_EFFECTS_OFFSET: usize = 48;
  #[doc = "source-name: StatusEffects"]
  pub unsafe fn status_effects(
    &self
  ) -> crate::native::client::game::character::effect_container_members::StatusEffect {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_EFFECTS_OFFSET).cast())
  }
  #[doc = "source-name: StatusEffects"]
  pub unsafe fn set_status_effects(
    &mut self,
    value: crate::native::client::game::character::effect_container_members::StatusEffect
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STATUS_EFFECTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: TargetFloatHeight"]
  pub const TARGET_FLOAT_HEIGHT_OFFSET: usize = 20;
  #[doc = "source-name: TargetFloatHeight"]
  pub unsafe fn target_float_height(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_FLOAT_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: TargetFloatHeight"]
  pub unsafe fn set_target_float_height(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_FLOAT_HEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: TiltParam1Type"]
  pub const TILT_PARAM1_TYPE_OFFSET: usize = 64;
  #[doc = "source-name: TiltParam1Type"]
  pub unsafe fn tilt_param1_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TILT_PARAM1_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: TiltParam1Type"]
  pub unsafe fn set_tilt_param1_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TILT_PARAM1_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: TiltParam1Value"]
  pub const TILT_PARAM1_VALUE_OFFSET: usize = 68;
  #[doc = "source-name: TiltParam1Value"]
  pub unsafe fn tilt_param1_value(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TILT_PARAM1_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: TiltParam1Value"]
  pub unsafe fn set_tilt_param1_value(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TILT_PARAM1_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: TiltParam2Type"]
  pub const TILT_PARAM2_TYPE_OFFSET: usize = 72;
  #[doc = "source-name: TiltParam2Type"]
  pub unsafe fn tilt_param2_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TILT_PARAM2_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: TiltParam2Type"]
  pub unsafe fn set_tilt_param2_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TILT_PARAM2_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: TiltParam2Value"]
  pub const TILT_PARAM2_VALUE_OFFSET: usize = 76;
  #[doc = "source-name: TiltParam2Value"]
  pub unsafe fn tilt_param2_value(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TILT_PARAM2_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: TiltParam2Value"]
  pub unsafe fn set_tilt_param2_value(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TILT_PARAM2_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: UnkTilt1"]
  pub const UNK_TILT1_OFFSET: usize = 49;
  #[doc = "source-name: UnkTilt1"]
  pub unsafe fn unk_tilt1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_TILT1_OFFSET).cast())
  }
  #[doc = "source-name: UnkTilt1"]
  pub unsafe fn set_unk_tilt1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_TILT1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: Unktilt2"]
  pub const UNKTILT2_OFFSET: usize = 50;
  #[doc = "source-name: Unktilt2"]
  pub unsafe fn unktilt2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKTILT2_OFFSET).cast())
  }
  #[doc = "source-name: Unktilt2"]
  pub unsafe fn set_unktilt2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKTILT2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: Unktilt3"]
  pub const UNKTILT3_OFFSET: usize = 51;
  #[doc = "source-name: Unktilt3"]
  pub unsafe fn unktilt3(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKTILT3_OFFSET).cast())
  }
  #[doc = "source-name: Unktilt3"]
  pub unsafe fn set_unktilt3(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKTILT3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EffectContainer {
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub const BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub unsafe fn base_container_interface_owner_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::EffectContainer {
  /// source-name: LoadMountTiltData
  /// Generated native callable for LoadMountTiltData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_mount_tilt_data_e28ec0ada5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e28ec0ada55d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::EffectContainer {
  /// source-name: LoadPlayerTiltData
  /// Generated native callable for LoadPlayerTiltData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_player_tilt_data_b524f8bc39<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b524f8bc39ca>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}