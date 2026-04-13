<div align="center">

# CredChain

<img src="https://img.shields.io/badge/Stellar-Soroban-blueviolet" alt="Stellar Soroban" />
<img src="https://img.shields.io/badge/Language-Rust-orange" alt="Rust" />
<img src="https://img.shields.io/badge/Frontend-React%20%2B%20TypeScript-blue" alt="React TypeScript" />
<img src="https://img.shields.io/badge/Status-Testnet-green" alt="Status" />
<img src="https://img.shields.io/badge/License-MIT-lightgrey" alt="MIT License" />

**Portable On-Chain Reputation System — Your Web3 Trust Score**

[Overview](#-overview) · [Features](#-features) · [Architecture](#-architecture) · [Getting Started](#-getting-started) · [API Reference](#-api-reference) · [Contributing](#-contributing) · [Docs](#-documentation)

</div>

---

## 🧭 Overview

CredChain is an open-source reputation protocol built on **Stellar Soroban**. It gives every wallet a portable, verifiable trust score derived from real on-chain interactions — completed transactions, peer reviews, and dispute history.

Think of it as the **"GitHub stars of Web3 identity"** — a foundational layer that any dApp can plug into.

**The problem it solves:**
- Freelancers start from zero on every new platform
- Buyers and sellers have no way to verify credibility across dApps
- Reputation data is siloed, platform-specific, and easily gamed

**The solution:**
- A single wallet-based reputation score that lives on-chain
- Any dApp — marketplace, gig platform, lending protocol — can read and write to it
- Immutable, transparent, and anti-spam by design

---

## ✨ Features

| Feature | Description |
|---|---|
| **Wallet Reputation** | Every Stellar wallet gets a persistent on-chain score |
| **Positive Actions** | Reward wallets for completed jobs, transactions, or contributions |
| **Dispute Handling** | Reduce scores for reported bad actors — floored at 0, never negative |
| **Auth-Gated Writes** | Only authenticated callers can modify scores — prevents spam |
| **On-Chain Events** | Every score change emits a Soroban event for full auditability |
| **Open API** | Any dApp can integrate CredChain as reputation infrastructure |
| **Persistent Storage** | Scores survive ledger eviction via Soroban persistent storage |

---

## 🏗️ Architecture

```
/
├── contract/
│   └── credchain-stellar/          # Soroban smart contract (Rust)
│       └── contracts/credchain/
│           └── src/
│               ├── lib.rs          # Core reputation logic
│               └── test.rs         # Unit tests
├── frontend/
│   └── credchain-ui/               # React + TypeScript UI
│       └── src/
│           ├── App.tsx             # Main UI component
│           ├── credchain.ts        # Soroban RPC integration
│           ├── main.tsx            # Entry point
│           └── index.css
├── docs/                           # Full documentation
├── CONTRIBUTING.md
├── LICENSE
└── README.md
```

For a deep dive into system design, see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
For folder-level breakdown, see [docs/STRUCTURE.md](docs/STRUCTURE.md).

---

## 🔒 Security Design

CredChain is designed to be tamper-resistant from day one.

- **Auth-gated mutations** — `add_score` and `reduce_score` call `require_auth()` on the caller. No anonymous writes.
- **Idempotent initialization** — `init_user` can only be called once per wallet. Re-initialization panics.
- **Score floor** — Scores cannot go below 0. Malicious reduce calls are safely clamped.
- **Rust memory safety** — No null pointers, no buffer overflows, no undefined behavior.
- **Soroban sandboxing** — Contract runs in an isolated WASM environment with no access to host internals.
- **Event trail** — Every mutation emits an on-chain event (`init`, `add`, `reduce`) for off-chain indexing and auditing.

See [docs/SECURITY.md](docs/SECURITY.md) for the full security policy and vulnerability disclosure process.

---

## 🚀 Getting Started

### Prerequisites

| Tool | Version | Install |
|---|---|---|
| Rust | 1.70+ | [rustup.rs](https://rustup.rs) |
| WASM target | — | `rustup target add wasm32-unknown-unknown` |
| Stellar CLI | latest | `cargo install --locked stellar-cli` |
| Node.js | 18+ | [nodejs.org](https://nodejs.org) |
| Freighter Wallet | latest | [freighter.app](https://www.freighter.app) |

---

### 1. Clone the Repository

```bash
git clone https://github.com/ChainGrids/StellarCredChain.git
cd credchain
```

---

### 2. Smart Contract

```bash
cd contract/credchain-stellar

# Build for WASM
cargo build --target wasm32-unknown-unknown --release

# Run tests
cargo test
```

A successful test run looks like:

```
running 5 tests
test test_init_and_get_score ... ok
test test_add_score ... ok
test test_reduce_score ... ok
test test_score_floors_at_zero ... ok
test test_double_init_panics ... ok

test result: ok. 5 passed; 0 failed
```

---

### 3. Deploy to Testnet

```bash
# Configure testnet network
stellar network add testnet \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"

# Fund a test account
stellar keys generate --global deployer
stellar keys fund deployer --network testnet

# Deploy
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/credchain.wasm \
  --source deployer \
  --network testnet
```

Copy the returned contract ID — you'll need it for the frontend.

For full deployment steps, see [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md).

---

### 4. Frontend

```bash
cd frontend/credchain-ui

# Copy env and fill in your contract ID
cp .env.example .env

# Install dependencies
npm install

# Start dev server
npm run dev
```

Open `http://localhost:5173` to view the dashboard.

---

## 📡 API Reference

The CredChain contract exposes four public functions:

### `init_user(env, user: Address)`
Registers a wallet and sets its score to `0`. Can only be called once per address — panics on re-initialization.

### `add_score(env, caller: Address, user: Address, value: i128)`
Adds `value` reputation points to `user`. Caller must authenticate. `value` must be positive.

### `reduce_score(env, caller: Address, user: Address, value: i128)`
Subtracts `value` from `user`'s score. Score is floored at `0`. Caller must authenticate.

### `get_score(env, user: Address) → i128`
Returns the current reputation score for `user`. Read-only — no auth required.

Full SDK usage and TypeScript integration examples: [docs/API.md](docs/API.md)

---

## 🧪 Testing

```bash
# Smart contract unit tests
cd contract/credchain-stellar
cargo test

# Frontend type check
cd frontend/credchain-ui
npx tsc --noEmit
```

Test coverage includes:
- User initialization and idempotency
- Score addition and accumulation
- Score reduction and floor clamping
- Auth enforcement (double-init panic)

Full testing guide: [docs/TESTING.md](docs/TESTING.md)

---

## 🤝 Contributing

CredChain is actively looking for contributors as part of the **Stellar Community Drips Wave**.

We welcome:
- Smart contract improvements (weighted scoring, dispute logic, staking)
- Frontend features (score history, give-reputation UI)
- SDK development (TypeScript client library)
- Documentation improvements

Read [CONTRIBUTING.md](CONTRIBUTING.md) to get started.

---

## 📚 Documentation

| Document | Description |
|---|---|
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | System design, data flow, storage model |
| [docs/API.md](docs/API.md) | Full contract API and TypeScript SDK reference |
| [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) | Step-by-step testnet and mainnet deployment |
| [docs/TESTING.md](docs/TESTING.md) | Testing strategy, running tests, writing new ones |
| [docs/STRUCTURE.md](docs/STRUCTURE.md) | Folder and file organization guide |
| [docs/SECURITY.md](docs/SECURITY.md) | Security model and vulnerability disclosure policy |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to contribute, PR process, code standards |

---

## 🌊 Stellar Drips Wave

CredChain is participating in the **Stellar Community Drips Wave**. We're building open reputation infrastructure for the Stellar ecosystem and welcome developers of all levels to contribute.

- Browse open issues on GitHub
- Read [CONTRIBUTING.md](CONTRIBUTING.md) to get started
- Join the conversation in Discussions

---

## 🛡️ Security & Conduct

- Security vulnerabilities: see [docs/SECURITY.md](docs/SECURITY.md)
- Community standards: we follow the [Contributor Covenant](https://www.contributor-covenant.org/)

---

## 📄 License

CredChain is licensed under the **MIT License**. See [LICENSE](LICENSE) for details.
