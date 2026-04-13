# Architecture

This document describes the system design, data flow, and technical decisions behind CredChain.

---

## Overview

CredChain is a two-layer system:

1. **Smart Contract Layer** — A Soroban contract written in Rust that stores and manages reputation scores on the Stellar blockchain.
2. **Frontend Layer** — A React + TypeScript application that reads scores from the contract and (in future iterations) submits signed transactions to update them.

The contract is the source of truth. The frontend is a read/write interface. Any other dApp can integrate directly with the contract without going through the CredChain frontend at all — that's the point.

---

## Contract Design

### Language & Runtime

The contract is written in **Rust** and compiled to **WebAssembly (WASM)**. It runs inside the **Soroban** smart contract platform, which is natively integrated into the Stellar network.

Soroban provides:
- A sandboxed WASM execution environment
- Deterministic execution across all validators
- A structured storage model (Instance, Persistent, Temporary)
- A host-managed event system
- Built-in authentication primitives (`require_auth`)

### Core Data Model

```
Wallet Address (Address)
    └── Score (i128)          — stored in Persistent storage under DataKey::Score(address)
    └── Initialized (bool)    — stored in Persistent storage under DataKey::Initialized(address)
```

Scores are `i128` — a 128-bit signed integer. In practice scores are always `>= 0` (floored), but `i128` gives headroom for future weighted or signed intermediate calculations.

### Storage Strategy

CredChain uses **Persistent Storage** for all data.

| Data | Storage Type | Reason |
|---|---|---|
| `Score(Address)` | Persistent | Must survive indefinitely — reputation is long-lived data |
| `Initialized(Address)` | Persistent | Guards against re-initialization — must be permanent |

Persistent storage in Soroban has a TTL (time-to-live) that is automatically extended on access. For a reputation system, scores should never expire as long as the wallet is active. Future versions may implement explicit TTL extension calls or archival logic.

We deliberately avoid Temporary storage for scores because temporary entries can be evicted by the network after their TTL expires, which would silently reset a wallet's reputation.

### Authentication Model

Write operations (`add_score`, `reduce_score`) require the `caller` to invoke `require_auth()`. This means:

- The transaction must be signed by the `caller` keypair
- Soroban validates the signature cryptographically before the function body executes
- If auth fails, the entire transaction is rejected — no partial state changes

This prevents:
- Anonymous score manipulation
- Replay attacks (Soroban handles nonces at the transaction level)
- Unauthorized third-party writes

`init_user` and `get_score` do not require auth. Initialization is permissionless (anyone can register a wallet), and score reads are public by design.

### Event System

Every state-changing function emits a Soroban event:

| Function | Event Topic | Event Data |
|---|---|---|
| `init_user` | `("init", user)` | `()` |
| `add_score` | `("add", user)` | `value: i128` |
| `reduce_score` | `("reduce", user)` | `value: i128` |

Events are indexed by the Stellar network and can be queried via Horizon or a custom indexer. This gives off-chain systems (dashboards, analytics, notifications) a full audit trail of every reputation change without needing to store anything themselves.

---

## Frontend Design

### Stack

- **Vite** — build tool and dev server
- **React 18** — UI framework
- **TypeScript** — type safety across the entire frontend
- **@stellar/stellar-sdk** — official Stellar SDK for RPC calls and transaction building

### RPC Integration

The frontend communicates with the contract via **Soroban RPC**. For read-only operations like `get_score`, it uses `simulateTransaction` — this executes the contract function in a read-only context without submitting anything to the network. No wallet signature is needed for reads.

For write operations (future: `add_score`, `reduce_score`), the flow will be:
1. Build the transaction with `TransactionBuilder`
2. Simulate to get the footprint and resource fees
3. Assemble the transaction with the simulation result
4. Sign with Freighter wallet
5. Submit via `sendTransaction`
6. Poll `getTransaction` until confirmed

### Environment Configuration

All network-specific values are injected via environment variables (`.env`):

```
VITE_CONTRACT_ID      — deployed contract address
VITE_RPC_URL          — Soroban RPC endpoint
VITE_NETWORK_PASSPHRASE — network identifier
```

This makes it trivial to switch between testnet and mainnet without code changes.

---

## Data Flow

### Reading a Score

```
User enters wallet address
        │
        ▼
credchain.ts: getScore(address)
        │
        ▼
Build Transaction (get_score call)
        │
        ▼
simulateTransaction → Soroban RPC
        │
        ▼
Parse retval (ScVal → bigint)
        │
        ▼
Display score in UI
```

### Writing a Score (future)

```
Caller submits (user, value)
        │
        ▼
Build Transaction (add_score / reduce_score)
        │
        ▼
simulateTransaction → get footprint + fees
        │
        ▼
assembleTransaction
        │
        ▼
Sign with Freighter
        │
        ▼
sendTransaction → Soroban RPC
        │
        ▼
Poll getTransaction until SUCCESS
        │
        ▼
Refresh score display
```

---

## Future Architecture Considerations

| Area | Current State | Future Direction |
|---|---|---|
| Score weighting | Flat points | Weighted by interaction type (job completion vs. review) |
| Anti-spam | Auth-gated | Staking requirement or proof-of-interaction |
| Score history | Events only | Off-chain indexer + history UI |
| Multi-dApp writes | Manual integration | Published TypeScript SDK |
| Score decay | None | Optional time-based decay for inactive wallets |
| Dispute resolution | Simple reduce | Multi-party dispute contract |
