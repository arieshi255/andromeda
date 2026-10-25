use super::*;
use crate::native::client::game::character::{BattleChara, Character, CharacterData};
use crate::native::client::game::control::Control;
use crate::native::client::game::object::GameObject;
use core::mem::{align_of, offset_of, size_of};

fn write_bytes(buffer: &mut [u8], offset: usize, value: &[u8]) {
  buffer[offset..offset + value.len()].copy_from_slice(value);
}

fn field_bytes<const N: usize>(buffer: &[u8], offset: usize) -> [u8; N] {
  buffer[offset..offset + N].try_into().unwrap()
}

fn battle_offsets() -> (
  usize,
  usize,
  usize,
  usize,
  usize,
  usize,
  usize,
  usize,
  usize,
  usize,
  usize,
  usize
) {
  let character = BattleChara::CHARACTER_OFFSET;
  let game_object = character + Character::GAME_OBJECT_OFFSET;
  let character_data = character + Character::CHARACTER_DATA_OFFSET;
  (
    game_object + GameObject::_NAME_OFFSET,
    game_object + GameObject::ENTITY_ID_OFFSET,
    character_data + offset_of!(CharacterData, health),
    character_data + offset_of!(CharacterData, max_health),
    character_data + offset_of!(CharacterData, mana),
    character_data + offset_of!(CharacterData, max_mana),
    character_data + offset_of!(CharacterData, class_job),
    character_data + offset_of!(CharacterData, level),
    character_data + offset_of!(CharacterData, shield_value),
    character + Character::ACCOUNT_ID_OFFSET,
    character + Character::CONTENT_ID_OFFSET,
    character + Character::CURRENT_WORLD_OFFSET
  )
}

#[test]
fn pinned_provenance_is_explicit() {
  assert_eq!(SOURCE_REPOSITORY, "aers/FFXIVClientStructs");
  assert_eq!(SOURCE_COMMIT, "cbc865fb8a24b434db4437daa565e024e4285f7b");
  assert_eq!(SOURCE_BUILD, "2026.10.16.0000.0000");
}

#[test]
fn generated_sizes_alignments_and_effective_offsets_are_independent() {
  assert_eq!(size_of::<Control>(), 0x76f0);
  assert_eq!(align_of::<Control>(), 8);
  assert_eq!(offset_of!(Control, local_player_entity_id), 0x7698);
  assert_eq!(offset_of!(Control, local_player), 0x76a0);

  assert_eq!(size_of::<GameObject>(), 0x1a0);
  assert_eq!(align_of::<GameObject>(), 8);
  assert_eq!(GameObject::_NAME_OFFSET, 0x30);
  assert_eq!(GameObject::ENTITY_ID_OFFSET, 0x78);

  assert_eq!(size_of::<CharacterData>(), 0x50);
  assert_eq!(align_of::<CharacterData>(), 8);
  assert_eq!(offset_of!(CharacterData, health), 0x0c);
  assert_eq!(offset_of!(CharacterData, max_health), 0x10);
  assert_eq!(offset_of!(CharacterData, mana), 0x14);
  assert_eq!(offset_of!(CharacterData, max_mana), 0x18);
  assert_eq!(offset_of!(CharacterData, class_job), 0x2a);
  assert_eq!(offset_of!(CharacterData, level), 0x2b);
  assert_eq!(offset_of!(CharacterData, shield_value), 0x2e);

  assert_eq!(size_of::<Character>(), 0x2370);
  assert_eq!(align_of::<Character>(), 8);
  assert_eq!(Character::GAME_OBJECT_OFFSET, 0);
  assert_eq!(Character::CHARACTER_DATA_OFFSET, 0x1a0);
  assert_eq!(Character::ACCOUNT_ID_OFFSET, 0x2350);
  assert_eq!(Character::CONTENT_ID_OFFSET, 0x2358);
  assert_eq!(Character::CURRENT_WORLD_OFFSET, 0x2360);
  assert_eq!(Character::HOME_WORLD_OFFSET, 0x2362);

  assert_eq!(size_of::<BattleChara>(), 0x3810);
  assert_eq!(align_of::<BattleChara>(), 8);
  assert_eq!(BattleChara::CHARACTER_OFFSET, 0);
  let (name, entity, health, max_health, mana, max_mana, class_job, level, shield, account, content, world) =
    battle_offsets();
  assert_eq!(name, 0x30);
  assert_eq!(entity, 0x78);
  assert_eq!(health, 0x1ac);
  assert_eq!(max_health, 0x1b0);
  assert_eq!(mana, 0x1b4);
  assert_eq!(max_mana, 0x1b8);
  assert_eq!(class_job, 0x1ca);
  assert_eq!(level, 0x1cb);
  assert_eq!(shield, 0x1ce);
  assert_eq!(account, 0x2350);
  assert_eq!(content, 0x2358);
  assert_eq!(world, 0x2360);
  assert_eq!(BattleChara::BASE_CHARACTER_HOME_WORLD_OFFSET, 0x2362);
}

