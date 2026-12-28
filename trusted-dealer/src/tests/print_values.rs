use frost_ed448 as frost;

use frost::keys::{IdentifierList, PublicKeyPackage, SecretShare};
use frost::Identifier;
use itertools::Itertools;
use rand::thread_rng;
use std::collections::BTreeMap;
use std::io::BufWriter;

use trusted_dealer::inputs::print_values;
use trusted_dealer::inputs::Config;
use trusted_dealer::trusted_dealer_keygen::{split_secret, trusted_dealer_keygen};

fn build_output(shares: BTreeMap<Identifier, SecretShare>, pubkeys: PublicKeyPackage) -> String {
    let pub_key_package = format!(
        "Public key package:\n{}",
        serde_json::to_string(&pubkeys).unwrap()
    );

    let mut out = pub_key_package;

    for (k, v) in shares.iter().sorted_by_key(|x| x.0) {
        out = out
            + &format!("\nParticipant: {}", hex::encode(k.serialize()))
            + &format!("\nSecret share:\n{}", serde_json::to_string(v).unwrap())
    }

    out + "\n"
}

#[test]
fn check_output_without_secret() {
    let mut buf = BufWriter::new(Vec::new());
    let mut rng = thread_rng();
    let config = Config {
        min_signers: 2,
        max_signers: 3,
        secret: Vec::new(),
    };
    let identifiers = IdentifierList::Default;
    let (shares, pubkeys) = trusted_dealer_keygen(&config, identifiers, &mut rng).unwrap();

    print_values(&shares, &pubkeys, &mut buf).unwrap(); // TODO: do we need shares here?

    let out = String::from_utf8(buf.into_inner().unwrap()).unwrap();

    assert_eq!(out, build_output(shares, pubkeys));
}

#[test]
fn check_output_with_secret() {
    let mut buf = BufWriter::new(Vec::new());
    let mut rng = thread_rng();
    let secret: Vec<u8> = vec![87, 215, 184, 0, 196, 66, 228, 53, 179, 120, 9, 129, 203, 108, 234, 31, 65, 146, 181, 134, 52, 140, 72, 56, 29, 51, 221, 174, 217, 32, 236, 2, 153, 210, 18, 121, 188, 244, 106, 219, 99, 37, 185, 12, 127, 232, 138, 40, 1, 96, 155, 155, 145, 107, 71, 1, 0];
    let config = Config {
        min_signers: 2,
        max_signers: 3,
        secret,
    };
    let (shares, pubkeys) = split_secret(&config, IdentifierList::Default, &mut rng).unwrap();

    print_values(&shares, &pubkeys, &mut buf).unwrap();

    let out = String::from_utf8(buf.into_inner().unwrap()).unwrap();

    assert_eq!(out, build_output(shares, pubkeys));
}

#[test]
fn check_output_with_large_num_of_signers() {
    let mut buf = BufWriter::new(Vec::new());
    let mut rng = thread_rng();
    let config = Config {
        min_signers: 10,
        max_signers: 20,
        secret: Vec::new(),
    };
    let (shares, pubkeys) =
        trusted_dealer_keygen(&config, IdentifierList::Default, &mut rng).unwrap();

    print_values(&shares, &pubkeys, &mut buf).unwrap();

    let out = String::from_utf8(buf.into_inner().unwrap()).unwrap();

    assert_eq!(out, build_output(shares, pubkeys));
}

#[test]
fn check_output_with_secret_with_large_num_of_signers() {
    let mut buf = BufWriter::new(Vec::new());
    let mut rng = thread_rng();
    let secret: Vec<u8> = vec![87, 215, 184, 0, 196, 66, 228, 53, 179, 120, 9, 129, 203, 108, 234, 31, 65, 146, 181, 134, 52, 140, 72, 56, 29, 51, 221, 174, 217, 32, 236, 2, 153, 210, 18, 121, 188, 244, 106, 219, 99, 37, 185, 12, 127, 232, 138, 40, 1, 96, 155, 155, 145, 107, 71, 1, 0];
    let config = Config {
        min_signers: 10,
        max_signers: 20,
        secret,
    };
    let (shares, pubkeys) = split_secret(&config, IdentifierList::Default, &mut rng).unwrap();

    print_values(&shares, &pubkeys, &mut buf).unwrap();

    let out = String::from_utf8(buf.into_inner().unwrap()).unwrap();

    assert_eq!(out, build_output(shares, pubkeys));
}
