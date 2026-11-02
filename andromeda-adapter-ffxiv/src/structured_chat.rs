//! Bounded decoder for copied Dalamud-style structured chat payloads.
//!
//! The decoder accepts borrowed byte slices only. It never reads a native
//! pointer and does not establish which native callback produced the bytes.
//! Unknown payload kinds are retained as owned opaque tokens; malformed input
//! at the envelope/text level is rejected before any projection is returned,
//! while unsupported or malformed link bodies remain opaque. The item vectors
//! and packed-integer forms below are the source-derived tag-14 reference facts
//! recorded in `g0-parity-matrix.md`, not an SDK15 runtime or native-producer
//! claim.

const MAX_PAYLOAD_BYTES: usize = 16 * 1024;
const START: u8 = 0x02;
const END: u8 = 0x03;
const TYPE_LINK: u8 = 0x27;
const LINK_SUBTYPE_PLAYER: u8 = 0x01;
const LINK_SUBTYPE_ITEM: u8 = 0x03;
const LINK_BYTES: u8 = 0xff;
const ITEM_COLLECTIBLE_OFFSET: u32 = 500_000;
const ITEM_HQ_OFFSET: u32 = 1_000_000;
const ITEM_EVENT_OFFSET: u32 = 2_000_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PayloadSide {
  Sender,
  Message
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PlayerAbsenceReason {
  NoPlayerPayload,
  InvalidPlayerPayload,
  AmbiguousPlayerPayload
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PlayerProjection {
  Present { world_id: u32, name: String },
  Absent(PlayerAbsenceReason)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OpaqueReason {
  UnknownPayload,
  NonItemPayload,
  ItemProjectionUnavailable,
  PlayerPayload,
  PlayerProjectionUnavailable
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FirstItemPayload {
  pub(crate) base_id: u32,
  pub(crate) hq: Option<bool>
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PayloadToken {
  Text(String),
  Opaque {
    kind: u8,
    body: Vec<u8>,
    reason: OpaqueReason
  },
  Item(FirstItemPayload)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum FirstItemSelection {
  Absent,
  Decoded { position: usize, payload: FirstItemPayload },
  Unsupported { position: usize }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PayloadScan {
  pub(crate) tokens: Vec<PayloadToken>,
  pub(crate) first_item: FirstItemSelection,
  pub(crate) item_count: usize
}

impl PayloadScan {
  pub(crate) fn first_item_base_id(&self) -> Option<u32> {
    match &self.first_item {
      FirstItemSelection::Decoded { payload, .. } => Some(payload.base_id),
      FirstItemSelection::Absent | FirstItemSelection::Unsupported { .. } => None
    }
  }

  pub(crate) fn first_item_hq(&self) -> Option<bool> {
    match &self.first_item {
      FirstItemSelection::Decoded { payload, .. } => payload.hq,
      FirstItemSelection::Absent | FirstItemSelection::Unsupported { .. } => None
    }
  }

  pub(crate) fn first_item_position(&self) -> Option<usize> {
    match self.first_item {
      FirstItemSelection::Decoded { position, .. } | FirstItemSelection::Unsupported { position } => Some(position),
      FirstItemSelection::Absent => None
    }
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StructuredChat {
  pub(crate) sender: PayloadScan,
  pub(crate) message: PayloadScan,
  pub(crate) player: PlayerProjection
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum StructuredChatError {
  PayloadTooLarge { side: PayloadSide, len: usize },
  Truncated { side: PayloadSide },
  InvalidUtf8 { side: PayloadSide },
  InvalidMarker { side: PayloadSide },
  InvalidLength { side: PayloadSide },
  LengthOverflow { side: PayloadSide },
  InvalidPayload { side: PayloadSide },
  UnsupportedItemVariant { side: PayloadSide }
}

/// Decode copied sender and message payloads without retaining caller memory.
///
pub(crate) fn decode_structured_chat(sender: &[u8], message: &[u8]) -> Result<StructuredChat, StructuredChatError> {
  let (sender, sender_player) = scan_payload(sender, PayloadSide::Sender)?;
  let (message, _) = scan_payload(message, PayloadSide::Message)?;
  Ok(StructuredChat {
    sender,
    message,
    player: sender_player.into_projection()
  })
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum PlayerScan {
  None,
  Invalid,
  One { world_id: u32, name: String },
  Multiple
}

impl PlayerScan {
  fn observe(&mut self, observation: PlayerObservation) {
    match observation {
      PlayerObservation::Invalid => *self = PlayerScan::Invalid,
      PlayerObservation::Valid { world_id, name } => match self {
        PlayerScan::None => *self = PlayerScan::One { world_id, name },
        PlayerScan::One { .. } | PlayerScan::Multiple => *self = PlayerScan::Multiple,
        PlayerScan::Invalid => {}
      }
    }
  }

  fn into_projection(self) -> PlayerProjection {
    match self {
      PlayerScan::None => PlayerProjection::Absent(PlayerAbsenceReason::NoPlayerPayload),
      PlayerScan::Invalid => PlayerProjection::Absent(PlayerAbsenceReason::InvalidPlayerPayload),
      PlayerScan::One { world_id, name } => PlayerProjection::Present { world_id, name },
      PlayerScan::Multiple => PlayerProjection::Absent(PlayerAbsenceReason::AmbiguousPlayerPayload)
    }
  }
}

enum PlayerObservation {
  Valid { world_id: u32, name: String },
  Invalid
}

fn scan_payload(input: &[u8], side: PayloadSide) -> Result<(PayloadScan, PlayerScan), StructuredChatError> {
  if input.len() > MAX_PAYLOAD_BYTES {
    return Err(StructuredChatError::PayloadTooLarge { side, len: input.len() });
  }
  let mut cursor = 0;
  let mut tokens = Vec::new();
  let mut first_item = FirstItemSelection::Absent;
  let mut item_count: usize = 0;
  let mut player = PlayerScan::None;
  while cursor < input.len() {
    if input[cursor] == END {
      return Err(StructuredChatError::InvalidMarker { side });
    }
    let position = cursor;
    let token = if input[cursor] == START {
      scan_chunk(input, &mut cursor, side)?
    } else {
      scan_text(input, &mut cursor, side)?
    };
    match &token.item {
      Some(ItemObservation::Decoded(item)) => {
        item_count = item_count.saturating_add(1);
        if matches!(first_item, FirstItemSelection::Absent) {
          first_item = FirstItemSelection::Decoded {
            position,
            payload: item.clone()
          };
        }
      }
      Some(ItemObservation::Unsupported) => {
        item_count = item_count.saturating_add(1);
        if matches!(first_item, FirstItemSelection::Absent) {
          first_item = FirstItemSelection::Unsupported { position };
        }
      }
      None => {}
    }
    if let Some(observation) = token.player {
      player.observe(observation);
    }
    tokens.push(token.token);
  }
  Ok((
    PayloadScan {
      tokens,
      first_item,
      item_count
    },
    player
  ))
}

fn scan_text(input: &[u8], cursor: &mut usize, side: PayloadSide) -> Result<ScannedToken, StructuredChatError> {
  let start = *cursor;
  while *cursor < input.len() && input[*cursor] != START && input[*cursor] != END {
    *cursor += 1;
  }
  let text = std::str::from_utf8(
    input
      .get(start..*cursor)
      .ok_or(StructuredChatError::Truncated { side })?
  )
  .map_err(|_| StructuredChatError::InvalidUtf8 { side })?;
  Ok(ScannedToken {
    token: PayloadToken::Text(text.to_owned()),
    item: None,
    player: None
  })
}

struct ScannedToken {
  token: PayloadToken,
  item: Option<ItemObservation>,
  player: Option<PlayerObservation>
}

enum ItemObservation {
  Decoded(FirstItemPayload),
  Unsupported
}

fn scan_chunk(input: &[u8], cursor: &mut usize, side: PayloadSide) -> Result<ScannedToken, StructuredChatError> {
  if input.get(*cursor) != Some(&START) {
    return Err(StructuredChatError::InvalidMarker { side });
  }
  *cursor += 1;
  let kind = *input.get(*cursor).ok_or(StructuredChatError::Truncated { side })?;
  *cursor += 1;
  let chunk_len = read_packed(input, cursor, side)? as usize;
  let body_end = (*cursor)
    .checked_add(chunk_len)
    .ok_or(StructuredChatError::LengthOverflow { side })?;
  let body = input
    .get(*cursor..body_end)
    .ok_or(StructuredChatError::Truncated { side })?;
  *cursor = body_end;
  if input.get(*cursor) != Some(&END) {
    return Err(StructuredChatError::InvalidMarker { side });
  }
  *cursor += 1;
  if kind == TYPE_LINK {
    if body.first().copied() == Some(LINK_SUBTYPE_PLAYER) {
      let (player, reason) = match decode_player(body, side) {
        Ok((world_id, name)) => (
          Some(PlayerObservation::Valid { world_id, name }),
          OpaqueReason::PlayerPayload
        ),
        Err(()) => (
          Some(PlayerObservation::Invalid),
          OpaqueReason::PlayerProjectionUnavailable
        )
      };
      return Ok(ScannedToken {
        token: PayloadToken::Opaque {
          kind,
          body: body.to_vec(),
          reason
        },
        item: None,
        player
      });
    }
    if body.first().copied() != Some(LINK_SUBTYPE_ITEM) {
      return Ok(ScannedToken {
        token: PayloadToken::Opaque {
          kind,
          body: body.to_vec(),
          reason: OpaqueReason::NonItemPayload
        },
        item: None,
        player: None
      });
    }
    return Ok(match decode_item(body, side) {
      Ok(item) => ScannedToken {
        token: PayloadToken::Item(item.clone()),
        item: Some(ItemObservation::Decoded(item)),
        player: None
      },
      Err(_) => ScannedToken {
        token: PayloadToken::Opaque {
          kind,
          body: body.to_vec(),
          reason: OpaqueReason::ItemProjectionUnavailable
        },
        item: Some(ItemObservation::Unsupported),
        player: None
      }
    });
  }
  Ok(ScannedToken {
    token: PayloadToken::Opaque {
      kind,
      body: body.to_vec(),
      reason: OpaqueReason::UnknownPayload
    },
    item: None,
    player: None
  })
}

fn decode_player(body: &[u8], side: PayloadSide) -> Result<(u32, String), ()> {
  let mut cursor = 1;
  if read_packed(body, &mut cursor, side).map_err(|_| ())? != 0 {
    return Err(());
  }
  let world_id = read_packed(body, &mut cursor, side).map_err(|_| ())?;
  if world_id == 0 || read_packed(body, &mut cursor, side).map_err(|_| ())? != 0 {
    return Err(());
  }
  if body.get(cursor).copied() != Some(LINK_BYTES) {
    return Err(());
  }
  cursor += 1;
  let name_len = usize::try_from(read_packed(body, &mut cursor, side).map_err(|_| ())?).map_err(|_| ())?;
  if name_len == 0 {
    return Err(());
  }
  let name_end = cursor.checked_add(name_len).ok_or(())?;
  if name_end != body.len() {
    return Err(());
  }
  let name = std::str::from_utf8(body.get(cursor..name_end).ok_or(())?).map_err(|_| ())?;
  if name.is_empty() {
    return Err(());
  }
  Ok((world_id, name.to_owned()))
}

fn read_packed(input: &[u8], cursor: &mut usize, side: PayloadSide) -> Result<u32, StructuredChatError> {
  let marker = *input.get(*cursor).ok_or(StructuredChatError::Truncated { side })?;
  *cursor += 1;
  match marker {
    0x00 => Err(StructuredChatError::InvalidLength { side }),
    0x01..=0xcf => Ok((marker - 1) as u32),
    0xf0..=0xfe => {
      let mask = (marker + 1) & 0x0f;
      let mut value = 0u32;
      for position in (0..4).rev() {
        if mask & (1 << position) == 0 {
          continue;
        }
        let byte = *input.get(*cursor).ok_or(StructuredChatError::Truncated { side })?;
        *cursor += 1;
        value |= (byte as u32) << (position * 8);
      }
      Ok(value)
    }
    _ => Err(StructuredChatError::InvalidLength { side })
  }
}

fn decode_item(body: &[u8], side: PayloadSide) -> Result<FirstItemPayload, StructuredChatError> {
  if body.first().copied() != Some(0x03) {
    return Err(StructuredChatError::InvalidPayload { side });
  }
  let mut cursor = 1;
  let raw = read_packed(body, &mut cursor, side)?;
  if body.get(cursor..) != Some(&[0x02, 0x01]) {
    return Err(StructuredChatError::InvalidPayload { side });
  }
  let (base_id, hq) = if raw >= ITEM_EVENT_OFFSET {
    return Err(StructuredChatError::UnsupportedItemVariant { side });
  } else if raw >= ITEM_HQ_OFFSET {
    let id = raw
      .checked_sub(ITEM_HQ_OFFSET)
      .ok_or(StructuredChatError::LengthOverflow { side })?;
    if id >= ITEM_COLLECTIBLE_OFFSET {
      return Err(StructuredChatError::UnsupportedItemVariant { side });
    }
    (id, Some(true))
  } else if raw >= ITEM_COLLECTIBLE_OFFSET {
    return Err(StructuredChatError::UnsupportedItemVariant { side });
  } else {
    (raw, Some(false))
  };
  if base_id == 0 {
    return Err(StructuredChatError::InvalidPayload { side });
  }
  Ok(FirstItemPayload { base_id, hq })
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::panic::{AssertUnwindSafe, catch_unwind};

  const NORMAL_ITEM_12537: &[u8] = &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0xf9, 0x02, 0x01, 0x03];
  const HQ_ITEM_12537: &[u8] = &[0x02, 0x27, 0x08, 0x03, 0xf6, 0x0f, 0x73, 0x39, 0x02, 0x01, 0x03];
  const PLAYER_ALICE_WORLD_21: &[u8] = &[
    0x02, 0x27, 0x0c, 0x01, 0x01, 0x16, 0x01, 0xff, 0x06, b'A', b'l', b'i', b'c', b'e', 0x03
  ];

  #[test]
  fn production_decoder_reads_normal_item_and_explicitly_absents_player() {
    let decoded = decode_structured_chat(b"Alice", NORMAL_ITEM_12537).unwrap();
    assert_eq!(decoded.message.first_item_base_id(), Some(12_537));
    assert_eq!(decoded.message.first_item_hq(), Some(false));
    assert_eq!(decoded.message.item_count, 1);
    assert_eq!(
      decoded.player,
      PlayerProjection::Absent(PlayerAbsenceReason::NoPlayerPayload)
    );
  }

  #[test]
  fn production_decoder_reads_hq_separately_from_base_id() {
    let decoded = decode_structured_chat(b"Alice", HQ_ITEM_12537).unwrap();
    assert_eq!(decoded.message.first_item_base_id(), Some(12_537));
    assert_eq!(decoded.message.first_item_hq(), Some(true));
    assert_eq!(decoded.message.item_count, 1);
  }

  #[test]
  fn production_decoder_projects_one_sender_player_link_and_keeps_raw_token() {
    let decoded = decode_structured_chat(PLAYER_ALICE_WORLD_21, &[]).unwrap();
    println!("structured_chat_player_projection world_id=21 name=Alice");
    assert_eq!(
      decoded.player,
      PlayerProjection::Present {
        world_id: 21,
        name: "Alice".to_owned()
      }
    );
    assert_eq!(
      decoded.sender.tokens,
      vec![PayloadToken::Opaque {
        kind: TYPE_LINK,
        body: vec![0x01, 0x01, 0x16, 0x01, 0xff, 0x06, b'A', b'l', b'i', b'c', b'e'],
        reason: OpaqueReason::PlayerPayload
      }]
    );
  }

  #[test]
  fn player_projection_is_sender_only_and_multiple_links_fail_closed() {
    let message_side = decode_structured_chat(&[], PLAYER_ALICE_WORLD_21).unwrap();
    assert_eq!(
      message_side.player,
      PlayerProjection::Absent(PlayerAbsenceReason::NoPlayerPayload)
    );
    assert!(matches!(message_side.message.tokens[0], PayloadToken::Opaque { .. }));

    let mut multiple = PLAYER_ALICE_WORLD_21.to_vec();
    multiple.extend_from_slice(PLAYER_ALICE_WORLD_21);
    let decoded = decode_structured_chat(&multiple, &[]).unwrap();
    assert_eq!(
      decoded.player,
      PlayerProjection::Absent(PlayerAbsenceReason::AmbiguousPlayerPayload)
    );
  }

  #[test]
  fn malformed_player_body_stays_opaque_and_absent() {
    let cases: &[(&[u8], PlayerAbsenceReason)] = &[
      (
        &[0x02, 0x27, 0x07, 0x01, 0x01, 0x16, 0x01, 0xff, 0x01, 0x03],
        PlayerAbsenceReason::InvalidPlayerPayload
      ),
      (
        &[0x02, 0x27, 0x08, 0x01, 0x01, 0x01, 0x01, 0xff, 0x02, b'A', 0x03],
        PlayerAbsenceReason::InvalidPlayerPayload
      ),
      (
        &[
          0x02, 0x27, 0x0d, 0x01, 0x01, 0x16, 0x01, 0xff, 0x06, b'A', b'l', b'i', b'c', b'e', 0x00, 0x03
        ],
        PlayerAbsenceReason::InvalidPlayerPayload
      ),
      (
        &[0x02, 0x27, 0x08, 0x01, 0x01, 0x16, 0x01, 0xff, 0x02, 0xff, 0x03],
        PlayerAbsenceReason::InvalidPlayerPayload
      )
    ];
    for (input, reason) in cases {
      let decoded = decode_structured_chat(input, &[]).unwrap();
      assert_eq!(decoded.player, PlayerProjection::Absent(*reason));
      assert!(matches!(
        decoded.sender.tokens[0],
        PayloadToken::Opaque {
          kind: TYPE_LINK,
          reason: OpaqueReason::PlayerProjectionUnavailable,
          ..
        }
      ));
    }
  }

  #[test]
  fn malformed_player_subtype_length_and_etx_are_not_promoted() {
    let unsupported_subtype = [0x02, 0x27, 0x03, 0x02, 0xaa, 0x03];
    let decoded = decode_structured_chat(&unsupported_subtype, &[]).unwrap();
    assert_eq!(
      decoded.player,
      PlayerProjection::Absent(PlayerAbsenceReason::NoPlayerPayload)
    );
    assert!(matches!(
      decoded.sender.tokens[0],
      PayloadToken::Opaque {
        reason: OpaqueReason::NonItemPayload,
        ..
      }
    ));
    assert!(matches!(
      decode_structured_chat(&[0x02, 0x27, 0x00, 0x03], &[]),
      Err(StructuredChatError::InvalidLength {
        side: PayloadSide::Sender
      })
    ));
    assert!(matches!(
      decode_structured_chat(&PLAYER_ALICE_WORLD_21[..PLAYER_ALICE_WORLD_21.len() - 1], &[]),
      Err(StructuredChatError::InvalidMarker {
        side: PayloadSide::Sender
      })
    ));
    assert!(matches!(
      decode_structured_chat(
        &[
          0x02, 0x27, 0x0c, 0x01, 0x01, 0x16, 0x01, 0xff, 0x06, b'A', b'l', b'i', b'c', b'e', 0x04
        ],
        &[]
      ),
      Err(StructuredChatError::InvalidMarker {
        side: PayloadSide::Sender
      })
    ));
  }

  #[test]
  fn first_item_projection_does_not_switch_to_a_subsequent_item() {
    let mut message = NORMAL_ITEM_12537.to_vec();
    message.extend_from_slice(HQ_ITEM_12537);
    let decoded = decode_structured_chat(b"Alice", &message).unwrap();
    assert_eq!(decoded.message.first_item_base_id(), Some(12_537));
    assert_eq!(decoded.message.first_item_hq(), Some(false));
    assert_eq!(decoded.message.item_count, 2);
    assert!(matches!(
      decoded.message.tokens[1],
      PayloadToken::Item(FirstItemPayload { hq: Some(true), .. })
    ));
  }

  #[test]
  fn unknown_payload_is_retained_opaque_and_not_promoted_to_player() {
    let input = [0x02, 0x55, 0x03, 0xaa, 0x03, 0x03];
    let decoded = decode_structured_chat(&input, &[]).unwrap();
    assert_eq!(
      decoded.sender.tokens,
      vec![PayloadToken::Opaque {
        kind: 0x55,
        body: vec![0xaa, 0x03],
        reason: OpaqueReason::UnknownPayload
      }]
    );
    assert_eq!(
      decoded.player,
      PlayerProjection::Absent(PlayerAbsenceReason::NoPlayerPayload)
    );
  }

  #[test]
  fn text_and_unknown_payload_bytes_are_owned_and_bounded() {
    let input = [
      b'c', b'a', b'f', b'e', 0xe2, 0x98, 0x95, 0x02, 0x55, 0x03, 0xaa, 0xbb, 0x03
    ];
    let decoded = decode_structured_chat(&input, &[]).unwrap();
    assert_eq!(decoded.sender.tokens[0], PayloadToken::Text("cafe☕".to_owned()));
    assert_eq!(
      decoded.sender.tokens[1],
      PayloadToken::Opaque {
        kind: 0x55,
        body: vec![0xaa, 0xbb],
        reason: OpaqueReason::UnknownPayload
      }
    );
  }

  #[test]
  fn non_item_0x27_payload_stays_opaque_before_a_real_item() {
    let non_item = [0x02, 0x27, 0x03, 0x02, 0xaa, 0x03];
    let mut input = non_item.to_vec();
    input.extend_from_slice(NORMAL_ITEM_12537);
    let decoded = decode_structured_chat(&[], &input).unwrap();
    assert_eq!(decoded.message.first_item_base_id(), Some(12_537));
    assert_eq!(decoded.message.first_item_position(), Some(non_item.len()));
    assert_eq!(decoded.message.item_count, 1);
    assert!(matches!(
      decoded.message.tokens[0],
      PayloadToken::Opaque {
        kind: TYPE_LINK,
        reason: OpaqueReason::NonItemPayload,
        ..
      }
    ));
  }

  #[test]
  fn unsupported_first_item_is_explicit_and_later_item_cannot_replace_it() {
    let unsupported = [0x02, 0x27, 0x08, 0x03, 0xf6, 0x07, 0xd2, 0x19, 0x02, 0x01, 0x03];
    let mut input = unsupported.to_vec();
    input.extend_from_slice(NORMAL_ITEM_12537);
    let decoded = decode_structured_chat(&[], &input).unwrap();
    assert_eq!(decoded.message.first_item_base_id(), None);
    assert_eq!(decoded.message.first_item_hq(), None);
    assert_eq!(decoded.message.first_item_position(), Some(0));
    assert_eq!(decoded.message.item_count, 2);
    assert_eq!(
      decoded.message.first_item,
      FirstItemSelection::Unsupported { position: 0 }
    );
    assert!(matches!(
      decoded.message.tokens[0],
      PayloadToken::Opaque {
        reason: OpaqueReason::ItemProjectionUnavailable,
        ..
      }
    ));
    assert!(matches!(decoded.message.tokens[1], PayloadToken::Item(_)));
  }

  #[test]
  fn decoded_first_item_remains_selected_when_later_item_is_unsupported() {
    let unsupported = [0x02, 0x27, 0x08, 0x03, 0xf6, 0x07, 0xd2, 0x19, 0x02, 0x01, 0x03];
    let mut input = NORMAL_ITEM_12537.to_vec();
    input.extend_from_slice(&unsupported);
    let decoded = decode_structured_chat(&[], &input).unwrap();
    assert_eq!(decoded.message.first_item_base_id(), Some(12_537));
    assert_eq!(decoded.message.first_item_hq(), Some(false));
    assert_eq!(decoded.message.first_item_position(), Some(0));
    assert_eq!(decoded.message.item_count, 2);
    assert!(matches!(
      decoded.message.tokens[1],
      PayloadToken::Opaque {
        reason: OpaqueReason::ItemProjectionUnavailable,
        ..
      }
    ));
  }

  #[test]
  fn extended_packed_integers_follow_presence_mask_and_little_endian_positions() {
    let mut cursor = 0;
    assert_eq!(read_packed(&[0xf0, 0xcf], &mut cursor, PayloadSide::Message), Ok(207));
    let mut cursor = 0;
    assert_eq!(
      read_packed(&[0xf1, 0x10], &mut cursor, PayloadSide::Message),
      Ok(0x1000)
    );
    let mut cursor = 0;
    assert_eq!(
      read_packed(&[0xf4, 0x01, 0x02], &mut cursor, PayloadSide::Message),
      Ok(0x01_00_02)
    );
  }

  #[test]
  fn malformed_item_body_is_opaque_but_malformed_envelope_is_an_error() {
    let malformed_item = [0x02, 0x27, 0x03, 0x03, 0x02, 0x03];
    let decoded = decode_structured_chat(&[], &malformed_item).unwrap();
    assert_eq!(
      decoded.message.first_item,
      FirstItemSelection::Unsupported { position: 0 }
    );
    assert_eq!(decoded.message.item_count, 1);
    assert!(matches!(
      decoded.message.tokens[0],
      PayloadToken::Opaque {
        kind: TYPE_LINK,
        ref body,
        reason: OpaqueReason::ItemProjectionUnavailable
      } if body == &vec![0x03, 0x02]
    ));
    assert!(matches!(
      decode_structured_chat(&[], &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30]),
      Err(StructuredChatError::Truncated {
        side: PayloadSide::Message
      })
    ));
  }

  #[test]
  fn malformed_and_unsupported_payloads_fail_without_panicking() {
    let malformed: &[&[u8]] = &[
      &[0x02],
      &[0x02, 0x10],
      &[0x02, 0x10, 0x02],
      &[0x02, 0x10, 0x01, 0x04],
      &[0x02, 0x10, 0x00, 0x03],
      &[0x02, 0x10, 0xf2, 0xff],
      &[0x02, 0x10, 0xf6, 0xff, 0xff],
      &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0x03],
      &[0x02, 0x55, 0xd0, 0x03],
      &[0x02, 0x55, 0xef, 0x03],
      &[0x02, 0x55, 0xff, 0x03],
      &[0xff],
      &[0x03]
    ];
    for input in malformed {
      let result = catch_unwind(AssertUnwindSafe(|| decode_structured_chat(input, &[])));
      assert!(result.is_ok(), "decoder panicked for {input:02x?}");
      assert!(
        result.unwrap().is_err(),
        "decoder accepted malformed bytes: {input:02x?}"
      );
    }
    assert!(matches!(
      decode_structured_chat(&vec![b'a'; MAX_PAYLOAD_BYTES + 1], &[]),
      Err(StructuredChatError::PayloadTooLarge {
        side: PayloadSide::Sender,
        ..
      })
    ));
    let unsupported = decode_structured_chat(
      HQ_ITEM_12537,
      &[0x02, 0x27, 0x08, 0x03, 0xf6, 0x07, 0xd2, 0x19, 0x02, 0x01, 0x03]
    )
    .unwrap();
    assert_eq!(
      unsupported.message.first_item,
      FirstItemSelection::Unsupported { position: 0 }
    );
  }
}
