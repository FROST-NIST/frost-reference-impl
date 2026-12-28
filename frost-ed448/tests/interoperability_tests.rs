use frost_ed448::*;
use rand::thread_rng;

mod helpers;

fn check_interoperability(
    msg: &[u8],
    group_signature: frost_core::Signature<Ed448Shake256>,
    group_pubkey: frost_core::VerifyingKey<Ed448Shake256>,
) {
    // Check that the threshold signature can be verified by OpenSSL as a
    // plain Ed448 signature (interoperability test)
    assert!(helpers::openssl_verifies(
        msg,
        &group_signature,
        &group_pubkey
    ));

    // Check that the same signature is rejected for a different message
    let mut altered_msg = msg.to_vec();
    altered_msg.push(0);
    assert!(!helpers::openssl_verifies(
        &altered_msg,
        &group_signature,
        &group_pubkey
    ));
}

#[test]
fn check_interoperability_in_sign_with_dkg() {
    let rng = thread_rng();

    // Test with multiple keys/signatures to better exercise the key generation
    // and the interoperability check. A smaller number of iterations is used
    // because DKG takes longer and otherwise the test would be too slow.
    for _ in 0..8 {
        let (msg, group_signature, group_pubkey) =
            frost_core::tests::ciphersuite_generic::check_sign_with_dkg::<Ed448Shake256, _>(
                rng.clone(),
            );

        check_interoperability(&msg, group_signature, group_pubkey);
    }
}

#[test]
fn check_interoperability_in_sign_with_dealer() {
    let rng = thread_rng();

    // Test with multiple keys/signatures to better exercise the key generation
    // and the interoperability check.
    for _ in 0..64 {
        let (msg, group_signature, group_pubkey) =
            frost_core::tests::ciphersuite_generic::check_sign_with_dealer::<Ed448Shake256, _>(
                rng.clone(),
            );

        check_interoperability(&msg, group_signature, group_pubkey);
    }
}
