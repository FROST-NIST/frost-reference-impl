#![cfg(test)]

use std::{collections::BTreeMap, io::BufWriter};

use frost_ed448 as frost;

use frost::Identifier;
use frost::{
    keys::{KeyPackage, SigningShare, VerifyingShare},
    round1::{self, NonceCommitment, SigningCommitments},
    round2::SignatureShare,
    SigningPackage, VerifyingKey,
};
use hex::FromHex;
use participant::comms::cli::CLIComms;
use participant::round2::print_values_round_2;
use participant::round2::{generate_signature, round_2_request_inputs, Round2Config};
use rand::thread_rng;

const PUBLIC_KEY: &str = "067ad5c44f181565a4d7afa6cc9c0c3c9c672e6503de89b5b9ba756b8048a9148edd64c35540e54a721bc7a355b8c3b8c0198366040eea3e80";
const GROUP_PUBLIC_KEY: &str = "dc4c40d7d6957b571d5529a2ee4fb9911962c252f8df19059bf4ad391dcc6f7dc50280f206ddd985472d91d81ed5336264b4ee92982b148880";
const SIGNING_SHARE: &str = "82bab7ef88f3c59d0abaec8ec8f99226da7130952fed65f5fda4e9b9264039d12e7b1c0a0ce9dc4ce0bcff49128bf84e94dc0ca2f640dc2d00";
const MESSAGE: &str = "15d21ccd7ee42959562fc8aa63224c8851fb3ec85a3faf66040d380fb9738673";
const MY_HIDING_COMMITMENT: &str =
    "9a087df38256901e865484de9550375a9f9c586ac7ce292ecd7ae54eb7556c7aa6747675570dc866587e8286a1f111aec29c55d3ae8b975f80";
const MY_BINDING_COMMITMENT: &str =
    "30606d31d4a634626e5d32470dfb810a2ee5f7582d0e8005626b337597c0bf35f69a96a20ddf410a95935955cf139938bde6c24b15b4ea5000";
const HIDING_COMMITMENT_2: &str =
    "a6fcf4451834fe3316d66ab56553bb8da3373bcb0d0424115e7a60391643a05ace6054f9b6b3e9c9ad6270819749e3480345cb2a16ca85e300";
const BINDING_COMMITMENT_2: &str =
    "d0eb513a2eea42a8cf7b8102159404fa9cf9bb0774be37aad55d8d7a1b1ccc1d393b0e32778552ce3fafa3b1fda312318f2ef97f872c4be080";

pub fn nonce_commitment(input: &str) -> NonceCommitment {
    NonceCommitment::deserialize(&hex::decode(input).unwrap()).unwrap()
}

#[tokio::test]
async fn check_valid_round_2_inputs() {
    // TODO: refactor

    // Generate commitments

    let mut comms = CLIComms::new();
    let my_signer_commitments = SigningCommitments::new(
        nonce_commitment(MY_HIDING_COMMITMENT),
        nonce_commitment(MY_BINDING_COMMITMENT),
    );

    let signer_commitments_2 = SigningCommitments::new(
        nonce_commitment(HIDING_COMMITMENT_2),
        nonce_commitment(BINDING_COMMITMENT_2),
    );

    let mut signer_commitments = BTreeMap::new();
    signer_commitments.insert(Identifier::try_from(1).unwrap(), my_signer_commitments);
    signer_commitments.insert(Identifier::try_from(2).unwrap(), signer_commitments_2);

    let message = <[u8; 32]>::from_hex(MESSAGE).unwrap();

    let signing_package = r#"{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"signing_commitments":{"010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000":{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"hiding":"9a087df38256901e865484de9550375a9f9c586ac7ce292ecd7ae54eb7556c7aa6747675570dc866587e8286a1f111aec29c55d3ae8b975f80","binding":"30606d31d4a634626e5d32470dfb810a2ee5f7582d0e8005626b337597c0bf35f69a96a20ddf410a95935955cf139938bde6c24b15b4ea5000"},"020000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000":{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"hiding":"a6fcf4451834fe3316d66ab56553bb8da3373bcb0d0424115e7a60391643a05ace6054f9b6b3e9c9ad6270819749e3480345cb2a16ca85e300","binding":"d0eb513a2eea42a8cf7b8102159404fa9cf9bb0774be37aad55d8d7a1b1ccc1d393b0e32778552ce3fafa3b1fda312318f2ef97f872c4be080"}},"message":"15d21ccd7ee42959562fc8aa63224c8851fb3ec85a3faf66040d380fb9738673"}"#;

    let expected = Round2Config {
        signing_package: SigningPackage::new(signer_commitments, &message),
    };

    let mut buf = BufWriter::new(Vec::new());

    let input = format!("{}\n", signing_package);
    let mut valid_input = input.as_bytes();

    let round_2_config = round_2_request_inputs(
        &mut comms,
        &mut valid_input,
        &mut buf,
        my_signer_commitments,
        Identifier::try_from(1).unwrap(),
    )
    .await;

    assert!(round_2_config.is_ok());
    assert_eq!(
        expected.signing_package,
        round_2_config.unwrap().signing_package
    )
}

