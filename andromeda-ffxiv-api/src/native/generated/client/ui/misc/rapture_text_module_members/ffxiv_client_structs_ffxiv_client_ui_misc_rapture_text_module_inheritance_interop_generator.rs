// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureTextModuleVirtualTable {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: GetGlobalParameters"]
  pub get_global_parameters: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: FormatUtf8String"]
  pub format_utf8_string: u64,
  pub __pad_2: [u8; 24],
  #[doc = "source-name: EncodeString"]
  pub encode_string: u64,
  #[doc = "source-name: EncodeMacro"]
  pub encode_macro: u64,
  #[doc = "source-name: ProcessMacroCode"]
  pub process_macro_code: u64,
  pub __pad_3: [u8; 24],
  #[doc = "source-name: SetFixedSheetInterface"]
  pub set_fixed_sheet_interface: u64,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: FormatSheetValue"]
  pub format_sheet_value: u64,
  #[doc = "source-name: FormatString"]
  pub format_string: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModuleVirtualTable {
  pub const ENCODE_MACRO_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule),None:global::InteropGenerator.Runtime.CStringPointer,None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->int";
  pub const ENCODE_MACRO_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const ENCODE_STRING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const ENCODE_STRING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FORMAT_SHEET_VALUE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule),None:pointer(global::FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet),None:int,None:int,None:pointer(global::FFXIVClientStructs.STD.StdDeque<global::FFXIVClientStructs.FFXIV.Component.Text.TextParameter>),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:bool)->int";
  pub const FORMAT_SHEET_VALUE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FORMAT_STRING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule),None:global::InteropGenerator.Runtime.CStringPointer,None:pointer(global::FFXIVClientStructs.STD.StdDeque<global::FFXIVClientStructs.FFXIV.Component.Text.TextParameter>),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->bool";
  pub const FORMAT_STRING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const FORMAT_UTF8_STRING_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:pointer(global::FFXIVClientStructs.STD.StdDeque<global::FFXIVClientStructs.FFXIV.Component.Text.TextParameter>),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String))->bool";
  pub const FORMAT_UTF8_STRING_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const GET_GLOBAL_PARAMETERS_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule))->pointer(global::FFXIVClientStructs.STD.StdDeque<global::FFXIVClientStructs.FFXIV.Component.Text.TextParameter>)";
  pub const GET_GLOBAL_PARAMETERS_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const PROCESS_MACRO_CODE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule),None:pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String),None:global::InteropGenerator.Runtime.CStringPointer)->pointer(global::FFXIVClientStructs.FFXIV.Client.System.String.Utf8String)";
  pub const PROCESS_MACRO_CODE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const SET_FIXED_SHEET_INTERFACE_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule),None:pointer(global::FFXIVClientStructs.FFXIV.Component.Text.TextModuleInterface.FixedSheetInterface))->void";
  pub const SET_FIXED_SHEET_INTERFACE_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
