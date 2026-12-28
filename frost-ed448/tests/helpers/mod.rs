// Required since each integration test is compiled as a separated crate,
// and each one uses only part of the module.
#![allow(dead_code)]

pub mod samples;

use frost_ed448::*;
use openssl::pkey::{Id, PKey};
use openssl::sign::Verifier;

/// Checks a FROST signature with the Ed448 verification of OpenSSL, which is
/// an implementation independent of this crate.
pub fn openssl_verifies(
    msg: &[u8],
    group_signature: &frost_core::Signature<Ed448Shake256>,
    group_pubkey: &frost_core::VerifyingKey<Ed448Shake256>,
) -> bool {
    let sig = group_signature.serialize().unwrap();
    let pub_key =
        PKey::public_key_from_raw_bytes(&group_pubkey.serialize().unwrap(), Id::ED448).unwrap();
    let mut verifier = Verifier::new_without_digest(&pub_key).unwrap();
    verifier.verify_oneshot(&sig, msg).unwrap_or(false)
}
