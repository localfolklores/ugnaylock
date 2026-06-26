#![cfg(test)]
 
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{Env, String};
 
/// Test 1 (Happy path): lock funds, advance ledger time past the unlock
/// timestamp, then claim successfully as the recipient.
#[test]
fn test_lock_then_claim_happy_path() {
    let env = Env::default();
    env.mock_all_auths();
 
    let contract_id = env.register(UgnayLock, ());
    let client = UgnayLockClient::new(&env, &contract_id);
 
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let label = String::from_str(&env, "Tuition Fund");
 
    // Lock 15,000 (smallest USDC unit assumed, e.g. cents) unlocking at t=1000.
    let lock_id = client.lock_funds(&sender, &recipient, &15_000i128, &1000u64, &label);
 
    // Move the ledger's timestamp forward past the unlock time.
    env.ledger().set_timestamp(1500);
 
    let released_amount = client.claim(&recipient, &lock_id);
    assert_eq!(released_amount, 15_000i128);
 
    let lock = client.get_lock(&lock_id);
    assert!(lock.claimed);
}
 
/// Test 2 (Edge case): claiming before the unlock timestamp must fail with
/// LockError::StillLocked, and must not mark the lock as claimed.
#[test]
fn test_claim_before_unlock_fails() {
    let env = Env::default();
    env.mock_all_auths();
 
    let contract_id = env.register(UgnayLock, ());
    let client = UgnayLockClient::new(&env, &contract_id);
 
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let label = String::from_str(&env, "Tuition Fund");
 
    let lock_id = client.lock_funds(&sender, &recipient, &15_000i128, &1000u64, &label);
 
    // Ledger timestamp starts at 0 by default, well before unlock_timestamp.
    let result = client.try_claim(&recipient, &lock_id);
    assert_eq!(result, Err(Ok(LockError::StillLocked)));
 
    // Confirm the lock was not silently marked as claimed.
    let lock = client.get_lock(&lock_id);
    assert!(!lock.claimed);
}
 
/// Test 3 (State verification): after a successful claim, contract storage
/// reflects amount, recipient, and claimed status correctly, and a second
/// claim attempt is rejected because the lock is already claimed.
#[test]
fn test_state_after_claim_is_correct_and_not_double_claimable() {
    let env = Env::default();
    env.mock_all_auths();
 
    let contract_id = env.register(UgnayLock, ());
    let client = UgnayLockClient::new(&env, &contract_id);
 
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let label = String::from_str(&env, "Tuition Fund");
 
    let lock_id = client.lock_funds(&sender, &recipient, &20_000i128, &500u64, &label);
 
    env.ledger().set_timestamp(600);
    client.claim(&recipient, &lock_id);
 
    let lock = client.get_lock(&lock_id);
    assert_eq!(lock.amount, 20_000i128);
    assert_eq!(lock.recipient, recipient);
    assert_eq!(lock.sender, sender);
    assert!(lock.claimed);
 
    // A second claim on the same lock must fail.
    let second_attempt = client.try_claim(&recipient, &lock_id);
    assert_eq!(second_attempt, Err(Ok(LockError::AlreadyClaimed)));
}
 
/// Test 4 (Edge case): a caller who is not the named recipient cannot claim
/// the lock, even after the unlock timestamp has passed.
#[test]
fn test_claim_by_wrong_caller_fails() {
    let env = Env::default();
    env.mock_all_auths();
 
    let contract_id = env.register(UgnayLock, ());
    let client = UgnayLockClient::new(&env, &contract_id);
 
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let impostor = Address::generate(&env);
    let label = String::from_str(&env, "Tuition Fund");
 
    let lock_id = client.lock_funds(&sender, &recipient, &10_000i128, &100u64, &label);
 
    env.ledger().set_timestamp(200);
 
    let result = client.try_claim(&impostor, &lock_id);
    assert_eq!(result, Err(Ok(LockError::NotRecipient)));
}
 
/// Test 5 (Edge case): locking a non-positive amount is rejected up front,
/// before any storage is written.
#[test]
fn test_lock_with_invalid_amount_fails() {
    let env = Env::default();
    env.mock_all_auths();
 
    let contract_id = env.register(UgnayLock, ());
    let client = UgnayLockClient::new(&env, &contract_id);
 
    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let label = String::from_str(&env, "Tuition Fund");
 
    let result = client.try_lock_funds(&sender, &recipient, &0i128, &1000u64, &label);
    assert_eq!(result, Err(Ok(LockError::InvalidAmount)));
}