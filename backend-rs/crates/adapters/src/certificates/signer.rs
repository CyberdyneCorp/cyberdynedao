use std::sync::Arc;

use base64::Engine;
use base64::alphabet::URL_SAFE as ALPHABET;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use cyberdyne_domain::certificates::{CertificateSigner, SignerUnavailable, VerificationKey};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use uuid::Uuid;

use crate::settings::{CertSigner, Environment, Settings};

/// Keys pasted from other tools come with or without padding.
const LENIENT: GeneralPurpose = GeneralPurpose::new(
    &ALPHABET,
    GeneralPurposeConfig::new()
        .with_decode_padding_mode(DecodePaddingMode::Indifferent)
        .with_decode_allow_trailing_bits(true),
);

/// A misconfigured signer fails the requests that need it rather than the whole service.
pub fn select_signer(settings: &Settings) -> Arc<dyn CertificateSigner> {
    match configured(settings) {
        Ok(signer) => signer,
        Err(error) => {
            tracing::error!(%error, "certificates can be neither issued nor verified");
            Arc::new(UnavailableSigner(error))
        }
    }
}

fn configured(settings: &Settings) -> Result<Arc<dyn CertificateSigner>, SignerUnavailable> {
    let secret = settings.cert_signing_key.as_ref();
    match (settings.cert_signer, secret) {
        (CertSigner::Ed25519, _) => {
            let key = settings.cert_ed25519_private_key.as_ref();
            let key = key.ok_or_else(|| {
                unavailable("cert_signer=ed25519 requires CERT_ED25519_PRIVATE_KEY")
            })?;
            Ok(Arc::new(Ed25519Signer::new(key.expose())?))
        }
        (CertSigner::Hmac, Some(secret)) => Ok(Arc::new(HmacSigner::new(secret.expose())?)),
        (CertSigner::Hmac, None) => {
            if matches!(
                settings.environment,
                Environment::Staging | Environment::Production
            ) {
                tracing::warn!("CERT_SIGNING_KEY is not set: certificates verify until restart");
            }
            Ok(Arc::new(HmacSigner::ephemeral()?))
        }
    }
}

fn unavailable(reason: &str) -> SignerUnavailable {
    SignerUnavailable(reason.to_owned())
}

pub struct UnavailableSigner(pub SignerUnavailable);

impl CertificateSigner for UnavailableSigner {
    fn sign(&self, _: &str) -> Result<String, SignerUnavailable> {
        Err(self.0.clone())
    }

    fn verify(&self, _: &str, _: &str) -> Result<bool, SignerUnavailable> {
        Err(self.0.clone())
    }

    fn verification_key(&self) -> Result<VerificationKey, SignerUnavailable> {
        Err(self.0.clone())
    }
}

/// HMAC-SHA256: only this service can verify what it signed.
pub struct HmacSigner(Hmac<Sha256>);

impl HmacSigner {
    pub fn new(secret: &str) -> Result<Self, SignerUnavailable> {
        if secret.is_empty() {
            return Err(unavailable("certificate signer secret cannot be empty"));
        }
        let mac = Hmac::new_from_slice(secret.as_bytes());
        mac.map(Self)
            .map_err(|error| SignerUnavailable(error.to_string()))
    }

    /// Its signatures verify until the process ends.
    pub fn ephemeral() -> Result<Self, SignerUnavailable> {
        Self::new(&format!("{}{}", Uuid::new_v4(), Uuid::new_v4()))
    }

    fn mac(&self, message: &str) -> Hmac<Sha256> {
        self.0.clone().chain_update(message.as_bytes())
    }
}

impl CertificateSigner for HmacSigner {
    fn sign(&self, message: &str) -> Result<String, SignerUnavailable> {
        Ok(URL_SAFE_NO_PAD.encode(self.mac(message).finalize().into_bytes()))
    }

    fn verify(&self, message: &str, signature: &str) -> Result<bool, SignerUnavailable> {
        let signature = URL_SAFE_NO_PAD.decode(signature);
        Ok(signature.is_ok_and(|bytes| self.mac(message).verify_slice(&bytes).is_ok()))
    }

    fn verification_key(&self) -> Result<VerificationKey, SignerUnavailable> {
        Ok(VerificationKey {
            algorithm: "hmac-sha256",
            public_key: None,
        })
    }
}

/// Ed25519: anyone can verify with the public key, which the service publishes.
pub struct Ed25519Signer(SigningKey);

impl Ed25519Signer {
    /// The key is a 32-byte seed in URL-safe base64.
    pub fn new(private_key: &str) -> Result<Self, SignerUnavailable> {
        let seed = LENIENT
            .decode(private_key)
            .map_err(|_| unavailable("CERT_ED25519_PRIVATE_KEY is not valid base64"))?;
        let seed: [u8; 32] = seed.try_into().map_err(|_| {
            unavailable("CERT_ED25519_PRIVATE_KEY must be a 32-byte seed (base64url-encoded)")
        })?;
        Ok(Self(SigningKey::from_bytes(&seed)))
    }

    /// What someone holding only the public key can check.
    pub fn verify_with(public_key: &str, message: &str, signature: &str) -> bool {
        let checked = || {
            let key: [u8; 32] = LENIENT.decode(public_key).ok()?.try_into().ok()?;
            let signature = Signature::from_slice(&LENIENT.decode(signature).ok()?).ok()?;
            let key = VerifyingKey::from_bytes(&key).ok()?;
            key.verify_strict(message.as_bytes(), &signature).ok()
        };
        checked().is_some()
    }

