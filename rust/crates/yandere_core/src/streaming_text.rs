//! Decoding for text assets read through the managed File.ReadAllText API.
use std::borrow::Cow;

pub(crate) fn decode(bytes: &[u8]) -> Cow<'_, str> {
    match bytes {
        [0xff, 0xfe, 0x00, 0x00, rest @ ..] => decode_utf32(rest, u32::from_le_bytes).into(),
        [0x00, 0x00, 0xfe, 0xff, rest @ ..] => decode_utf32(rest, u32::from_be_bytes).into(),
        [0xff, 0xfe, rest @ ..] => decode_utf16(rest, u16::from_le_bytes).into(),
        [0xfe, 0xff, rest @ ..] => decode_utf16(rest, u16::from_be_bytes).into(),
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest),
        _ => String::from_utf8_lossy(bytes),
    }
}

fn decode_utf16(bytes: &[u8], read_unit: fn([u8; 2]) -> u16) -> String {
    let (units, remainder) = bytes.as_chunks::<2>();
    let mut text: String = char::decode_utf16(units.iter().copied().map(read_unit))
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect();
    if !remainder.is_empty() {
        text.push(char::REPLACEMENT_CHARACTER);
    }
    text
}

fn decode_utf32(bytes: &[u8], read_unit: fn([u8; 4]) -> u32) -> String {
    let (units, remainder) = bytes.as_chunks::<4>();
    let mut text: String = units
        .iter()
        .copied()
        .map(read_unit)
        .map(|unit| char::from_u32(unit).unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect();
    if !remainder.is_empty() {
        text.push(char::REPLACEMENT_CHARACTER);
    }
    text
}
