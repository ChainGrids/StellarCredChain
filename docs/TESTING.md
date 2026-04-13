# Testing Guide

This document covers CredChain's testing strategy, how to run the existing test suite, and how to write new tests.

---

## Overview

CredChain's test suite lives in the smart contract layer. The Soroban SDK provides a full in-process test environment that simulates the blockchain — no running node required.

All tests are in:

```
contract/credchain-stellar/contracts/credchain/src/test.rs
```

---

## Running the Tests

```bash
cd contract/credchain-stellar
cargo test
```

Expected output:

```
running 5 tests
test test_init_and_get_score ... ok
test test_add_score ... ok
test test_reduce_score ... ok
test test_score_floors_at_zero ... ok
test test_double_init_panics ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

To run a specific test:

```bash
cargo test test_score_floors_at_zero
```

To see output from passing tests (useful for debugging):

```bash
cargo test -- --nocapture
```

---

## Test Coverage

### `test_init_and_get_score`

Verifies that:
- A user can be initialized
- Their initial score is `0`
- `get_score` returns the correct value

```rust
#[test]
fn test_init_and_get_score() {
    let env = Env::default();
    let contract_id = env.register(CredChain, ());
    let client = CredChainClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    client.init_user(&user);

    assert_eq!(client.get_score(&user), 0);
}
```

---

### `test_add_score`

Verifies that:
- `add_score` correctly accumulates points across multiple calls
- The final score equals the sum of all additions

```rust
#[test]
fn test_add_score() {
    let env = Env::default();
    env.mock_all_auths();
    // ...
    client.add_score(&caller, &user, &10);
    client.add_score(&caller, &user, &5);
    assert_eq!(client.get_score(&user), 15);
}
```

---

### `test_reduce_score`

Verifies that:
- `reduce_score` correctly subtracts points
- The score reflects the net result of additions and reductions

---

### `test_score_floors_at_zero`

Verifies that:
- Reducing by more than the current score does not produce a negative value
- The score is clamped to `0`

This is a critical safety test — without this behavior, a malicious caller could drive a score deeply negative.

---

### `test_double_init_panics`

Verifies that:
- Calling `init_user` twice on the same address panics
- The panic message is `"user already initialized"`

```rust
#[test]
#[should_panic(expected = "user already initialized")]
fn test_double_init_panics() {
    // ...
    client.init_user(&user);
    client.init_user(&user); // should panic
}
```

---

## Writing New Tests

### Setup Pattern

Every test follows the same setup:

```rust
#[test]
fn test_my_feature() {
    // 1. Create a fresh Soroban environment
    let env = Env::default();

    // 2. Mock auth so require_auth() passes without real signatures
    env.mock_all_auths();

    // 3. Register the contract and get a client
    let contract_id = env.register(CredChain, ());
    let client = CredChainClient::new(&env, &contract_id);

    // 4. Generate test addresses
    let user = Address::generate(&env);
    let caller = Address::generate(&env);

    // 5. Write your assertions
    client.init_user(&user);
    client.add_score(&caller, &user, &50);
    assert_eq!(client.get_score(&user), 50);
}
```

### Testing Auth Enforcement

To test that a function correctly rejects unauthorized callers, do NOT call `env.mock_all_auths()`. Instead, use `env.mock_auths()` with specific auth entries, or let the auth check fail naturally:

```rust
#[test]
#[should_panic]
fn test_add_score_requires_auth() {
    let env = Env::default();
    // No mock_all_auths — auth will fail
    let contract_id = env.register(CredChain, ());
    let client = CredChainClient::new(&env, &contract_id);

    let caller = Address::generate(&env);
    let user = Address::generate(&env);
    client.init_user(&user);

    // This should panic because caller hasn't authenticated
    client.add_score(&caller, &user, &10);
}
```

### Testing Events

Soroban's test environment captures emitted events. You can assert on them:

```rust
let events = env.events().all();
// events is a Vec of (ContractId, Topics, Data)
assert!(!events.is_empty());
```

---

## Frontend Type Checking

The frontend doesn't have unit tests yet, but you can run a TypeScript type check:

```bash
cd frontend/credchain-ui
npx tsc --noEmit
```

This catches type errors across all `.ts` and `.tsx` files without producing build output.

---

## What to Test Next

These are areas where additional test coverage would strengthen the project:

| Area | Test Idea |
|---|---|
| `get_score` on uninitialized address | Should return `0` without panicking |
| Large score values | Test with `i128::MAX` to check for overflow |
| Multiple callers, same user | Verify scores accumulate correctly from different callers |
| Event emission | Assert correct event topics and data for each function |
| Auth specificity | Verify that `caller_A` cannot auth as `caller_B` |

---

## Soroban Test Environment Notes

- `Env::default()` creates a fresh, isolated ledger for each test — no state leaks between tests.
- `env.mock_all_auths()` bypasses signature verification. Use it for tests that aren't specifically testing auth.
- `Address::generate(&env)` creates a random valid address. It does not correspond to a real keypair.
- The test client (`CredChainClient`) is auto-generated by the Soroban SDK macros from your contract's public interface.
