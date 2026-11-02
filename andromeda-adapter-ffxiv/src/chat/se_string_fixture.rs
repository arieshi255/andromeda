//! Bounded, test-only SeString evidence from Dalamud tag 14 at
//! `c6117c9aa385e6ec1e3314e88b25e814714b15dd`.
//!
//! This is an independent parser for the source-derived vectors recorded in
//! `.slim/deepwork/discordbridge-port/g0-parity-matrix.md`.  It is not a game
//! hook, ABI, profile, or claim of equivalence with the SDK15 runtime used by
//! the plugin; that runtime identity remains uncertain.  No Dalamud
//! implementation is copied here.

const START: u8 = 0x02;
const END: u8 = 0x03;
const TYPE_NEW_LINE: u8 = 0x10;
const TYPE_EMPHASIS_ITALIC: u8 = 0x1a;
const TYPE_ITEM: u8 = 0x27;
const ITEM_COLLECTIBLE_OFFSET: u32 = 500_000;
const ITEM_HQ_OFFSET: u32 = 1_000_000;
const ITEM_EVENT_OFFSET: u32 = 2_000_000;

#[derive(Debug, PartialEq, Eq)]
enum Token {
  Text(String),
  NewLine,
  EmphasisItalic(bool),
  Item { id: u32, hq: bool },
  Opaque { kind: u8, body: Vec<u8> }
}

#[derive(Debug, PartialEq, Eq)]
struct Parsed {
  tokens: Vec<Token>,
  consumed: usize
}

#[derive(Debug, PartialEq, Eq)]
enum Error {
  Truncated,
  InvalidUtf8,
  InvalidMarker,
  InvalidLength,
  LengthOverflow,
  InvalidPayload,
  UnsupportedItemVariant
}

/// Decode only the packed forms needed by the independent source vectors.
///
/// Dalamud's tag-14 Payload.GetInteger semantics subtract one from direct
/// markers below D0; marker zero is therefore invalid.  The source-derived
/// item vectors use F2 + two big-endian bytes and F6 + three big-endian bytes.
/// Other marker forms are rejected rather than guessed.
fn read_packed(input: &[u8], cursor: &mut usize) -> Result<u32, Error> {
  let marker = *input.get(*cursor).ok_or(Error::Truncated)?;
  *cursor += 1;
  match marker {
    0x00 => Err(Error::InvalidLength),
    0x01..=0xcf => Ok((marker - 1) as u32),
    0xf2 => {
      let end = (*cursor).checked_add(2).ok_or(Error::LengthOverflow)?;
      let bytes = input.get(*cursor..end).ok_or(Error::Truncated)?;
      *cursor = end;
      Ok(u16::from_be_bytes([bytes[0], bytes[1]]) as u32)
    }
    0xf6 => {
      let end = (*cursor).checked_add(3).ok_or(Error::LengthOverflow)?;
      let bytes = input.get(*cursor..end).ok_or(Error::Truncated)?;
      *cursor = end;
      Ok(((bytes[0] as u32) << 16) | ((bytes[1] as u32) << 8) | bytes[2] as u32)
    }
    0xd0..=0xef | 0xf0..=0xf1 | 0xf3..=0xf5 | 0xf7..=0xff => Err(Error::InvalidLength)
  }
}

fn item_from_body(body: &[u8]) -> Result<Token, Error> {
  if body.first().copied() != Some(0x03) {
    return Err(Error::InvalidPayload);
  }
  let mut cursor = 1;
  let raw = read_packed(body, &mut cursor)?;
  if body.get(cursor..) != Some(&[0x02, 0x01]) {
    return Err(Error::InvalidPayload);
  }
  let (id, hq) = if raw >= ITEM_EVENT_OFFSET {
    return Err(Error::UnsupportedItemVariant);
  } else if raw >= ITEM_HQ_OFFSET {
    let id = raw.checked_sub(ITEM_HQ_OFFSET).ok_or(Error::LengthOverflow)?;
    if id >= ITEM_COLLECTIBLE_OFFSET {
      return Err(Error::UnsupportedItemVariant);
    }
    (id, true)
  } else if raw >= ITEM_COLLECTIBLE_OFFSET {
    return Err(Error::UnsupportedItemVariant);
  } else {
    (raw, false)
  };
  if id == 0 {
    return Err(Error::InvalidPayload);
  }
  Ok(Token::Item { id, hq })
}

fn chunk(input: &[u8], cursor: &mut usize) -> Result<Token, Error> {
  if input.get(*cursor) != Some(&START) {
    return Err(Error::InvalidMarker);
  }
  *cursor += 1;
  let kind = *input.get(*cursor).ok_or(Error::Truncated)?;
  *cursor += 1;
  let chunk_len = usize::try_from(read_packed(input, cursor)?).map_err(|_| Error::LengthOverflow)?;
  let body_len = chunk_len;
  let body_end = (*cursor).checked_add(body_len).ok_or(Error::LengthOverflow)?;
  let body = input.get(*cursor..body_end).ok_or(Error::Truncated)?;
  *cursor = body_end;
  if input.get(*cursor) != Some(&END) {
    return Err(Error::InvalidMarker);
  }
  *cursor += 1;

  match kind {
    TYPE_NEW_LINE if body.is_empty() => Ok(Token::NewLine),
    TYPE_NEW_LINE => Err(Error::InvalidPayload),
    TYPE_EMPHASIS_ITALIC if body.len() == 1 && matches!(body[0], 1 | 2) => Ok(Token::EmphasisItalic(body[0] == 2)),
    TYPE_EMPHASIS_ITALIC => Err(Error::InvalidPayload),
    TYPE_ITEM => item_from_body(body),
    _ => Ok(Token::Opaque {
      kind,
      body: body.to_vec()
    })
  }
}

