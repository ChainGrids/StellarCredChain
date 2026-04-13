# Contributing to CredChain

First off — thank you for considering a contribution to CredChain. This project is open-source reputation infrastructure for the Stellar ecosystem, and every contribution matters, whether it's a bug fix, a new feature, or an improvement to the docs.

CredChain is participating in the **Stellar Community Drips Wave**, so this is a great time to get involved.

---

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Ways to Contribute](#ways-to-contribute)
- [Getting Started](#getting-started)
- [Development Workflow](#development-workflow)
- [Pull Request Process](#pull-request-process)
- [Code Standards](#code-standards)
- [Commit Message Format](#commit-message-format)
- [Good First Issues](#good-first-issues)

---

## Code of Conduct

This project follows the [Contributor Covenant](https://www.contributor-covenant.org/version/2/1/code_of_conduct/). By participating, you agree to uphold a welcoming and respectful environment for everyone.

---

## Ways to Contribute

You don't have to write code to contribute. Here's what we need:

**Smart Contract**
- Weighted scoring system (score value depends on the caller's own reputation)
- Staking mechanism to prevent spam
- Dispute resolution logic (multi-party review before reducing a score)
- Score decay for inactive wallets
- Batch operations (init/score multiple users in one transaction)

**Frontend**
- Give Reputation UI (form to call `add_score` / `reduce_score` with Freighter)
- Score history view (parse on-chain events into a timeline)
- Wallet connect flow (Freighter integration)
- Responsive design improvements

**SDK / Tooling**
- TypeScript SDK package (`@credchain/sdk`) wrapping the contract calls
- CLI tool for contract interaction
- Event indexer script

**Documentation**
- Tutorials and guides
- Code comments and inline docs
- Translation

**Testing**
- Additional unit tests for edge cases
- Integration tests against testnet

---

## Getting Started

### 1. Fork and Clone

```bash
# Fork the repo on GitHub, then:
git clone https://github.com/ChainGrids/StellarCredChain.git
cd credchain
```

### 2. Set Up the Contract

```bash
# Install Rust if needed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install --locked stellar-cli

# Build and test
cd contract/credchain-stellar
cargo build --target wasm32-unknown-unknown --release
cargo test
```

### 3. Set Up the Frontend

```bash
cd frontend/credchain-ui
cp .env.example .env
# Fill in VITE_CONTRACT_ID with a testnet deployment

npm install
npm run dev
```

See [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) for deploying your own testnet instance.

---

## Development Workflow

### Branching

Branch off `main` for all contributions:

```bash
git checkout -b feat/weighted-scoring
# or
git checkout -b fix/score-floor-edge-case
# or
git checkout -b docs/improve-api-reference
```

Branch naming convention:

| Prefix | Use for |
|---|---|
| `feat/` | New features |
| `fix/` | Bug fixes |
| `docs/` | Documentation only |
| `test/` | Tests only |
| `refactor/` | Code cleanup with no behavior change |
| `chore/` | Dependency updates, config changes |

### Making Changes

- Keep changes focused. One PR = one concern.
- Write or update tests for any contract logic changes.
- Update relevant documentation if your change affects behavior or the API.
- Run `cargo test` before pushing.

---

## Pull Request Process

1. **Open an issue first** for significant changes — discuss the approach before writing code.
2. **Push your branch** and open a PR against `main`.
3. **Fill in the PR template** — describe what changed and why.
4. **Ensure tests pass** — `cargo test` must be green.
5. **Request a review** — tag a maintainer.
6. **Address feedback** — push additional commits to the same branch.
7. **Squash and merge** — maintainers will squash commits on merge.

### PR Checklist

Before submitting, confirm:

- [ ] `cargo test` passes
- [ ] No new compiler warnings introduced
- [ ] New functions have doc comments (`///`)
- [ ] `.env` or secrets are not committed
- [ ] `Cargo.lock` is committed if dependencies changed
- [ ] Relevant docs updated

---

## Code Standards

### Rust (Contract)

- Follow standard Rust idioms — `cargo clippy` should pass without warnings
- All public functions must have a `///` doc comment explaining what they do, their parameters, and any panics
- Use `assert!` with a descriptive message for input validation
- Prefer explicit error messages over generic panics
- Storage keys must go through the `DataKey` enum — no raw string keys

Example of good doc comment:

```rust
/// Adds reputation points to a user's score.
///
/// # Arguments
/// * `caller` - The address submitting the action. Must sign the transaction.
/// * `user` - The wallet receiving the points.
/// * `value` - Points to add. Must be greater than 0.
///
/// # Panics
/// Panics if `value` is 0 or negative.
pub fn add_score(env: Env, caller: Address, user: Address, value: i128) {
```

### TypeScript (Frontend)

- All functions must have TypeScript types — no `any`
- Async functions must handle errors with try/catch
- Contract interaction belongs in `credchain.ts`, not in components
- Components should be functional with hooks — no class components

### General

- No commented-out code in PRs
- No `console.log` left in production code
- Keep functions small and focused

---

## Commit Message Format

We use [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <short description>

[optional body]

[optional footer]
```

**Types:** `feat`, `fix`, `docs`, `test`, `refactor`, `chore`

**Examples:**

```
feat(contract): add weighted scoring based on caller reputation
fix(contract): clamp reduce_score to floor at zero
docs(api): add TypeScript examples for add_score
test(contract): add auth enforcement test for reduce_score
```

---

## Good First Issues

New to the project? Look for issues tagged `good first issue` on GitHub. Some ideas to get started:

- Add `get_score` test for an uninitialized address (should return `0`)
- Add TypeScript type definitions for contract return values
- Improve error messages in the frontend when RPC calls fail
- Add a loading skeleton to the score display in `App.tsx`
- Write a `reduce_score` TypeScript example in `docs/API.md`

---

## Questions?

Open a GitHub Discussion or drop a comment on any issue. We're happy to help you get oriented.
