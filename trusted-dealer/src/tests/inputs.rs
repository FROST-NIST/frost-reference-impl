use std::io::BufWriter;

use frost_ed448 as frost;

use frost::Error;
use trusted_dealer::inputs::{request_inputs, Config};

#[test]
fn check_valid_input_for_signers() {
    let mut buf = BufWriter::new(Vec::new());
    let config = Config {
        min_signers: 2,
        max_signers: 3,
        secret: Vec::new(),
    };

    let mut valid_input = "2\n3\n\n".as_bytes();
    let expected = request_inputs(&mut valid_input, &mut buf).unwrap();

    assert_eq!(expected, config);
}

#[test]
fn return_error_if_min_participant_greater_than_max_participant() {
    let mut buf = BufWriter::new(Vec::new());
    let mut invalid_input = "4\n3\n\n".as_bytes();
    let expected = request_inputs(&mut invalid_input, &mut buf).unwrap_err();

    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::InvalidMinSigners
    );
}

#[test]
fn return_error_if_min_participant_is_less_than_2() {
    let mut buf = BufWriter::new(Vec::new());
    let mut invalid_input = "1\n3\n\n".as_bytes();
    let expected = request_inputs(&mut invalid_input, &mut buf).unwrap_err();

    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::InvalidMinSigners
    );
}

#[test]
fn return_error_if_max_participant_is_less_than_2() {
    let mut buf = BufWriter::new(Vec::new());
    let mut invalid_input = "2\n1\n\n".as_bytes();
    let expected = request_inputs(&mut invalid_input, &mut buf).unwrap_err();

    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::InvalidMaxSigners
    );
}

// Testing inclusion of secret input

#[test]
fn check_valid_input_with_secret() {
    let mut buf = BufWriter::new(Vec::new());
    let mut valid_input =
        "3\n6\n57d7b800c442e435b3780981cb6cea1f4192b586348c48381d33ddaed920ec0299d21279bcf46adb6325b90c7fe88a2801609b9b916b470100\n".as_bytes();
    let config = request_inputs(&mut valid_input, &mut buf).unwrap();

    let secret: Vec<u8> = vec![87, 215, 184, 0, 196, 66, 228, 53, 179, 120, 9, 129, 203, 108, 234, 31, 65, 146, 181, 134, 52, 140, 72, 56, 29, 51, 221, 174, 217, 32, 236, 2, 153, 210, 18, 121, 188, 244, 106, 219, 99, 37, 185, 12, 127, 232, 138, 40, 1, 96, 155, 155, 145, 107, 71, 1, 0];
    let expected = Config {
        min_signers: 3,
        max_signers: 6,
        secret,
    };

    assert_eq!(expected, config)
}

#[test]
fn return_error_if_invalid_min_signers_input() {
    let mut buf = BufWriter::new(Vec::new());
    let mut invalid_input = "hello\n6\n\n".as_bytes();
    let expected = request_inputs(&mut invalid_input, &mut buf).unwrap_err();

    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::InvalidMinSigners
    );
}

#[test]
fn return_error_if_invalid_max_signers_input() {
    let mut buf = BufWriter::new(Vec::new());
    let mut invalid_input = "4\nworld\n\n".as_bytes();
    let expected = request_inputs(&mut invalid_input, &mut buf).unwrap_err();

    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::InvalidMaxSigners
    );
}

#[test]
fn return_malformed_signing_key_error_if_secret_is_invalid() {
    let mut buf = BufWriter::new(Vec::new());
    let mut secret_input = "4\n6\nasecret\n".as_bytes();
    let expected = request_inputs(&mut secret_input, &mut buf).unwrap_err();

    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::MalformedSigningKey
    );
}
