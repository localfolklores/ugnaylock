UgnayLock

A Soroban smart contract that lets an OFW lock a remittance for a recipient until a chosen unlock date, so the money can't be borrowed away before it's needed.

Problem

A jeepney driver's wife in Bulacan receives a ₱15,000 remittance from her husband working in Dubai. Within two days, a relative convinces her to lend half of it out. The money meant for their daughter's tuition deadline is gone before it's needed, and there's no way for the sender to have prevented it.

Solution

The sender locks remittance funds on-chain into a labeled goal (e.g. "Tuition — unlocks July 15") at the moment of sending. The recipient's wallet shows the locked balance and a countdown, but the funds are not withdrawable before the unlock condition — enforced by the contract itself, not by a bank's internal policy or the recipient's willpower. Stellar is essential here because settlement is final in seconds, fees are fractions of a cent (making it economical to lock even small, frequent remittances), and the lock logic is composable with any wallet — GCash, Maya, or others — that can read a Stellar-anchored balance.

Timeline (hackathon build)


Hour 0–1: Scaffold contract, define Lock struct and storage keys
Hour 1–3: Implement lock_funds and claim
Hour 3–4: Write and pass all 5 unit tests
Hour 4–5: Deploy to testnet, wire up a minimal wallet UI showing the countdown
Hour 5–6: Demo polish (label display, fast-forwarded "unlock" for the live demo)


Stellar Features Used


USDC transfers (escrow custody of remitted funds — integration point noted in code)
Soroban smart contracts (the lock/claim logic itself)
Trustlines (recipient must hold a USDC trustline to receive released funds)


Vision and Purpose

Wallets like GCash and Maya are where families spend money. UgnayLock (part of the broader Ugnay platform) is where OFWs protect money on its way to the people who need it — turning a single remittance into a commitment device, not just a transfer.

Prerequisites


Rust (stable toolchain, 1.79+ recommended)
Soroban CLI / Stellar CLI (stellar binary), version 22.x or later
wasm32v1-none Rust target installed: rustup target add wasm32v1-none


How to Build

bashstellar contract build

This produces target/wasm32v1-none/release/ugnay_lock.wasm.

How to Test

bashcargo test

This runs all 5 tests defined in src/test.rs.

How to Deploy to Testnet

bashstellar keys generate alice --network testnet --fund

stellar contract deploy \
  --wasm target/wasm32v1-none/release/ugnay_lock.wasm \
  --source-account alice \
  --network testnet \
  --alias ugnay_lock

Sample CLI Invocation

Lock funds (sender = alice, recipient = bob, amount = 15000, unlocks at Unix timestamp 1752537600, label = "Tuition Fund"):

bashstellar contract invoke \
  --id ugnay_lock \
  --source-account alice \
  --network testnet \
  -- \
  lock_funds \
  --sender alice \
  --recipient bob \
  --amount 15000 \
  --unlock_timestamp 1752537600 \
  --label "Tuition Fund"

Claim funds (after the unlock timestamp has passed), using the lock_id returned above (example: 0):

bashstellar contract invoke \
  --id ugnay_lock \
  --source-account bob \
  --network testnet \
  -- \
  claim \
  --recipient bob \
  --lock_id 0

License

MIT
## Deployed Contract

| Field | Value |
|-------|-------|
| Contract ID | `CCI3CV5LMCWKO2GTZ4ISIZYQWMNNK273XWO77Z5FL3563F4WRVO4LYYM` |
| Network | testnet |
| Explorer | [View on stellar.expert](https://stellar.expert/explorer/testnet/contract/CCI3CV5LMCWKO2GTZ4ISIZYQWMNNK273XWO77Z5FL3563F4WRVO4LYYM) |
| Deploy Tx | [View transaction](https://stellar.expert/explorer/testnet/tx/331830c300e6ebfaeaaf74840b62de21efdf39693599de51655a985dc8a3d77c) |
| Deployed | 2026-06-26 08:09:15 UTC |
| Wallet | freighter (`GA77…J22O`) |

![Screenshot 2026-06-26 160955.png](./assets/Screenshot%202026-06-26%20160955.png)