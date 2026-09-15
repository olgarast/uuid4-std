use uuid4::{is_valid, parse, uuid_v4_from_bytes, validate, UuidError};

const SAMPLE: &str = "f47ac10b-58cc-4372-a567-0e02b2c3d479";

#[test]
fn generated_uuid_has_version_and_variant() {
    let id = uuid_v4_from_bytes([0u8; 16]);
    assert_eq!(id.len(), 36);
    assert_eq!(&id[14..15], "4");
    assert_eq!(&id[19..20], "8");
}

#[test]
fn sample_uuid_is_valid() {
    assert!(is_valid(SAMPLE));
}

#[test]
fn uppercase_hex_is_valid() {
    assert!(is_valid("F47AC10B-58CC-4372-A567-0E02B2C3D479"));
}

#[test]
fn rejects_wrong_length() {
    let err = validate("f47ac10b-58cc-4372-a567-0e02b2c3d47").unwrap_err();
    assert!(matches!(err, UuidError::Length { found: 35 }));
}

#[test]
fn rejects_bad_separator() {
    let err = validate("f47ac10b_58cc-4372-a567-0e02b2c3d479").unwrap_err();
    assert!(matches!(err, UuidError::Separator { position: 8 }));
}

#[test]
fn rejects_non_hex_character() {
    let err = validate("f47ac10b-58cc-4372-a567-0e02b2c3d47z").unwrap_err();
    assert!(matches!(
        err,
        UuidError::Character {
            position: 35,
            found: 'z'
        }
    ));
}

#[test]
fn rejects_bad_variant() {
    let err = validate("f47ac10b-58cc-4372-c567-0e02b2c3d479").unwrap_err();
    assert!(matches!(err, UuidError::Variant { found: 'c' }));
}

#[test]
fn parses_and_round_trips() {
    let bytes = parse(SAMPLE).expect("valid uuid");
    assert_eq!(uuid_v4_from_bytes(bytes), SAMPLE);
}
