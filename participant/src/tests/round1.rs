#![cfg(test)]

use std::io::BufWriter;

use frost_ed448 as frost;

use frost::Identifier;
use frost::{
    keys::{KeyPackage, SigningShare, VerifyingShare},
    round1, Error, VerifyingKey,
};
use participant::{
    args::Args,
    round1::{print_values, request_inputs, Round1Config},
};

use rand::thread_rng;

const PUBLIC_KEY: &str = "067ad5c44f181565a4d7afa6cc9c0c3c9c672e6503de89b5b9ba756b8048a9148edd64c35540e54a721bc7a355b8c3b8c0198366040eea3e80";
const GROUP_PUBLIC_KEY: &str = "dc4c40d7d6957b571d5529a2ee4fb9911962c252f8df19059bf4ad391dcc6f7dc50280f206ddd985472d91d81ed5336264b4ee92982b148880";
const SIGNING_SHARE: &str = "82bab7ef88f3c59d0abaec8ec8f99226da7130952fed65f5fda4e9b9264039d12e7b1c0a0ce9dc4ce0bcff49128bf84e94dc0ca2f640dc2d00";
const SECRET_SHARE_JSON: &str = r#"{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"identifier":"010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000","signing_share":"82bab7ef88f3c59d0abaec8ec8f99226da7130952fed65f5fda4e9b9264039d12e7b1c0a0ce9dc4ce0bcff49128bf84e94dc0ca2f640dc2d00","commitment":["dc4c40d7d6957b571d5529a2ee4fb9911962c252f8df19059bf4ad391dcc6f7dc50280f206ddd985472d91d81ed5336264b4ee92982b148880","e590f60bca1a41b2c53fbf8a59db3dbeebb87d15b587e7d0de65f9459c6c5df7abd8731ed5b2920279e76dba568967807509fea971712e6180", "d7651b8a3eb3d8e26d891519a868fdfebfc792619472fdd32afd7573acfb85dc2300d1a9bc9b011b8a55787ee1eabccbef4ae769de2cf00700"]}"#;

async fn build_key_package() -> KeyPackage {
    KeyPackage::new(
        Identifier::try_from(1).unwrap(),
        SigningShare::deserialize(&hex::decode(SIGNING_SHARE).unwrap()).unwrap(),
        VerifyingShare::deserialize(&hex::decode(PUBLIC_KEY).unwrap()).unwrap(),
        VerifyingKey::deserialize(&hex::decode(GROUP_PUBLIC_KEY).unwrap()).unwrap(),
        3,
    )
}

#[tokio::test]
async fn check_valid_round_1_inputs() {
    let config = Round1Config {
        key_package: build_key_package().await,
    };

    let mut buf = BufWriter::new(Vec::new());
    let args = Args {
        ciphersuite: "ed448".to_string(),
        cli: true,
        key_package: "-".to_string(),
        ip: "0.0.0.0".to_string(),
        port: 80,
    };
    let input = SECRET_SHARE_JSON;
    let mut valid_input = input.as_bytes();

    let expected = request_inputs(&args, &mut valid_input, &mut buf)
        .await
        .unwrap();

    assert_eq!(expected, config);
}

#[tokio::test]
async fn check_0_input_for_identifier() {
    let mut buf = BufWriter::new(Vec::new());
    let args = Args::default();

    let input = r#"{"identifier":"000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000","value":"82bab7ef88f3c59d0abaec8ec8f99226da7130952fed65f5fda4e9b9264039d12e7b1c0a0ce9dc4ce0bcff49128bf84e94dc0ca2f640dc2d00","commitment":["dc4c40d7d6957b571d5529a2ee4fb9911962c252f8df19059bf4ad391dcc6f7dc50280f206ddd985472d91d81ed5336264b4ee92982b148880","d7651b8a3eb3d8e26d891519a868fdfebfc792619472fdd32afd7573acfb85dc2300d1a9bc9b011b8a55787ee1eabccbef4ae769de2cf00700"],"ciphersuite":"FROST-ED448-SHAKE256-v1"}"#;
    let mut invalid_input = input.as_bytes();

    let expected =
        request_inputs::<frost_ed448::Ed448Shake256>(&args, &mut invalid_input, &mut buf)
            .await
            .unwrap_err();

    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::InvalidSecretShare
    );
}

