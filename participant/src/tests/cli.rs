use std::io::BufWriter;

use participant::args::Args;
use participant::cli::cli;

// TODO: to restore this test, we need to intercept that generated commitments
// to put them inside the SigningPackage
// #[test]
#[allow(unused)]
async fn check_cli() {
    let args = Args::default();
    let key_package = r#"{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"identifier":"010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000","signing_share":"68bd9294d7b2b0dd57496adf601d830657217bee9f5ab499267fdd577539c7eceb70dd9ee13b71ed741f66123919810ebe94cd1e029ca73600","commitment":["805a9cbcff5638e03ed8f59ea4ef1321c2ecfdb64976c9c07904f6ef0425b3e4194c553763e8fa27087fee2353285a71ddd7187a1ab1108580","73b6fccae7cd61a6ed77a775e42f649dc9db000686d2b6324c459a746865c80be0b9bcddac833982254e32f0f0cc79f713f2dbdf340b0ea480","e02f19f5a0a943d59568add7d271f1106162329b2a3f2dc36e75ea8ad59b927dfdc6d83406047af083b293b424c4908ea30be9fabb97c0a780"]}"#;

    let signing_package = r#"{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"signing_commitments":{"010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000":{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"hiding":"3ed387deb9fd08d2eff1ace2e9f9018643af312dff0c5a819e6c512e6e34503ec33fc839c77bd6759665118dedaa419b503e9db2c0b13d5d80","binding":"acce9cefc297902dee7e88dcbdd17d1fd82258fd922fe104035a70de16b48177990357f7b712196ff51fc7bc526002483d142b32c340909a00"},"020000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000":{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"hiding":"688c00ab4458fe6f54d23ce452efa85fca70143d4a3d7b0f53e8a3fd6846306889597742bd2d7a552b4322b6b46c264833e7fa786190965900","binding":"b5d3880d65bf98fed61a4dd59553ccb8876688c81a3ea920baf127547e12276cb4e60b09084b3bb0bfe2b4a5278bb6fdf913e3006cfb54f380"},"030000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000":{"header":{"version":0,"ciphersuite":"FROST-ED448-SHAKE256-v1"},"hiding":"a403d69b93013cf7c5e84975405fe939786722513813045dd89a8c2fa80d9b46f7b59f2eaaf0556abb1e679020f69a6293495c0982c8386980","binding":"26f57c58942badc14adaef9194880560664c7e5258d59a13d4433cbc6bccfef1766474f4e7503276b0f72acfedb1c255fb33cd59eefdd4d700"}},"message":"74657374"}"#;
    let group_signature = "\"28126c58e1ef7522f3847f4143cca92526096878859174f469f27c94a61932bbcb8cacf7f404371a0a4cdd56d8261f0d3d2a8cba0990505d00940dfda21ea63db7ff03f7dac61ae3d343ced9fcab768592840df99580f5356bb629de4a536db9e1f8e044ce0b54fce5c85eee55e8ac882c00\"";

    let mut buf = BufWriter::new(Vec::new());

    let input = format!(
        "{}\n{}\n{}\n",
        key_package, signing_package, group_signature
    );

    let signature = cli::<frost_ed448::Ed448Shake256>(&args, &mut input.as_bytes(), &mut buf).await;
    assert!(
        signature.is_ok(),
        "invalid signature: {}",
        signature.unwrap_err()
    );
}
