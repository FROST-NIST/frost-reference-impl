mod helpers;

use frost_ed448 as frost;

use frost::aggregate;
use frost::keys::IdentifierList;
use helpers::signature_gen::{key_package, round_1, round_2};
use rand::thread_rng;
use trusted_dealer::inputs::Config;
use trusted_dealer::trusted_dealer_keygen::split_secret;

use trusted_dealer::trusted_dealer_keygen::trusted_dealer_keygen;

#[test]
fn check_keygen_with_dealer() {
    let mut rng = thread_rng();
    let config = Config {
        min_signers: 2,
        max_signers: 3,
        secret: Vec::new(),
    };
    let (shares, pubkeys) =
        trusted_dealer_keygen(&config, IdentifierList::Default, &mut rng).unwrap();

    let key_packages = key_package(&shares);
    let (nonces, commitments) = round_1(config.min_signers, &mut rng, &key_packages);
    let message = "i am a message".as_bytes();
    let (signing_package, signature_shares) = round_2(nonces, &key_packages, commitments, message);
    let group_signature = aggregate(&signing_package, &signature_shares, &pubkeys).unwrap();
    let verify_signature = pubkeys.verifying_key().verify(message, &group_signature);

    assert!(verify_signature.is_ok());
}

#[test]
fn check_keygen_with_dealer_with_large_num_of_signers() {
    let mut rng = thread_rng();
    let config = Config {
        min_signers: 14,
        max_signers: 20,
        secret: Vec::new(),
    };
    let (shares, pubkeys) =
        trusted_dealer_keygen(&config, IdentifierList::Default, &mut rng).unwrap();

    let key_packages = key_package(&shares);
    let (nonces, commitments) = round_1(config.min_signers, &mut rng, &key_packages);
    let message = "i am a message".as_bytes();
    let (signing_package, signature_shares) = round_2(nonces, &key_packages, commitments, message);
    let group_signature = aggregate(&signing_package, &signature_shares, &pubkeys).unwrap();
    let verify_signature = pubkeys.verifying_key().verify(message, &group_signature);

    assert!(verify_signature.is_ok());
}

#[test]
fn check_keygen_with_dealer_with_secret() {
    let mut rng = thread_rng();
    let secret: Vec<u8> = vec![
        87, 215, 184, 0, 196, 66, 228, 53, 179, 120, 9, 129, 203, 108, 234, 31, 65, 146, 181, 134,
        52, 140, 72, 56, 29, 51, 221, 174, 217, 32, 236, 2, 153, 210, 18, 121, 188, 244, 106, 219,
        99, 37, 185, 12, 127, 232, 138, 40, 1, 96, 155, 155, 145, 107, 71, 1, 0,
    ];
    let secret_config = Config {
        min_signers: 2,
        max_signers: 3,
        secret,
    };

    let (shares, pubkeys) =
        split_secret(&secret_config, IdentifierList::Default, &mut rng).unwrap();
    let key_packages = key_package(&shares);
    let (nonces, commitments) = round_1(secret_config.min_signers, &mut rng, &key_packages);
    let message = "i am a message".as_bytes();
    let (signing_package, signature_shares) = round_2(nonces, &key_packages, commitments, message);
    let group_signature = aggregate(&signing_package, &signature_shares, &pubkeys).unwrap();
    let verify_signature = pubkeys.verifying_key().verify(message, &group_signature);

    assert!(verify_signature.is_ok());
}

#[test]
fn check_keygen_with_dealer_with_secret_with_large_num_of_signers() {
    let mut rng = thread_rng();
    let secret: Vec<u8> = vec![
        87, 215, 184, 0, 196, 66, 228, 53, 179, 120, 9, 129, 203, 108, 234, 31, 65, 146, 181, 134,
        52, 140, 72, 56, 29, 51, 221, 174, 217, 32, 236, 2, 153, 210, 18, 121, 188, 244, 106, 219,
        99, 37, 185, 12, 127, 232, 138, 40, 1, 96, 155, 155, 145, 107, 71, 1, 0,
    ];
    let secret_config = Config {
        min_signers: 14,
        max_signers: 20,
        secret,
    };
    let (shares, pubkeys) =
        split_secret(&secret_config, IdentifierList::Default, &mut rng).unwrap();
    let key_packages = key_package(&shares);
    let (nonces, commitments) = round_1(secret_config.min_signers, &mut rng, &key_packages);
    let message = "i am a message".as_bytes();
    let (signing_package, signature_shares) = round_2(nonces, &key_packages, commitments, message);
    let group_signature = aggregate(&signing_package, &signature_shares, &pubkeys).unwrap();
    let verify_signature = pubkeys.verifying_key().verify(message, &group_signature);

    assert!(verify_signature.is_ok());
}
