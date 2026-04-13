# Project Structure

This document explains the folder and file organization of the CredChain repository.

---

## Top-Level Layout

```
/
├── contract/               # Soroban smart contract (Rust)
├── frontend/               # React + TypeScript UI
├── docs/                   # Project documentation
├── .gitignore              # Git ignore rules
├── CONTRIBUTING.md         # Contribution guidelines
├── LICENSE                 # MIT License
└── README.md               # Project overview
```

---

## Contract

```
contract/
└── credchain-stellar/                  # Soroban workspace root
    ├── Cargo.toml                      # Workspace manifest (shared dependencies)
    ├── Cargo.lock                      # Locked dependency versions
    └── contracts/
        └── credchain/                  # The reputation contract
            ├── Cargo.toml              # Contract package manifest
            ├── Makefile                # Build shortcuts
            └── src/
                ├── lib.rs              # Contract logic (entry point)
                └── test.rs             # Unit tests
```

### Key Files

**`contracts/credchain/src/lib.rs`**
The core contract. Defines the `CredChain` struct, the `DataKey` enum for storage keys, and all four public functions: `init_user`, `add_score`, `reduce_score`, `get_score`.

**`contracts/credchain/src/test.rs`**
Unit tests using the Soroban test environment. Each test gets a fresh isolated ledger.

**`Cargo.toml` (workspace root)**
Defines the workspace and pins the `soroban-sdk` version used by all contracts. Changing the SDK version here updates it everywhere.

**`Cargo.lock`**
Committed to the repo so all contributors and CI use identical dependency versions. Do not delete this file.

---

## Frontend

```
frontend/
└── credchain-ui/                   # Vite + React app
    ├── index.html                  # HTML entry point
    ├── vite.config.ts              # Vite configuration
    ├── tsconfig.json               # TypeScript configuration
    ├── package.json                # npm dependencies and scripts
    ├── .env.example                # Environment variable template
    └── src/
        ├── main.tsx                # React app entry point
        ├── App.tsx                 # Root component (wallet lookup UI)
        ├── credchain.ts            # Soroban RPC integration layer
        └── index.css               # Global styles
```

### Key Files

**`src/credchain.ts`**
The integration layer between the UI and the Soroban contract. Contains `getScore()` and will contain `addScore()`, `reduceScore()`, and `initUser()` as the frontend grows. This is the only file that imports `@stellar/stellar-sdk`.

**`src/App.tsx`**
The main UI component. Handles user input, calls `credchain.ts`, and renders the score. Keep this focused on UI logic — contract interaction belongs in `credchain.ts`.

**`.env.example`**
Template for environment variables. Copy to `.env` and fill in your deployed contract ID and network details. Never commit `.env` — it's in `.gitignore`.

---

## Docs

```
docs/
├── ARCHITECTURE.md     # System design, data flow, storage model
├── API.md              # Contract function reference + TypeScript examples
├── DEPLOYMENT.md       # Testnet and mainnet deployment walkthrough
├── TESTING.md          # Test strategy, running tests, writing new ones
├── STRUCTURE.md        # This file — folder and file organization
└── SECURITY.md         # Security model and vulnerability disclosure
```

---

## What Goes Where

| Type of change | File(s) to edit |
|---|---|
| Contract logic | `contract/credchain-stellar/contracts/credchain/src/lib.rs` |
| Contract tests | `contract/credchain-stellar/contracts/credchain/src/test.rs` |
| New contract dependency | `contract/credchain-stellar/Cargo.toml` (workspace) |
| Frontend UI | `frontend/credchain-ui/src/App.tsx` |
| Soroban RPC calls | `frontend/credchain-ui/src/credchain.ts` |
| Frontend dependency | `frontend/credchain-ui/package.json` |
| Network config | `frontend/credchain-ui/.env` (local only, not committed) |
| Documentation | `docs/*.md` |
| Contribution process | `CONTRIBUTING.md` |

---

## Naming Conventions

| Context | Convention | Example |
|---|---|---|
| Rust functions | `snake_case` | `add_score`, `init_user` |
| Rust types | `PascalCase` | `CredChain`, `DataKey` |
| TypeScript functions | `camelCase` | `getScore`, `addScore` |
| TypeScript components | `PascalCase` | `App`, `ScoreCard` |
| Environment variables | `SCREAMING_SNAKE_CASE` with `VITE_` prefix | `VITE_CONTRACT_ID` |
| Files | `kebab-case` for config, `PascalCase` for components | `vite.config.ts`, `App.tsx` |