fn tokenize(input: &[u8]) -> Result<Parsed, Error> {
  let mut cursor = 0;
  let mut tokens = Vec::new();
  while cursor < input.len() {
    if input[cursor] == START {
      tokens.push(chunk(input, &mut cursor)?);
      continue;
    }
    if input[cursor] == END {
      return Err(Error::InvalidMarker);
    }
    let start = cursor;
    while cursor < input.len() && !matches!(input[cursor], START | END) {
      cursor += 1;
    }
    let text = std::str::from_utf8(&input[start..cursor]).map_err(|_| Error::InvalidUtf8)?;
    tokens.push(Token::Text(text.to_owned()));
  }
  Ok(Parsed {
    tokens,
    consumed: cursor
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn static_upstream_newline_literal_is_exact() {
    let parsed = tokenize(&[0x02, 0x10, 0x01, 0x03]).unwrap();
    assert_eq!(parsed.tokens, vec![Token::NewLine]);
    assert_eq!(parsed.consumed, 4);
  }

  #[test]
  fn text_unicode_and_supported_formatting_are_preserved() {
    let bytes = [
      b'c', b'a', b'f', b'e', 0xe2, 0x98, 0x95, 0x02, 0x1a, 0x02, 0x02, 0x03, b' ', 0x02, 0x1a, 0x02, 0x01, 0x03
    ];
    let parsed = tokenize(&bytes).unwrap();
    assert_eq!(
      parsed.tokens,
      vec![
        Token::Text("cafe☕".to_owned()),
        Token::EmphasisItalic(true),
        Token::Text(" ".to_owned()),
        Token::EmphasisItalic(false)
      ]
    );
    assert_eq!(parsed.consumed, bytes.len());
  }

  #[test]
  fn independent_item_vectors_decode_and_consume_exactly() {
    let normal = [0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0xf9, 0x02, 0x01, 0x03];
    let normal_parsed = tokenize(&normal).unwrap();
    assert_eq!(normal_parsed.tokens, vec![Token::Item { id: 12_537, hq: false }]);
    assert_eq!(normal_parsed.consumed, normal.len());
    assert!(!matches!(normal_parsed.tokens.as_slice(), [Token::Opaque { .. }]));

    let hq = [0x02, 0x27, 0x08, 0x03, 0xf6, 0x0f, 0x73, 0x39, 0x02, 0x01, 0x03];
    let hq_parsed = tokenize(&hq).unwrap();
    assert_eq!(hq_parsed.tokens, vec![Token::Item { id: 12_537, hq: true }]);
    assert_eq!(hq_parsed.consumed, hq.len());
    assert!(!matches!(hq_parsed.tokens.as_slice(), [Token::Opaque { .. }]));

    println!("SESTRING_ITEM_BODY_DONE");
  }

  #[test]
  fn unknown_control_is_explicitly_opaque_not_a_player_or_world() {
    let bytes = [0x02, 0x55, 0x03, 0xaa, 0x03, 0x03];
    let parsed = tokenize(&bytes).unwrap();
    assert_eq!(
      parsed.tokens,
      vec![Token::Opaque {
        kind: 0x55,
        body: vec![0xaa, 0x03]
      }]
    );
    assert_eq!(parsed.consumed, bytes.len());
  }

  #[test]
  fn malformed_controls_and_utf8_are_rejected_without_partial_reads() {
    let cases: &[&[u8]] = &[
      &[0x02],
      &[0x02, 0x10],
      &[0x02, 0x10, 0x02],
      &[0x02, 0x10, 0x01, 0x04],
      &[0x02, 0x10, 0x00, 0x03],
      &[0x02, 0x10, 0xf2, 0xff],
      &[0x02, 0x10, 0xf6, 0xff, 0xff],
      &[0x02, 0x10, 0xd0, 0x03],
      &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0xf9, 0x02, 0x00, 0x03],
      &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0x03],
      &[0x02, 0x1a, 0x02, 0x03, 0x03]
    ];
    for bytes in cases {
      assert!(tokenize(bytes).is_err(), "accepted malformed bytes: {bytes:02x?}");
    }
    assert_eq!(
      tokenize(&[0x02, 0x27, 0x08, 0x03, 0xf6, 0x07, 0xd2, 0x19, 0x02, 0x01, 0x03]),
      Err(Error::UnsupportedItemVariant)
    );
    assert_eq!(
      tokenize(&[0x02, 0x27, 0x08, 0x03, 0xf6, 0x1e, 0xb5, 0x79, 0x02, 0x01, 0x03]),
      Err(Error::UnsupportedItemVariant)
    );
    assert_eq!(tokenize(&[0xff]), Err(Error::InvalidUtf8));
    assert_eq!(tokenize(&[0x03]), Err(Error::InvalidMarker));
  }
}
