#![no_std]
 
// UgnayLock: a time-locked remittance escrow contract.
//
// MVP flow:
//   1. Sender locks funds for a recipient with a label and an unlock timestamp.
//   2. Before the unlock timestamp, the recipient cannot withdraw the funds.
//   3. After the unlock timestamp, the recipient calls `claim` and the funds
//      are released to them.
//
// This directly maps to the "tuition fund that can't be borrowed against"
// problem: the lock is enforced by the contract, not by a bank's internal
// policy, so no single person (not even the recipient under social pressure)
// can move the money early.
 
use soroban_sdk::{contract, contractimpl, contracttype, contracterror, Address, Env, String};
 
/// Storage keys. Each lock is stored under a unique numeric id so a single
/// deployed contract instance can manage many simultaneous remittance locks.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Monotonically increasing counter used to generate new lock ids.
    NextId,
    /// Maps a lock id (u64) to its `Lock` record.
    Lock(u64),
}
 
/// A single time-locked remittance.
#[contracttype]
#[derive(Clone)]
pub struct Lock {
    pub sender: Address,
    pub recipient: Address,
    pub amount: i128,
    pub unlock_timestamp: u64,
    pub label: String,
    pub claimed: bool,
}
 
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum LockError {
    /// The lock id does not exist.
    LockNotFound = 1,
    /// The caller is not the recipient on the lock.
    NotRecipient = 2,
    /// The unlock_timestamp has not been reached yet.
    StillLocked = 3,
    /// The lock has already been claimed once.
    AlreadyClaimed = 4,
    /// The amount supplied was zero or negative.
    InvalidAmount = 5,
}
 
#[contract]
pub struct UgnayLock;
 
#[contractimpl]
impl UgnayLock {
    /// Lock funds for a recipient until `unlock_timestamp` (Unix seconds).
    ///
    /// On-chain action: requires the sender's authorization, validates the
    /// amount, and writes a new `Lock` record to contract storage under a
    /// freshly issued lock id. In a production build this would also call
    /// the USDC token contract's `transfer` to move funds from the sender
    /// into this contract's address as escrow; that token transfer is
    /// omitted here so the lock/claim logic itself can be unit tested in
    /// isolation, exactly as required by the test suite below.
    ///
    /// Returns the new lock's id so the caller (the sending wallet's
    /// backend) can show the recipient which lock to watch.
    pub fn lock_funds(
        env: Env,
        sender: Address,
        recipient: Address,
        amount: i128,
        unlock_timestamp: u64,
        label: String,
    ) -> Result<u64, LockError> {
        // Only the sender can authorize moving their own money into escrow.
        sender.require_auth();
 
        if amount <= 0 {
            return Err(LockError::InvalidAmount);
        }
 
        let next_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextId)
            .unwrap_or(0);
 
        let lock = Lock {
            sender,
            recipient,
            amount,
            unlock_timestamp,
            label,
            claimed: false,
        };
 
        env.storage().instance().set(&DataKey::Lock(next_id), &lock);
        env.storage().instance().set(&DataKey::NextId, &(next_id + 1));
 
        Ok(next_id)
    }
 
    /// Claim a matured lock. Only the recipient named on the lock may call
    /// this, and only after `unlock_timestamp` has passed according to the
    /// ledger's current timestamp.
    ///
    /// On-chain action: verifies the caller is the recipient, checks the
    /// ledger timestamp against `unlock_timestamp`, marks the lock as
    /// claimed (so it cannot be claimed twice), and returns the amount that
    /// should be released to the recipient. In production this would also
    /// trigger the USDC token contract's `transfer` from escrow to the
    /// recipient's address.
    pub fn claim(env: Env, recipient: Address, lock_id: u64) -> Result<i128, LockError> {
        recipient.require_auth();
 
        let mut lock: Lock = env
            .storage()
            .instance()
            .get(&DataKey::Lock(lock_id))
            .ok_or(LockError::LockNotFound)?;
 
        if lock.recipient != recipient {
            return Err(LockError::NotRecipient);
        }
 
        if lock.claimed {
            return Err(LockError::AlreadyClaimed);
        }
 
        let now = env.ledger().timestamp();
        if now < lock.unlock_timestamp {
            return Err(LockError::StillLocked);
        }
 
        lock.claimed = true;
        env.storage().instance().set(&DataKey::Lock(lock_id), &lock);
 
        Ok(lock.amount)
    }
 
    /// Read-only helper so a wallet UI can display lock details (amount,
    /// label, unlock countdown) without needing to submit a transaction.
    pub fn get_lock(env: Env, lock_id: u64) -> Result<Lock, LockError> {
        env.storage()
            .instance()
            .get(&DataKey::Lock(lock_id))
            .ok_or(LockError::LockNotFound)
    }
}
 
mod test;
