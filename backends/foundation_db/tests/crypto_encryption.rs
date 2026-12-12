use foundation_context::env::{EntropySource as _, SeededEntropy};
use foundation_context::Ctx;
use foundation_db::{decrypt, encrypt, EncryptionKey, StorageError};
use std::sync::Arc;

fn key(seed: u64) -> EncryptionKey {
    let entropy = SeededEntropy::new(seed);
    EncryptionKey::from_entropy(|bytes| entropy.fill(bytes)).expect("seeded entropy never fails")
}

fn ctx() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(foundation_context::MonotonicClock::new()));
    ctx.store(foundation_core::env::simulated(&ctx, 7).expect("seeded env"));
    ctx
}

#[test]
fn encrypt_decrypt_roundtrip() {
    let key = key(1);
    let plaintext = b"Hello, World!";

    let encrypted = encrypt(&key, plaintext, &ctx()).unwrap();
    assert_ne!(encrypted.as_slice(), plaintext.as_slice());

    let decrypted = decrypt(&key, &encrypted).unwrap();
    assert_eq!(decrypted.as_slice(), plaintext.as_slice());
}

#[test]
fn wrong_key_fails() {
    let key1 = key(1);
    let key2 = key(2);
    let plaintext = b"Secret message";

    let encrypted = encrypt(&key1, plaintext, &ctx()).unwrap();
    let result = decrypt(&key2, &encrypted);
    assert!(matches!(result, Err(StorageError::Encryption(_))));
}
