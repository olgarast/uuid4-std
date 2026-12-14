use uuid4::{is_valid, parse, uuid_v4_from_bytes};

#[test]
fn uppercase_uuid_is_valid() {
    let id = "F47AC10B-58CC-4372-A567-0E02B2C3D479";
    assert!(is_valid(id));
}

#[test]
fn uppercase_round_trip_keeps_canonical_case() {
    let id = "F47AC10B-58CC-4372-A567-0E02B2C3D479";
    let bytes = parse(id).expect("valid uuid");
    assert_eq!(
        uuid_v4_from_bytes(bytes),
        "f47ac10b-58cc-4372-a567-0e02b2c3d479"
    );
}