// TODO: test for invalid inputs

#[tokio::test]
async fn check_sign() {
    let key_package = KeyPackage::new(
        Identifier::try_from(1).unwrap(),
        SigningShare::deserialize(&hex::decode(SIGNING_SHARE).unwrap()).unwrap(),
        VerifyingShare::deserialize(&hex::decode(PUBLIC_KEY).unwrap()).unwrap(),
        VerifyingKey::deserialize(&hex::decode(GROUP_PUBLIC_KEY).unwrap()).unwrap(),
        2,
    );

    let mut rng = thread_rng();

    // TODO: Nonce doesn't seem to be exported. Look into this to improve these tests
    let (nonces, my_commitments) = round1::commit(
        &SigningShare::deserialize(&hex::decode(SIGNING_SHARE).unwrap()).unwrap(),
        &mut rng,
    );

    let signer_commitments_2 = SigningCommitments::new(
        NonceCommitment::deserialize(&hex::decode(HIDING_COMMITMENT_2).unwrap()).unwrap(),
        NonceCommitment::deserialize(&hex::decode(BINDING_COMMITMENT_2).unwrap()).unwrap(),
    );

    let mut signer_commitments = BTreeMap::new();
    signer_commitments.insert(Identifier::try_from(1).unwrap(), my_commitments);
    signer_commitments.insert(Identifier::try_from(2).unwrap(), signer_commitments_2);

    let message =
        &hex::decode("15d21ccd7ee42959562fc8aa63224c8851fb3ec85a3faf66040d380fb9738673").unwrap();

    let signing_package = SigningPackage::new(signer_commitments, message);

    let config = Round2Config { signing_package };

    let signature = generate_signature(config, &key_package, &nonces);

    assert!(signature.is_ok()) // TODO: Should be able to test this more specifically when I remove randomness from the test
}

#[tokio::test]
async fn check_print_values_round_2() {
    let mut buf = BufWriter::new(Vec::new());

    const SIGNATURE_SHARE: &str =
        "44ce6ce57ddc33415daae9502f3dcb9585eea02bae7bf7900a4717951a0232e4daa83c6a62ebf7f6d59c61bc38bec0a74fba0a063a829c2b00";
    let signature_response =
        SignatureShare::deserialize(&hex::decode(SIGNATURE_SHARE).unwrap()).unwrap();

    print_values_round_2(signature_response, &mut buf).unwrap();

    let log = "Please send the following to the Coordinator\nSignatureShare:\n{\"header\":{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"},\"share\":\"44ce6ce57ddc33415daae9502f3dcb9585eea02bae7bf7900a4717951a0232e4daa83c6a62ebf7f6d59c61bc38bec0a74fba0a063a829c2b00\"}\n=== End of Round 2 ===\n";

    let out = String::from_utf8(buf.into_inner().unwrap()).unwrap();

    assert_eq!(out, log);
}
