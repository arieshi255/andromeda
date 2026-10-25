// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WeatherInterfaceVirtualTable {
  #[doc = "source-name: Dtor"]
  pub dtor: u64,
  #[doc = "source-name: IsActive"]
  pub is_active: u64,
  #[doc = "source-name: GetCurrentWeatherId"]
  pub get_current_weather_id: u64,
  #[doc = "source-name: SetNextWeather"]
  pub set_next_weather: u64,
  #[doc = "source-name: GetNextWeatherId"]
  pub get_next_weather_id: u64,
  #[doc = "source-name: Update"]
  pub update: u64,
  #[doc = "source-name: GetDaytimeFadeLength"]
  pub get_daytime_fade_length: u64,
  #[doc = "source-name: GetIsCurrentWeatherForced"]
  pub get_is_current_weather_forced: u64,
  #[doc = "source-name: GetIsNextWeatherForced"]
  pub get_is_next_weather_forced: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeatherInterfaceVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface),None:byte)->pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_CURRENT_WEATHER_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface))->byte";
  pub const GET_CURRENT_WEATHER_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_DAYTIME_FADE_LENGTH_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface))->float";
  pub const GET_DAYTIME_FADE_LENGTH_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_CURRENT_WEATHER_FORCED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface))->bool";
  pub const GET_IS_CURRENT_WEATHER_FORCED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_IS_NEXT_WEATHER_FORCED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface))->bool";
  pub const GET_IS_NEXT_WEATHER_FORCED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_NEXT_WEATHER_ID_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface))->byte";
  pub const GET_NEXT_WEATHER_ID_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const IS_ACTIVE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface))->bool";
  pub const IS_ACTIVE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_NEXT_WEATHER_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface),None:byte,None:float,None:bool)->void";
  pub const SET_NEXT_WEATHER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const UPDATE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface))->bool";
  pub const UPDATE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
