use crate::error::PopulateError;
use crate::metadata::MetadataAdapter;
use ironworks::excel::Row;
use std::result::Result;
impl MetadataAdapter for ShellFixedFromCommand {
  fn name() -> String {
    "ShellFixedFromCommand".to_string()
  }
  fn populate(row: &Row) -> Result<Self, PopulateError> {
    let offset = 0;
    Result::Ok(ShellFixedFromCommand::populate(row, offset)?)
  }
}
#[derive(Debug)]
pub struct ShellFixedFromCommand {
  pub r#unknown0: bool,
  pub r#unknown1: bool,
  pub r#unknown2: u32,
  pub r#unknown3: u32,
  pub r#unknown4: bool,
  pub r#unknown5: bool,
  pub r#unknown6: u32,
  pub r#unknown7: u8,
  pub r#unknown8: u64,
  pub r#unknown9: u64,
  pub r#unknown10: u64,
  pub r#unknown11: u64,
  pub r#unknown12: u64,
  pub r#unknown13: u8,
  pub r#unknown14: u8,
  pub r#unknown15: u8,
  pub r#unknown16: u8,
  pub r#unknown17: u8,
  pub r#unknown18: u8,
  pub r#unknown19: u8,
  pub r#unknown20: u8,
  pub r#unknown21: u8,
  pub r#unknown22: i32,
  pub r#unknown23: i32,
  pub r#unknown24: i32,
  pub r#unknown25: i32,
  pub r#unknown26: i32,
  pub r#unknown27: i32,
  pub r#unknown28: i32,
  pub r#unknown29: i32,
  pub r#unknown30: i32,
  pub r#unknown31: i32,
  pub r#unknown32: i32,
  pub r#unknown33: i32,
  pub r#unknown34: i32,
  pub r#unknown35: i32,
  pub r#unknown36: i32,
  pub r#unknown37: i32
}
impl ShellFixedFromCommand {
  pub fn populate(row: &Row, offset: usize) -> Result<Self, PopulateError> {
    Result::Ok(Self {
      r#unknown0: row.field(0usize + offset)?.into_bool()?,
      r#unknown1: row.field(1usize + offset)?.into_bool()?,
      r#unknown2: row.field(2usize + offset)?.into_u32()?,
      r#unknown3: row.field(3usize + offset)?.into_u32()?,
      r#unknown4: row.field(4usize + offset)?.into_bool()?,
      r#unknown5: row.field(5usize + offset)?.into_bool()?,
      r#unknown6: row.field(6usize + offset)?.into_u32()?,
      r#unknown7: row.field(7usize + offset)?.into_u8()?,
      r#unknown8: row.field(8usize + offset)?.into_u64()?,
      r#unknown9: row.field(9usize + offset)?.into_u64()?,
      r#unknown10: row.field(10usize + offset)?.into_u64()?,
      r#unknown11: row.field(11usize + offset)?.into_u64()?,
      r#unknown12: row.field(12usize + offset)?.into_u64()?,
      r#unknown13: row.field(13usize + offset)?.into_u8()?,
      r#unknown14: row.field(14usize + offset)?.into_u8()?,
      r#unknown15: row.field(15usize + offset)?.into_u8()?,
      r#unknown16: row.field(16usize + offset)?.into_u8()?,
      r#unknown17: row.field(17usize + offset)?.into_u8()?,
      r#unknown18: row.field(18usize + offset)?.into_u8()?,
      r#unknown19: row.field(19usize + offset)?.into_u8()?,
      r#unknown20: row.field(20usize + offset)?.into_u8()?,
      r#unknown21: row.field(21usize + offset)?.into_u8()?,
      r#unknown22: row.field(22usize + offset)?.into_i32()?,
      r#unknown23: row.field(23usize + offset)?.into_i32()?,
      r#unknown24: row.field(24usize + offset)?.into_i32()?,
      r#unknown25: row.field(25usize + offset)?.into_i32()?,
      r#unknown26: row.field(26usize + offset)?.into_i32()?,
      r#unknown27: row.field(27usize + offset)?.into_i32()?,
      r#unknown28: row.field(28usize + offset)?.into_i32()?,
      r#unknown29: row.field(29usize + offset)?.into_i32()?,
      r#unknown30: row.field(30usize + offset)?.into_i32()?,
      r#unknown31: row.field(31usize + offset)?.into_i32()?,
      r#unknown32: row.field(32usize + offset)?.into_i32()?,
      r#unknown33: row.field(33usize + offset)?.into_i32()?,
      r#unknown34: row.field(34usize + offset)?.into_i32()?,
      r#unknown35: row.field(35usize + offset)?.into_i32()?,
      r#unknown36: row.field(36usize + offset)?.into_i32()?,
      r#unknown37: row.field(37usize + offset)?.into_i32()?
    })
  }
}
