// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ISoundDataVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Update"]
  pub update: u64,
  #[doc = "source-name: TryReset"]
  pub try_reset: u64,
  #[doc = "source-name: GetSoundController"]
  pub get_sound_controller: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: SetIsLoadingSoundResource"]
  pub set_is_loading_sound_resource: u64,
  #[doc = "source-name: GetIsLoadingSoundResource"]
  pub get_is_loading_sound_resource: u64,
  #[doc = "source-name: GetFadeInDuration"]
  pub get_fade_in_duration: u64,
  #[doc = "source-name: SetFadeInDuration"]
  pub set_fade_in_duration: u64,
  #[doc = "source-name: GetVolume"]
  pub get_volume: u64,
  #[doc = "source-name: SetVolume"]
  pub set_volume: u64,
  #[doc = "source-name: GetIsPositional"]
  pub get_is_positional: u64,
  #[doc = "source-name: SetPosition"]
  pub set_position: u64,
  #[doc = "source-name: GetPositionX"]
  pub get_position_x: u64,
  #[doc = "source-name: GetPositionY"]
  pub get_position_y: u64,
  #[doc = "source-name: GetPositionZ"]
  pub get_position_z: u64,
  #[doc = "source-name: GetSpeed"]
  pub get_speed: u64,
  #[doc = "source-name: SetSpeed"]
  pub set_speed: u64,
  pub __pad_2: [u8; 144],
  #[doc = "source-name: Stop"]
  pub stop: u64,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: IsPlaying"]
  pub is_playing: u64,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: GetIsFadingOut"]
  pub get_is_fading_out: u64,
  #[doc = "source-name: GetFadeInEnabled"]
  pub get_fade_in_enabled: u64,
  #[doc = "source-name: GetIsAutoReleaseEnabled"]
  pub get_is_auto_release_enabled: u64,
  #[doc = "source-name: SetFadeInEnabled"]
  pub set_fade_in_enabled: u64,
  pub __pad_5: [u8; 40],
  #[doc = "source-name: GetFileName"]
  pub get_file_name: u64,
  #[doc = "source-name: GetSoundNumber"]
  pub get_sound_number: u64,
  pub __pad_6: [u8; 24],
  #[doc = "source-name: GetSoundResourceHandle"]
  pub get_sound_resource_handle: u64,
  #[doc = "source-name: SetSoundResourceHandle"]
  pub set_sound_resource_handle: u64,
  #[doc = "source-name: LoadSoundResourceHandle"]
  pub load_sound_resource_handle: u64,
  #[doc = "source-name: GetElapsedTime"]
  pub get_elapsed_time: u64,
  pub __pad_7: [u8; 24],
  #[doc = "source-name: GetMidiNote"]
  pub get_midi_note: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ISoundDataVirtualTable {
  pub const GET_ELAPSED_TIME_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->float";
  pub const GET_ELAPSED_TIME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FADE_IN_DURATION_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->uint";
  pub const GET_FADE_IN_DURATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FADE_IN_ENABLED_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->bool";
  pub const GET_FADE_IN_ENABLED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_FILE_NAME_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->global::InteropGenerator.Runtime.CStringPointer";
  pub const GET_FILE_NAME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_AUTO_RELEASE_ENABLED_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->bool";
  pub const GET_IS_AUTO_RELEASE_ENABLED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_FADING_OUT_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->bool";
  pub const GET_IS_FADING_OUT_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_LOADING_SOUND_RESOURCE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->bool";
  pub const GET_IS_LOADING_SOUND_RESOURCE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_POSITIONAL_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->bool";
  pub const GET_IS_POSITIONAL_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_MIDI_NOTE_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->int";
  pub const GET_MIDI_NOTE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_POSITION_X_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->float";
  pub const GET_POSITION_X_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_POSITION_Y_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->float";
  pub const GET_POSITION_Y_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_POSITION_Z_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->float";
  pub const GET_POSITION_Z_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SOUND_CONTROLLER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.SoundDataSoundController)";
  pub const GET_SOUND_CONTROLLER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SOUND_NUMBER_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->uint";
  pub const GET_SOUND_NUMBER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SOUND_RESOURCE_HANDLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.SoundResourceHandle)";
  pub const GET_SOUND_RESOURCE_HANDLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_SPEED_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->float";
  pub const GET_SPEED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_VOLUME_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->float";
  pub const GET_VOLUME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_PLAYING_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->bool";
  pub const IS_PLAYING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOAD_SOUND_RESOURCE_HANDLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.SoundResourceHandle))->void";
  pub const LOAD_SOUND_RESOURCE_HANDLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_FADE_IN_DURATION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:uint)->void";
  pub const SET_FADE_IN_DURATION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_FADE_IN_ENABLED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:bool)->void";
  pub const SET_FADE_IN_ENABLED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_IS_LOADING_SOUND_RESOURCE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:bool)->void";
  pub const SET_IS_LOADING_SOUND_RESOURCE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_POSITION_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:bool,None:float,None:float,None:float)->void";
  pub const SET_POSITION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SOUND_RESOURCE_HANDLE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.SoundResourceHandle))->void";
  pub const SET_SOUND_RESOURCE_HANDLE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_SPEED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:float,None:uint)->void";
  pub const SET_SPEED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_VOLUME_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:float,None:uint)->void";
  pub const SET_VOLUME_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const STOP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:uint)->void";
  pub const STOP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const TRY_RESET_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData))->bool";
  pub const TRY_RESET_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Sound.ISoundData),None:float)->void";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
