# API Reference

This document covers the CredChain smart contract's public interface and how to interact with it from TypeScript.

---

## Contract Functions

All functions are defined in `contract/credchain-stellar/contracts/credchain/src/lib.rs`.

---

### `init_user`

Registers a wallet address in the reputation system and sets its initial score to `0`.

**Signature**
```rust
pub fn init_user(env: Env, user: Address)
```

**Parameters**

| Parameter | Type | Description |
|---|---|---|
| `user` | `Address` | The Stellar wallet address to register |

**Behavior**
- Checks if the address has already been initialized. If yes, panics with `"user already initialized"`.
- Stores `Score(user) = 0` in persistent storage.
- Stores `Initialized(user) = true` in persistent storage.
- Emits event: topic `("init", user)`, data `()`

**Auth required:** No

**Errors**

| Condition | Panic message |
|---|---|
| Address already initialized | `"user already initialized"` |

---

### `add_score`

Adds reputation points to a wallet address.

**Signature**
```rust
pub fn add_score(env: Env, caller: Address, user: Address, value: i128)
```

**Parameters**

| Parameter | Type | Description |
|---|---|---|
| `caller` | `Address` | The address submitting the reputation action (must sign the transaction) |
| `user` | `Address` | The wallet receiving the reputation points |
| `value` | `i128` | Number of points to add. Must be positive. |

**Behavior**
- Calls `caller.require_auth()` — transaction must be signed by `caller`.
- Asserts `value > 0`.
- Reads current score from persistent storage (defaults to `0` if not found).
- Writes `current + value` back to persistent storage.
- Emits event: topic `("add", user)`, data `value`

**Auth required:** Yes — `caller` must sign the transaction

**Errors**

| Condition | Behavior |
|---|---|
| `caller` did not sign | Transaction rejected by Soroban auth |
| `value <= 0` | Panics with assertion failure |

---

### `reduce_score`

Subtracts reputation points from a wallet address. Score is floored at `0`.

**Signature**
```rust
pub fn reduce_score(env: Env, caller: Address, user: Address, value: i128)
```

**Parameters**

| Parameter | Type | Description |
|---|---|---|
| `caller` | `Address` | The address submitting the dispute/penalty (must sign) |
| `user` | `Address` | The wallet being penalized |
| `value` | `i128` | Number of points to subtract. Must be positive. |

**Behavior**
- Calls `caller.require_auth()`.
- Asserts `value > 0`.
- Reads current score. If `current >= value`, writes `current - value`. Otherwise writes `0`.
- Emits event: topic `("reduce", user)`, data `value`

**Auth required:** Yes — `caller` must sign the transaction

**Errors**

| Condition | Behavior |
|---|---|
| `caller` did not sign | Transaction rejected |
| `value <= 0` | Panics with assertion failure |

---

### `get_score`

Returns the current reputation score for a wallet address.

**Signature**
```rust
pub fn get_score(env: Env, user: Address) -> i128
```

**Parameters**

| Parameter | Type | Description |
|---|---|---|
| `user` | `Address` | The wallet to query |

**Returns:** `i128` — the current score. Returns `0` if the address has never been initialized.

**Auth required:** No

---

## TypeScript Integration

### Installation

The frontend uses `@stellar/stellar-sdk`. Install it in your project:

```bash
npm install @stellar/stellar-sdk
```

---

### Reading a Score (No Wallet Required)

Use `simulateTransaction` for read-only calls. No signing needed.

```typescript
import * as StellarSdk from "@stellar/stellar-sdk";

const CONTRACT_ID = "YOUR_CONTRACT_ID";
const RPC_URL = "https://soroban-testnet.stellar.org";
const NETWORK_PASSPHRASE = StellarSdk.Networks.TESTNET;

const server = new StellarSdk.SorobanRpc.Server(RPC_URL);

async function getScore(walletAddress: string): Promise<bigint> {
  const contract = new StellarSdk.Contract(CONTRACT_ID);
  const account = await server.getAccount(walletAddress);

  const tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(
      contract.call(
        "get_score",
        StellarSdk.nativeToScVal(walletAddress, { type: "address" })
      )
    )
    .setTimeout(30)
    .build();

  const sim = await server.simulateTransaction(tx);

  if (StellarSdk.SorobanRpc.Api.isSimulationError(sim)) {
    throw new Error(sim.error);
  }

  const result = sim.result?.retval;
  return result ? StellarSdk.scValToNative(result) : 0n;
}
```

---

### Initializing a User (Wallet Required)

```typescript
import * as StellarSdk from "@stellar/stellar-sdk";

async function initUser(
  server: StellarSdk.SorobanRpc.Server,
  contractId: string,
  callerKeypair: StellarSdk.Keypair,
  userAddress: string,
  networkPassphrase: string
): Promise<string> {
  const contract = new StellarSdk.Contract(contractId);
  const account = await server.getAccount(callerKeypair.publicKey());

  let tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase,
  })
    .addOperation(
      contract.call(
        "init_user",
        StellarSdk.nativeToScVal(userAddress, { type: "address" })
      )
    )
    .setTimeout(30)
    .build();

  const sim = await server.simulateTransaction(tx);
  if (StellarSdk.SorobanRpc.Api.isSimulationError(sim)) {
    throw new Error(sim.error);
  }

  tx = StellarSdk.SorobanRpc.assembleTransaction(tx, sim).build();
  tx.sign(callerKeypair);

  const result = await server.sendTransaction(tx);
  return result.hash;
}
```

---

### Adding a Score (Wallet Required)

```typescript
async function addScore(
  server: StellarSdk.SorobanRpc.Server,
  contractId: string,
  callerKeypair: StellarSdk.Keypair,
  userAddress: string,
  value: number,
  networkPassphrase: string
): Promise<string> {
  const contract = new StellarSdk.Contract(contractId);
  const account = await server.getAccount(callerKeypair.publicKey());

  let tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase,
  })
    .addOperation(
      contract.call(
        "add_score",
        StellarSdk.nativeToScVal(callerKeypair.publicKey(), { type: "address" }),
        StellarSdk.nativeToScVal(userAddress, { type: "address" }),
        StellarSdk.nativeToScVal(value, { type: "i128" })
      )
    )
    .setTimeout(30)
    .build();

  const sim = await server.simulateTransaction(tx);
  if (StellarSdk.SorobanRpc.Api.isSimulationError(sim)) {
    throw new Error(sim.error);
  }

  tx = StellarSdk.SorobanRpc.assembleTransaction(tx, sim).build();
  tx.sign(callerKeypair);

  const result = await server.sendTransaction(tx);
  return result.hash;
}
```

---

## On-Chain Events

CredChain emits Soroban events on every state change. You can query them via Horizon or a Soroban RPC event subscription.

| Event | Topic | Data | Trigger |
|---|---|---|---|
| User initialized | `["init", <address>]` | `null` | `init_user` |
| Score added | `["add", <address>]` | `<i128 value>` | `add_score` |
| Score reduced | `["reduce", <address>]` | `<i128 value>` | `reduce_score` |

### Querying Events via RPC

```typescript
const events = await server.getEvents({
  startLedger: 1000000,
  filters: [
    {
      type: "contract",
      contractIds: [CONTRACT_ID],
      topics: [["add", "*"]],
    },
  ],
});
```

---

## Error Reference

| Error | Source | Description |
|---|---|---|
| `"user already initialized"` | `init_user` | Wallet was already registered |
| `"value must be positive"` | `add_score`, `reduce_score` | `value` was 0 or negative |
| Auth error | Soroban runtime | `caller` did not sign the transaction |
