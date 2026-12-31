//! Tests for version eight universally unique identifiers (UUIDs), hashers, and signing traits.

use foundation_compact::crypto::{
    ActorPublicKey, ActorSigner, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_compact::uuid::UuidV8;

#[test]
fn uuid_v8_from_seed_bytes_sets_version_variant_and_round_trips() {
    let seed = [0xff; 16];
    let first = UuidV8::from_seed_bytes(seed);
    let second = UuidV8::from_seed_bytes(seed);

    assert_eq!(first, second);
    assert_eq!(first.as_uuid().get_version_num(), 8);
    assert_eq!(first.as_uuid().get_variant(), ::uuid::Variant::RFC4122);
    assert_eq!(first.into_uuid(), *first.as_uuid());

    let text = first.to_string();
    assert_eq!(text, "ffffffff-ffff-8fff-bfff-ffffffffffff");
    assert_eq!(text.parse::<UuidV8>(), Ok(first));

    let owned: String = first.into();
    assert_eq!(owned, text);
    assert_eq!(UuidV8::try_from(owned), Ok(first));

    assert!("ffffffff-ffff-4fff-bfff-ffffffffffff"
        .parse::<UuidV8>()
        .is_err());
    assert!("ffffffff-ffff-8fff-ffff-ffffffffffff"
        .parse::<UuidV8>()
        .is_err());
}

#[cfg(feature = "serde")]
#[test]
fn uuid_v8_wire_format_uses_text() {
    let value = "ffffffff-ffff-8fff-bfff-ffffffffffff";
    serde_test::assert_tokens(
        &value.parse::<UuidV8>().unwrap(),
        &[serde_test::Token::Str(value)],
    );
}

#[cfg(feature = "crypto-blake3")]
#[test]
fn uuid_v8_from_blake3_seed_is_deterministic_and_distinct() {
    let charge_first = UuidV8::from_blake3_seed(b"order_101.charge_card");
    let charge_second = UuidV8::from_blake3_seed(b"order_101.charge_card");
    let task_id = UuidV8::from_blake3_seed(b"task::order_101.charge_card");

    assert_eq!(charge_first, charge_second);
    assert_ne!(charge_first, task_id);
    assert_eq!(charge_first.as_uuid().get_version_num(), 8);
    assert_eq!(
        charge_first.as_uuid().get_variant(),
        ::uuid::Variant::RFC4122
    );
    assert_eq!(task_id.as_uuid().get_version_num(), 8);
    assert_eq!(task_id.as_uuid().get_variant(), ::uuid::Variant::RFC4122);
}

#[cfg(feature = "crypto-blake3")]
#[test]
fn blake3_hasher_matches_standard_vectors() {
    use foundation_compact::crypto::{Blake3Hasher, ByteHasher};

    let empty_expected: [u8; 32] = [
        0xaf, 0x13, 0x49, 0xb9, 0xf5, 0xf9, 0xa1, 0xa6, 0xa0, 0x40, 0x4d, 0xea, 0x36, 0xdc, 0xc9,
        0x49, 0x9b, 0xcb, 0x25, 0xc9, 0xad, 0xc1, 0x12, 0xb7, 0xcc, 0x9a, 0x93, 0xca, 0xe4, 0x1f,
        0x32, 0x62,
    ];
    let abc_expected: [u8; 32] = [
        0x64, 0x37, 0xb3, 0xac, 0x38, 0x46, 0x51, 0x33, 0xff, 0xb6, 0x3b, 0x75, 0x27, 0x3a, 0x8d,
        0xb5, 0x48, 0xc5, 0x58, 0x46, 0x5d, 0x79, 0xdb, 0x03, 0xfd, 0x35, 0x9c, 0x6c, 0xd5, 0xbd,
        0x9d, 0x85,
    ];

    let hasher = Blake3Hasher;
    assert_eq!(Blake3Hasher::hash_bytes(b""), empty_expected);
    assert_eq!(hasher.hash(b""), empty_expected);
    assert_eq!(Blake3Hasher::hash_bytes(b"abc"), abc_expected);
    assert_eq!(hasher.hash(b"abc"), abc_expected);
}

#[cfg(feature = "crypto-blake3")]
#[test]
fn blake3_hash_xof_is_deterministic_and_matches_32_byte_digest() {
    use foundation_compact::crypto::Blake3Hasher;

    let input = b"durable-promise-xof-seed";
    let mut first_16 = [0_u8; 16];
    let mut second_16 = [0_u8; 16];
    Blake3Hasher::hash_xof(input, &mut first_16);
    Blake3Hasher::hash_xof(input, &mut second_16);
    assert_eq!(first_16, second_16);
    assert_ne!(first_16, [0_u8; 16]);

    let mut out_32 = [0_u8; 32];
    Blake3Hasher::hash_xof(input, &mut out_32);
    assert_eq!(out_32, Blake3Hasher::hash_bytes(input));

    let mut out_96 = [0_u8; 96];
    Blake3Hasher::hash_xof(input, &mut out_96);
    assert_ne!(out_96, [0_u8; 96]);
    assert_eq!(&out_96[..16], &first_16);
    assert_eq!(&out_96[..32], &out_32);
    assert_ne!(&out_96[..32], &out_96[32..64]);
    assert_ne!(&out_96[32..64], &out_96[64..96]);

    let mut other_16 = [0_u8; 16];
    Blake3Hasher::hash_xof(b"durable-promise-xof-other", &mut other_16);
    assert_ne!(first_16, other_16);
}

#[cfg(feature = "crypto-blake3")]
#[test]
fn blake3_stream_hasher_matches_one_shot_hasher_across_inputs() {
    use foundation_compact::crypto::{Blake3Hasher, Blake3StreamHasher};

    let empty = Blake3StreamHasher::new();
    assert_eq!(empty.finalize(), Blake3Hasher::hash_bytes(b""));
    assert_eq!(
        Blake3StreamHasher::default().finalize(),
        Blake3Hasher::hash_bytes(b"")
    );

    let single_payload = b"single-chunk-blake3-payload";
    let mut single = Blake3StreamHasher::new();
    single.update(single_payload);
    assert_eq!(single.finalize(), Blake3Hasher::hash_bytes(single_payload));
    // Calling finalize twice does not mutate internal state.
    assert_eq!(single.finalize(), Blake3Hasher::hash_bytes(single_payload));

    let multi_payload: Vec<u8> = (0..10_000_u32).map(|i| (i % 251) as u8).collect();
    let mut multi = Blake3StreamHasher::new();
    for chunk in multi_payload.chunks(137) {
        multi.update(chunk);
    }
    assert_eq!(multi.finalize(), Blake3Hasher::hash_bytes(&multi_payload));
}

#[cfg(feature = "crypto-sha2")]
#[test]
fn sha256_hasher_matches_standard_vectors() {
    use foundation_compact::crypto::{ByteHasher, Sha256Hasher};

    let empty_expected: [u8; 32] = [
        0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9,
        0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52,
        0xb8, 0x55,
    ];
    let abc_expected: [u8; 32] = [
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22,
        0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00,
        0x15, 0xad,
    ];

    let hasher = Sha256Hasher;
    assert_eq!(Sha256Hasher::hash_bytes(b""), empty_expected);
    assert_eq!(hasher.hash(b""), empty_expected);
    assert_eq!(Sha256Hasher::hash_bytes(b"abc"), abc_expected);
    assert_eq!(hasher.hash(b"abc"), abc_expected);
}

struct TestXorSigner {
    public_key: ActorPublicKey,
}

impl TestXorSigner {
    fn new(key_bytes: Vec<u8>) -> Self {
        Self {
            public_key: ActorPublicKey::new(key_bytes),
        }
    }

    fn compute_tag(key: &[u8], message: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(key.len() + message.len());
        for (index, byte) in message.iter().enumerate() {
            let mask = key[index % key.len()];
            out.push(byte ^ mask);
        }
        out.extend_from_slice(key);
        out
    }
}

impl ActorSigner for TestXorSigner {
    fn public_key(&self) -> &ActorPublicKey {
        &self.public_key
    }

    fn sign(&self, message: &[u8]) -> Result<RequestSignature, SigningError> {
        if self.public_key.as_bytes().is_empty() {
            return Err(SigningError::InvalidKey);
        }
        Ok(RequestSignature::new(Self::compute_tag(
            self.public_key.as_bytes(),
            message,
        )))
    }
}

struct TestXorVerifier;

impl SignatureVerifier for TestXorVerifier {
    fn verify(
        &self,
        public_key: &ActorPublicKey,
        message: &[u8],
        signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        if public_key.as_bytes().is_empty() {
            return Err(SigningError::InvalidKey);
        }
        let expected = TestXorSigner::compute_tag(public_key.as_bytes(), message);
        if signature.as_bytes() == expected.as_slice() {
            Ok(())
        } else {
            Err(SigningError::InvalidSignature)
        }
    }
}

#[test]
fn actor_signer_and_verifier_round_trip() {
    let signer = TestXorSigner::new(vec![0x11, 0x22, 0x33, 0x44]);
    let verifier = TestXorVerifier;
    let message = b"promise:order_101:resolve";

    let signature = signer.sign(message).unwrap();
    assert_eq!(
        verifier.verify(signer.public_key(), message, &signature),
        Ok(())
    );

    let wrong_key = ActorPublicKey::new(vec![0x99, 0x88, 0x77, 0x66]);
    assert_eq!(
        verifier.verify(&wrong_key, message, &signature),
        Err(SigningError::InvalidSignature)
    );

    assert_eq!(
        verifier.verify(signer.public_key(), b"promise:order_101:reject", &signature),
        Err(SigningError::InvalidSignature)
    );

    assert_eq!(
        signer.public_key().clone().into_bytes(),
        vec![0x11, 0x22, 0x33, 0x44]
    );
    assert_eq!(signer.public_key().to_string(), "11223344");
    assert_eq!(ActorPublicKey::new(vec![0x00, 0xaf]).to_string(), "00af");
    assert_eq!(ActorPublicKey::new(Vec::new()).to_string(), "");
    assert_eq!(signature.clone().into_bytes().len(), message.len() + 4);
    assert_eq!(
        SigningError::InvalidSignature.to_string(),
        "invalid signature"
    );
    assert_eq!(SigningError::InvalidKey.to_string(), "invalid key");
    assert_eq!(
        SigningError::SigningFailed("backend".to_string()).to_string(),
        "signing failed: backend"
    );
}

#[cfg(all(feature = "crypto-ed25519", feature = "crypto-blake3"))]
#[test]
fn ed25519_from_name_and_from_name_with_secret_are_deterministic_and_verify() {
    use foundation_compact::crypto::{Ed25519ActorSigner, Ed25519SignatureVerifier};

    let verifier = Ed25519SignatureVerifier::new();
    let message = b"promise:order-100:claim";

    let worker_one_a = Ed25519ActorSigner::from_name("worker-1");
    let worker_one_b = Ed25519ActorSigner::from_name("worker-1");
    let worker_two = Ed25519ActorSigner::from_name("worker-2");
    let client = Ed25519ActorSigner::from_name("checkout-client");

    assert_eq!(worker_one_a.public_key(), worker_one_b.public_key());
    assert_ne!(worker_one_a.public_key(), worker_two.public_key());
    assert_ne!(worker_one_a.public_key(), client.public_key());
    assert_ne!(worker_two.public_key(), client.public_key());

    let name_sig = worker_one_a.sign(message).unwrap();
    assert_eq!(
        verifier.verify(worker_one_b.public_key(), message, &name_sig),
        Ok(())
    );
    assert_eq!(
        verifier.verify(worker_two.public_key(), message, &name_sig),
        Err(SigningError::InvalidSignature)
    );

    let keyed_a = Ed25519ActorSigner::from_name_with_secret("worker-1", b"cluster-secret");
    let keyed_b = Ed25519ActorSigner::from_name_with_secret("worker-1", b"cluster-secret");
    let keyed_other_secret = Ed25519ActorSigner::from_name_with_secret("worker-1", b"other-secret");
    let keyed_split_one = Ed25519ActorSigner::from_name_with_secret("a", b"bc");
    let keyed_split_two = Ed25519ActorSigner::from_name_with_secret("ab", b"c");

    assert_eq!(keyed_a.public_key(), keyed_b.public_key());
    assert_ne!(keyed_a.public_key(), worker_one_a.public_key());
    assert_ne!(keyed_a.public_key(), keyed_other_secret.public_key());
    assert_ne!(keyed_split_one.public_key(), keyed_split_two.public_key());

    let keyed_sig = keyed_a.sign(message).unwrap();
    assert_eq!(
        verifier.verify(keyed_b.public_key(), message, &keyed_sig),
        Ok(())
    );
    assert_eq!(
        verifier.verify(keyed_other_secret.public_key(), message, &keyed_sig),
        Err(SigningError::InvalidSignature)
    );
    assert_eq!(
        verifier.verify(
            keyed_b.public_key(),
            b"promise:order-100:tamper",
            &keyed_sig
        ),
        Err(SigningError::InvalidSignature)
    );
}
