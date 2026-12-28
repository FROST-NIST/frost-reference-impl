use frost_core::{self as frost, Ciphersuite};

use frost::{keys::PublicKeyPackage, round1::SigningCommitments, Identifier};

use std::{
    collections::BTreeMap,
    io::{BufRead, Write},
};

use crate::{args::ProcessedArgs, comms::Comms};

#[derive(PartialEq, Debug)]
pub struct ParticipantsConfig<C: Ciphersuite> {
    pub commitments: BTreeMap<Identifier<C>, SigningCommitments<C>>,
    pub pub_key_package: PublicKeyPackage<C>,
}

// TODO: needs to include the coordinator's keys!
pub async fn step_1<C: Ciphersuite>(
    args: &ProcessedArgs<C>,
    comms: &mut dyn Comms<C>,
    reader: &mut dyn BufRead,
    logger: &mut dyn Write,
) -> Result<ParticipantsConfig<C>, Box<dyn std::error::Error>> {
    let participants = read_commitments(args, comms, reader, logger).await?;
    print_participants(logger, &participants.commitments);
    Ok(participants)
}

// TODO: validate min num of participants

// Input required:
// 1. public key package
// 2. number of participants
// 3. identifiers for all participants
async fn read_commitments<C: Ciphersuite>(
    args: &ProcessedArgs<C>,
    comms: &mut dyn Comms<C>,
    input: &mut dyn BufRead,
    logger: &mut dyn Write,
) -> Result<ParticipantsConfig<C>, Box<dyn std::error::Error>> {
    let commitments_list = comms
        .get_signing_commitments(input, logger, &args.public_key_package, args.num_signers)
        .await?;

    Ok(ParticipantsConfig {
        commitments: commitments_list,
        pub_key_package: args.public_key_package.clone(),
    })
}

pub fn print_participants<C: Ciphersuite>(
    logger: &mut dyn Write,
    participants: &BTreeMap<Identifier<C>, SigningCommitments<C>>,
) {
    writeln!(logger, "Selected participants: ",).unwrap();

    for p in participants.keys() {
        writeln!(logger, "{}", serde_json::to_string(p).unwrap()).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use frost_ed448::{
        keys::{PublicKeyPackage, VerifyingShare},
        Error, Identifier, VerifyingKey,
    };

    use crate::comms::cli::validate;

    const PUBLIC_KEY_1: &str = "9964b100d5c11d88b600a16a450bf62fad8899e650163c736988d9b101506e142ef47b5b63c75ebaa5bc08a56db3619547d7badf80cdbdfe00";
    const PUBLIC_KEY_2: &str = "a0bbc7026001a2a0c203f4685bf1cf2999c268ac6da7685a31ebe677161e27d16eea90fe37eb282b1c4daba2932e640f6441ce43a5b66cea80";
    const GROUP_PUBLIC_KEY: &str =
        "56795022d5b51d375f2bb71d23ea9a900527e0ad9bc202d2debf48562ce35c1c80aef36fad9d1facd0c44c9b3e7b6e98e4e0fa4c710ba6a380";

    fn build_pub_key_package() -> PublicKeyPackage {
        let id_1 = Identifier::try_from(1).unwrap();
        let id_2 = Identifier::try_from(2).unwrap();

        let mut signer_pubkeys = BTreeMap::new();
        signer_pubkeys.insert(
            id_1,
            VerifyingShare::deserialize(&hex::decode(PUBLIC_KEY_1).unwrap()).unwrap(),
        );
        signer_pubkeys.insert(
            id_2,
            VerifyingShare::deserialize(&hex::decode(PUBLIC_KEY_2).unwrap()).unwrap(),
        );

        let group_public =
            VerifyingKey::deserialize(&hex::decode(GROUP_PUBLIC_KEY).unwrap()).unwrap();

        PublicKeyPackage::new(signer_pubkeys, group_public)
    }

    #[test]
    fn check_validate() {
        let id_1 = Identifier::try_from(1).unwrap();
        let id_2 = Identifier::try_from(2).unwrap();

        let id_list = [id_1];
        let key_package = build_pub_key_package();

        let validated = validate(id_2, &key_package, &id_list);

        assert!(validated.is_ok())
    }

    #[test]
    fn check_validation_errors_for_missing_identifiers() {
        let id_1 = Identifier::try_from(1).unwrap();
        let id_2 = Identifier::try_from(2).unwrap();
        let id_3 = Identifier::try_from(3).unwrap();

        let id_list = [id_1, id_2];
        let key_package = build_pub_key_package();

        let validated = validate(id_3, &key_package, &id_list);
        assert!(validated.is_err());
        assert!(validated == Err(Error::MalformedIdentifier))
    }

    #[test]
    fn check_validation_errors_for_duplicate_identifiers() {
        let id_1 = Identifier::try_from(1).unwrap();
        let id_2 = Identifier::try_from(2).unwrap();

        let id_list = [id_1, id_2];
        let key_package = build_pub_key_package();

        let validated = validate(id_1, &key_package, &id_list);
        assert!(validated.is_err());
        assert!(validated == Err(Error::DuplicatedIdentifier))
    }
}