    fn public_key(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0.verifying_key().as_bytes())
    }
}

impl CertificateSigner for Ed25519Signer {
    fn sign(&self, message: &str) -> Result<String, SignerUnavailable> {
        Ok(URL_SAFE_NO_PAD.encode(self.0.sign(message.as_bytes()).to_bytes()))
    }

    fn verify(&self, message: &str, signature: &str) -> Result<bool, SignerUnavailable> {
        Ok(Self::verify_with(&self.public_key(), message, signature))
    }

    fn verification_key(&self) -> Result<VerificationKey, SignerUnavailable> {
        Ok(VerificationKey {
            algorithm: "ed25519",
            public_key: Some(self.public_key()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

    fn select(vars: &[(&str, &str)]) -> Arc<dyn CertificateSigner> {
        let vars = vars
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
        select_signer(&Settings::from_vars(vars).unwrap())
    }

    #[test]
    fn signatures_match_the_python_service() {
        let signed = HmacSigner::new("parity").unwrap().sign("abc123").unwrap();
        assert_eq!(signed, HMAC_FROM_PYTHON);
        let ed25519 = Ed25519Signer::new(SEED).unwrap();
        assert_eq!(ed25519.sign("abc123").unwrap(), ED25519_FROM_PYTHON);
        assert_eq!(ed25519.public_key(), PUBLIC_KEY_FROM_PYTHON);
    }

    const HMAC_FROM_PYTHON: &str = "H8RrBplaeJbXwV9liT5cHeNLCj3TmmaAzvlfilz4wXQ";
    const ED25519_FROM_PYTHON: &str =
        "fZPLqz61X42613nEPI1cEmuHS5WdEi_2TvToY2CMqKtG0Bwl4eiV-a9s4JYBQyJ23gSw3Nvun-2cEBJ3tkrmDg";
    const PUBLIC_KEY_FROM_PYTHON: &str = "A6EHv_POEL4dcN0Y50vAmWfk1jCbpQ1fHdyGZBJVMbg";

    #[test]
    fn signers_accept_only_their_own_signatures() {
        let ed25519 = |byte: u8| Ed25519Signer(SigningKey::from_bytes(&[byte; 32]));
        let pairs: [(Box<dyn CertificateSigner>, Box<dyn CertificateSigner>); 2] = [
            (
                Box::new(HmacSigner::new("one").unwrap()),
                Box::new(HmacSigner::new("two").unwrap()),
            ),
            (Box::new(ed25519(1)), Box::new(ed25519(2))),
        ];
        for (signer, other) in pairs {
            let signature = signer.sign("message").unwrap();
            assert!(signer.verify("message", &signature).unwrap());
            assert!(!signer.verify("tampered", &signature).unwrap());
            assert!(!other.verify("message", &signature).unwrap());
            for malformed in ["", "not base64!", "AAAA"] {
                assert!(!signer.verify("message", malformed).unwrap());
            }
        }
    }

    #[test]
    fn the_public_key_is_enough_to_verify() {
        let signer = select(&[
            ("CERT_SIGNER", "ed25519"),
            ("CERT_ED25519_PRIVATE_KEY", SEED),
        ]);
        let key = signer.verification_key().unwrap();
        let public = key.public_key.unwrap();
        let signature = signer.sign("message").unwrap();
        assert_eq!(key.algorithm, "ed25519");
        assert!(Ed25519Signer::verify_with(&public, "message", &signature));
        assert!(!Ed25519Signer::verify_with(&public, "tampered", &signature));
        assert!(!Ed25519Signer::verify_with("%%%", "message", &signature));
    }

    #[test]
    fn hmac_is_the_default_and_uses_the_configured_secret() {
        let signer = select(&[("CERT_SIGNING_KEY", "parity")]);
        assert_eq!(signer.sign("abc123").unwrap(), HMAC_FROM_PYTHON);
        assert_eq!(signer.verification_key().unwrap().algorithm, "hmac-sha256");
        assert_eq!(signer.verification_key().unwrap().public_key, None);
    }

    #[test]
    fn without_a_secret_each_process_has_its_own() {
        let (one, other) = (select(&[]), select(&[]));
        let signature = one.sign("message").unwrap();
        assert!(one.verify("message", &signature).unwrap());
        assert!(!other.verify("message", &signature).unwrap());
    }

    #[test]
    fn misconfigured_signers_fail_when_used() {
        for (key, problem) in [
            (
                None,
                "cert_signer=ed25519 requires CERT_ED25519_PRIVATE_KEY",
            ),
            (Some("%%%"), "CERT_ED25519_PRIVATE_KEY is not valid base64"),
            (
                Some("c2hvcnQ"),
                "CERT_ED25519_PRIVATE_KEY must be a 32-byte seed (base64url-encoded)",
            ),
        ] {
            let mut vars = vec![("CERT_SIGNER", "ed25519")];
            vars.extend(key.map(|key| ("CERT_ED25519_PRIVATE_KEY", key)));
            let error = select(&vars).sign("message").unwrap_err();
            assert_eq!(
                error.to_string(),
                format!("certificate signer unavailable: {problem}")
            );
        }
        assert!(HmacSigner::new("").is_err());
    }
}