#[tokio::test]
async fn check_invalid_length_signing_share() {
    let mut buf = BufWriter::new(Vec::new());
    let args = Args::default();

    let input = r#"{"identifier":"010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000","value":"bab7ef88f3c59d0abaec8ec8f99226da7130952fed65f5fda4e9b9264039d12e7b1c0a0ce9dc4ce0bcff49128bf84e94dc0ca2f640dc2d00","commitment":["dc4c40d7d6957b571d5529a2ee4fb9911962c252f8df19059bf4ad391dcc6f7dc50280f206ddd985472d91d81ed5336264b4ee92982b148880","d7651b8a3eb3d8e26d891519a868fdfebfc792619472fdd32afd7573acfb85dc2300d1a9bc9b011b8a55787ee1eabccbef4ae769de2cf00700"],"ciphersuite":"FROST-ED448-SHAKE256-v1"}"#;

    let mut invalid_input = input.as_bytes();

    let expected =
        request_inputs::<frost_ed448::Ed448Shake256>(&args, &mut invalid_input, &mut buf)
            .await
            .unwrap_err();

    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::InvalidSecretShare
    );
}

#[tokio::test]
async fn check_invalid_round_1_inputs() {
    let input = r#"{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"signing_share":"82bab7ef88f3c59d0abaec8ec8f99226da7130952fed65f5fda4e9b9264039d12e7b1c0a0ce9dc4ce0bcff49128bf84e94dc0ca2f640dc2d00","commitment":["dc4c40d7d6957b571d5529a2ee4fb9911962c252f8df19059bf4ad391dcc6f7dc50280f206ddd985472d91d81ed5336264b4ee92982b148880","e590f60bca1a41b2c53fbf8a59db3dbeebb87d15b587e7d0de65f9459c6c5df7abd8731ed5b2920279e76dba568967807509fea971712e6180", "d7651b8a3eb3d8e26d891519a868fdfebfc792619472fdd32afd7573acfb85dc2300d1a9bc9b011b8a55787ee1eabccbef4ae769de2cf00700"]}"#;

    let mut buf = BufWriter::new(Vec::new());
    let args = Args::default();

    let mut valid_input = input.as_bytes();

    let expected = request_inputs::<frost_ed448::Ed448Shake256>(&args, &mut valid_input, &mut buf)
        .await
        .unwrap_err();
    assert_eq!(
        *expected.downcast::<Error>().unwrap(),
        Error::InvalidSecretShare
    );
}

// TODO: Handle this error differently
#[tokio::test]
async fn check_invalid_length_vss_commitment() {
    let mut buf = BufWriter::new(Vec::new());
    let args = Args::default();

    let input = r#"{"identifier":"010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000","value":"82bab7ef88f3c59d0abaec8ec8f99226da7130952fed65f5fda4e9b9264039d12e7b1c0a0ce9dc4ce0bcff49128bf84e94dc0ca2f640dc2d00","commitment":["4c40d7d6957b571d5529a2ee4fb9911962c252f8df19059bf4ad391dcc6f7dc50280f206ddd985472d91d81ed5336264b4ee92982b148880","d7651b8a3eb3d8e26d891519a868fdfebfc792619472fdd32afd7573acfb85dc2300d1a9bc9b011b8a55787ee1eabccbef4ae769de2cf00700"],"ciphersuite":"FROST-ED448-SHAKE256-v1"}"#;

    let mut invalid_input = input.as_bytes();

    let expected =
        request_inputs::<frost_ed448::Ed448Shake256>(&args, &mut invalid_input, &mut buf);
    assert!(expected.await.is_err())
}

#[tokio::test]
async fn check_print_values() {
    let mut buf = BufWriter::new(Vec::new());

    let signing_share = SigningShare::deserialize(&hex::decode(SIGNING_SHARE).unwrap()).unwrap();
    let mut rng = thread_rng();
    let (_nonces, commitments) = round1::commit(&signing_share, &mut rng);

    print_values(commitments, &mut buf).unwrap(); // TODO: Run test without random

    let out = String::from_utf8(buf.into_inner().unwrap()).unwrap();

    let log = format!("=== Round 1 ===\nSigningNonces were generated and stored in memory\nSigningCommitments:\n{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"hiding\":\"{}\",\"binding\":\"{}\"}}\n=== Round 1 Completed ===\nPlease send your SigningCommitments to the coordinator\n", hex::encode(commitments.hiding().serialize().unwrap()), hex::encode(commitments.binding().serialize().unwrap()));

    assert_eq!(out, log)
}
