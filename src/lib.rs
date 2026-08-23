use std::fmt;
use std::fs::File;
use std::io::{self, Read};

pub const UUID_LEN: usize = 36;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UuidError {
    Length { found: usize },
    Separator { position: usize },
    Character { position: usize, found: char },
    Version { found: char },
    Variant { found: char },
}

impl fmt::Display for UuidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UuidError::Length { found } => {
                write!(f, "expected {UUID_LEN} characters, found {found}")
            }
            UuidError::Separator { position } => {
                write!(f, "expected '-' at position {position}")
            }
            UuidError::Character { position, found } => {
                write!(f, "expected hex digit at position {position}, found {found:?}")
            }
            UuidError::Version { found } => {
                write!(f, "expected version 4, found {found:?}")
            }
            UuidError::Variant { found } => {
                write!(f, "expected RFC 4122 variant, found {found:?}")
            }
        }
    }
}

impl std::error::Error for UuidError {}

pub fn uuid_v4_from_bytes(mut bytes: [u8; 16]) -> String {
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(UUID_LEN);

    for (index, byte) in bytes.iter().enumerate() {
        if matches!(index, 4 | 6 | 8 | 10) {
            out.push('-');
        }
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }

    out
}

pub fn uuid_v4() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(uuid_v4_from_bytes(bytes))
}

pub fn validate(input: &str) -> Result<(), UuidError> {
    let chars: Vec<char> = input.chars().collect();
    if chars.len() != UUID_LEN {
        return Err(UuidError::Length { found: chars.len() });
    }

    for position in [8, 13, 18, 23] {
        if chars[position] != '-' {
            return Err(UuidError::Separator { position });
        }
    }

    for (position, ch) in chars.iter().enumerate() {
        if matches!(position, 8 | 13 | 18 | 23) {
            continue;
        }
        if !ch.is_ascii_hexdigit() {
            return Err(UuidError::Character {
                position,
                found: *ch,
            });
        }
    }

    let version = chars[14];
    if version != '4' {
        return Err(UuidError::Version { found: version });
    }

    let variant = chars[19].to_ascii_lowercase();
    if !matches!(variant, '8' | '9' | 'a' | 'b') {
        return Err(UuidError::Variant { found: chars[19] });
    }

    Ok(())
}

pub fn is_valid(input: &str) -> bool {
    validate(input).is_ok()
}

pub fn parse(input: &str) -> Result<[u8; 16], UuidError> {
    validate(input)?;

    let mut bytes = [0u8; 16];
    let mut index = 0usize;
    let mut high_nibble = true;

    for ch in input.chars() {
        if ch == '-' {
            continue;
        }
        let value = ch.to_digit(16).expect("validated hex digit") as u8;
        if high_nibble {
            bytes[index] = value << 4;
            high_nibble = false;
        } else {
            bytes[index] |= value;
            index += 1;
            high_nibble = true;
        }
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forces_version_and_variant() {
        let id = uuid_v4_from_bytes([0u8; 16]);
        assert_eq!(id, "00000000-0000-4000-8000-000000000000");
    }

    #[test]
    fn parses_known_uuid() {
        let id = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        let bytes = parse(id).expect("valid uuid");
        assert_eq!(uuid_v4_from_bytes(bytes), id);
    }

    #[test]
    fn rejects_bad_version() {
        let err = validate("f47ac10b-58cc-3372-a567-0e02b2c3d479").unwrap_err();
        assert!(matches!(err, UuidError::Version { found: '3' }));
    }
}