#[test]
fn golden_bytes_cover_generated_battle_chara_and_control_layouts() {
  let mut player = vec![0u8; size_of::<BattleChara>()];
  let (name, entity, health, max_health, mana, max_mana, class_job, level, shield, account, content, world) =
    battle_offsets();
  write_bytes(&mut player, name, b"Warrior\0");
  write_bytes(&mut player, entity, &0x1234_5678u32.to_le_bytes());
  write_bytes(&mut player, health, &900u32.to_le_bytes());
  write_bytes(&mut player, max_health, &1000u32.to_le_bytes());
  write_bytes(&mut player, mana, &80u32.to_le_bytes());
  write_bytes(&mut player, max_mana, &100u32.to_le_bytes());
  player[class_job] = 19;
  player[level] = 100;
  player[shield] = 50;
  write_bytes(&mut player, account, &0x0102_0304_0506_0708u64.to_le_bytes());
  write_bytes(&mut player, content, &0x1112_1314_1516_1718u64.to_le_bytes());
  write_bytes(&mut player, world, &21u16.to_le_bytes());
  write_bytes(
    &mut player,
    BattleChara::BASE_CHARACTER_HOME_WORLD_OFFSET,
    &22u16.to_le_bytes()
  );

  assert_eq!(&player[name..name + 8], b"Warrior\0");
  assert_eq!(u32::from_le_bytes(field_bytes(&player, entity)), 0x1234_5678);
  assert_eq!(u32::from_le_bytes(field_bytes(&player, health)), 900);
  assert_eq!(u32::from_le_bytes(field_bytes(&player, max_health)), 1000);
  assert_eq!(u32::from_le_bytes(field_bytes(&player, mana)), 80);
  assert_eq!(u32::from_le_bytes(field_bytes(&player, max_mana)), 100);
  assert_eq!(player[class_job], 19);
  assert_eq!(player[level], 100);
  assert_eq!(player[shield], 50);
  assert_eq!(u64::from_le_bytes(field_bytes(&player, account)), 0x0102_0304_0506_0708);
  assert_eq!(u64::from_le_bytes(field_bytes(&player, content)), 0x1112_1314_1516_1718);
  assert_eq!(u16::from_le_bytes(field_bytes(&player, world)), 21);
  assert_eq!(
    u16::from_le_bytes(field_bytes(&player, BattleChara::BASE_CHARACTER_HOME_WORLD_OFFSET)),
    22
  );

  let mut control = vec![0u8; size_of::<Control>()];
  write_bytes(
    &mut control,
    offset_of!(Control, local_player_entity_id),
    &0x8765_4321u32.to_le_bytes()
  );
  write_bytes(
    &mut control,
    offset_of!(Control, local_player),
    &0x0102_0304_0506_0708u64.to_le_bytes()
  );
  assert_eq!(
    u32::from_le_bytes(field_bytes(&control, offset_of!(Control, local_player_entity_id))),
    0x8765_4321
  );
  assert_eq!(
    u64::from_le_bytes(field_bytes(&control, offset_of!(Control, local_player))),
    0x0102_0304_0506_0708
  );
}
