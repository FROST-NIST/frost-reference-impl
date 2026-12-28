use frost_core::{self as frost, Ciphersuite};

use frost::keys::{IdentifierList, PublicKeyPackage, SecretShare};
use frost::{Error, Identifier, SigningKey};
use rand::{CryptoRng, RngCore};
use std::collections::BTreeMap;

use crate::inputs::Config;

#[allow(clippy::type_complexity)]
pub fn trusted_dealer_keygen<C: Ciphersuite, R: RngCore + CryptoRng>(
    config: &Config,
    identifiers: IdentifierList<C>,
    rng: &mut R,
) -> Result<(BTreeMap<Identifier<C>, SecretShare<C>>, PublicKeyPackage<C>), Error<C>> {
    let (shares, pubkeys) = frost::keys::generate_with_dealer(
        config.max_signers,
        config.min_signers,
        identifiers,
        rng,
    )?;

    for (_k, v) in shares.clone() {
        frost::keys::KeyPackage::try_from(v)?;
    }

    Ok((shares, pubkeys))
}

#[allow(clippy::type_complexity)]
pub fn split_secret<C: Ciphersuite, R: RngCore + CryptoRng>(
    config: &Config,
    identifiers: IdentifierList<C>,
    rng: &mut R,
) -> Result<(BTreeMap<Identifier<C>, SecretShare<C>>, PublicKeyPackage<C>), Error<C>> {
    let secret_key = SigningKey::deserialize(&config.secret)?;
    let (shares, pubkeys) = frost::keys::split(
        &secret_key,
        config.max_signers,
        config.min_signers,
        identifiers,
        rng,
    )?;

    for (_k, v) in shares.clone() {
        frost::keys::KeyPackage::try_from(v)?;
    }

    Ok((shares, pubkeys))
}

#[cfg(test)]
mod tests {

    use frost_ed448::keys::IdentifierList;
    use rand::thread_rng;

    use crate::{inputs::Config, trusted_dealer_keygen::split_secret};

    #[test]
    fn return_malformed_signing_key_error_if_secret_is_invalid() {
        let mut rng = thread_rng();
        let secret_config = Config {
            min_signers: 2,
            max_signers: 3,
            secret: b"helloIamaninvalidsecret1111111111111111111111111111111111".to_vec(),
        };

        let out = split_secret(&secret_config, IdentifierList::Default, &mut rng);

        assert!(out.is_err());
    }

    #[test]
    fn return_malformed_signing_key_error_if_secret_is_invalid_type() {
        let mut rng = thread_rng();
        let secret: Vec<u8> = vec![
            87, 215, 184, 0, 196, 66, 228, 53, 179, 120, 9, 129, 203, 108, 234, 31, 65, 146, 181,
            134, 52, 140, 72, 56, 29, 51, 221, 174, 217, 32, 236, 2, 153, 210, 18, 121, 188, 244,
            106, 219, 99, 37, 185, 12, 127, 232, 138, 40, 1, 96, 155, 155, 145, 107, 71, 1,
        ];
        let secret_config = Config {
            min_signers: 2,
            max_signers: 3,
            secret,
        };

        let out = split_secret(&secret_config, IdentifierList::Default, &mut rng);

        assert!(out.is_err());
    }
}
