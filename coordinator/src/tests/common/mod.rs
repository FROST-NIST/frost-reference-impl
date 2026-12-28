#![cfg(test)]

pub struct Helpers {
    pub participant_id_1: String,
    pub participant_id_3: String,
    pub public_key_1: String,
    pub public_key_2: String,
    pub public_key_3: String,
    pub verifying_key: String,
    pub pub_key_package: String,
    pub commitments_input_1: String,
    pub commitments_input_3: String,
    pub commitments_from_part_1: String,
    pub commitments_from_part_3: String,
    pub signing_package_helper: String,
    pub message: String,
    pub signature_1: String,
    pub signature_3: String,
    pub group_signature: String,
    pub hiding_commitment_1: String,
    pub binding_commitment_1: String,
    pub hiding_commitment_3: String,
    pub binding_commitment_3: String,
}

pub fn get_helpers() -> Helpers {
    // values

    let participant_id_1 =
        "010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000".to_string();
    let participant_id_2 =
        "020000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000".to_string();
    let participant_id_3 =
        "030000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000".to_string();
    let public_key_1 =
        "9964b100d5c11d88b600a16a450bf62fad8899e650163c736988d9b101506e142ef47b5b63c75ebaa5bc08a56db3619547d7badf80cdbdfe00".to_string();
    let public_key_2 =
        "a0bbc7026001a2a0c203f4685bf1cf2999c268ac6da7685a31ebe677161e27d16eea90fe37eb282b1c4daba2932e640f6441ce43a5b66cea80".to_string();
    let public_key_3 =
        "a79f88ae804f391cde3fd8199ca90ed57b93a096c1b410e6db6ec1d2c7530faa7e9934d6a0cd741cb6cf4474bf783caaefaf2ba6aeec0a8b80".to_string();
    let verifying_key =
        "56795022d5b51d375f2bb71d23ea9a900527e0ad9bc202d2debf48562ce35c1c80aef36fad9d1facd0c44c9b3e7b6e98e4e0fa4c710ba6a380".to_string();

    let hiding_commitment_1 =
        "27c3f60b3185eef3ce7fea10a7579dbd01977dcf3c66b6a8c65cdae4ff6ee61700e4191ec129be99e1e9ffe3c45d3b2143bb25a384b3334580".to_string();
    let hiding_commitment_3 =
        "a30252c14c546c959cfba6c0242998ed86ea22f28a0846087636cf736a681e2cdb0e03247a43ac34af74ba9ab85b6eef5992325afa38bbb500".to_string();
    let binding_commitment_1 =
        "8f20592fe2954f67a1379c65c99ea71fbdfea57226cd49c349a20f71f0c1d35598fc8732512d0196588b6399163af4ed5443230a25ea446e00".to_string();
    let binding_commitment_3 =
        "5450ef3a51548903767f638ca861d66318064c82958ded3f394293c76de2d196eb44048abc1be25d2a65bbdc086449bd511adfd4223f3b8500".to_string();

    let signature_share_1 =
        "9439c32fe97bcdb4c8a33f45a5c6d03b931b7f50dc6bc8122f5872c0e0488e453de2419e7074c54b013560c747e421a6f018ce64f68ba20c00".to_string();
    let signature_share_3 =
        "71c5281cc0bb1ce1e0803209728cf0ec2669655579a9bf21cb50fa98bf3caf167eea83fc080858ddf67085b8a597871c2c21eb101793973100".to_string();

    let message = "74657374".to_string();

    let group_signature = "8ae5af1cbd9c52e15a566bbb76c9b3ec2727fb907b9737433c40858ec958029ebbfda9b2cfc2b204aa49d209e81f67bb6ac61fb70ef529fe8005ffeb4ba937ea95a924724e1753c128ba84e4a555158834faa86c59a0853d5cbbccc59a797c1d29f8a5e57fed7ba9c21c3ab9750d1f3a3e00".to_string();

    // messages

    let signing_share = "c3895acfab2b5833bb3eec609796c76ed0a6675d1e7464cfa3eb9fbf344a9750db5926700086daa70f634b07bd2d22d7313e7025d0d0481400";
    let commitments = [
        "56795022d5b51d375f2bb71d23ea9a900527e0ad9bc202d2debf48562ce35c1c80aef36fad9d1facd0c44c9b3e7b6e98e4e0fa4c710ba6a380",
        "2442249dd72ba1d8075d21cd22b3ef5bde0101c60b0c39279938323c72ef7bad0ca9e134436d8ffb4a8432dcf84e14b0864eeae07d141cdd80",
    ];

    // JSON

    let commitments_from_part_1 = format!("{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"identifier\":\"{}\",\"signing_share\":\"{}\",\"commitment\":[\"{}\",\"{}\"]}}", participant_id_1, signing_share, commitments[0], commitments[1]);

    let commitments_from_part_3 = format!("{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"identifier\":\"{}\",\"signing_share\":\"{}\",\"commitment\":[\"{}\",\"{}\"]}}", participant_id_3, signing_share, commitments[0], commitments[1]);

    let signing_package_helper = format!("{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"signing_commitments\":{{\"{}\":{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"hiding\":\"{}\",\"binding\":\"{}\"}},\"{}\":{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"hiding\":\"{}\",\"binding\":\"{}\"}}}},\"message\":\"{}\"}}", participant_id_1, hiding_commitment_1, binding_commitment_1, participant_id_3, hiding_commitment_3, binding_commitment_3, message);

    let signature_1 = format!("{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"share\":\"{}\"}}", signature_share_1);
    let signature_3 = format!("{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"share\":\"{}\"}}", signature_share_3);

    let pub_key_package = format!("{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"verifying_shares\":{{\"{}\":\"{}\",\"{}\":\"{}\",\"{}\":\"{}\"}},\"verifying_key\":\"{}\"}}", participant_id_1, public_key_1, participant_id_2, public_key_2, participant_id_3, public_key_3, verifying_key).to_string();

    let commitments_input_1 = format!("{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"hiding\":\"{}\", \"binding\":\"{}\"}}", hiding_commitment_1, binding_commitment_1);

    let commitments_input_3 = format!("{{\"header\":{{\"version\":0,\"ciphersuite\":\"FROST-ED448-SHAKE256-v1\"}},\"hiding\":\"{}\", \"binding\":\"{}\"}}", hiding_commitment_3, binding_commitment_3);

    Helpers {
        participant_id_1,
        participant_id_3,
        public_key_1,
        public_key_2,
        public_key_3,
        verifying_key,
        pub_key_package,
        commitments_input_1,
        commitments_input_3,
        commitments_from_part_1,
        commitments_from_part_3,
        signing_package_helper,
        message,
        signature_1,
        signature_3,
        group_signature,
        hiding_commitment_1,
        binding_commitment_1,
        hiding_commitment_3,
        binding_commitment_3,
    }
}
