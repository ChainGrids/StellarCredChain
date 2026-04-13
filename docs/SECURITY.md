# Security Policy

CredChain is reputation infrastructure — the integrity of the data it stores directly affects how people are trusted across the Web3 ecosystem. Security is not an afterthought here.

---

## Supported Versions

| Version | Supported |
|---|---|
| `main` branch (testnet) | ✅ Active |
| Older branches | ❌ Not supported |

CredChain is currently in testnet phase. There is no mainnet deployment yet. All security reports are still taken seriously and will be addressed before any mainnet launch.

---

## Reporting a Vulnerability

**Please do not open a public GitHub issue for security vulnerabilities.**

If you discover a security issue, report it privately:

1. Email: `[your-security-email@domain.com]`
2. Subject line: `[CredChain Security] <brief description>`
3. Include:
   - A clear description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Any suggested fix (optional but appreciated)

You will receive an acknowledgment within **48 hours** and a full response within **7 days**.

We will credit you in the release notes unless you prefer to remain anonymous.

---

## Security Model

### What CredChain Protects

- **Score integrity** — scores can only be modified by authenticated callers
- **Initialization idempotency** — a wallet's reputation record can only be created once
- **Score floor** — scores cannot go negative, preventing reputation debt attacks
- **No admin backdoor** — there is no privileged owner key that can arbitrarily set scores

### What CredChain Does Not Currently Protect Against

These are known limitations in the current MVP. They are documented here transparently:

| Limitation | Description | Planned Mitigation |
|---|---|---|
| **Sybil attacks** | A bad actor can create many wallets and use them to boost each other's scores | Staking requirement or proof-of-interaction |
| **Collusion** | Two parties can mutually inflate each other's scores | Weighted scoring based on the caller's own reputation |
| **No caller reputation check** | Any authenticated wallet can give any score to any other wallet | Restrict `add_score` to verified dApp contracts only |
| **No dispute arbitration** | `reduce_score` is unilateral — no multi-party review | Dispute resolution contract |

---

## Contract Security Properties

### Authentication

`add_score` and `reduce_score` both call `caller.require_auth()`. This is enforced by the Soroban runtime — if the transaction is not signed by `caller`, the entire transaction is rejected before any state changes occur. There is no way to bypass this at the contract level.

### Memory Safety

The contract is written in Rust. Rust's ownership model eliminates:
- Buffer overflows
- Use-after-free vulnerabilities
- Null pointer dereferences
- Data races

### No Floating Point

All score values are `i128` integers. There is no floating-point arithmetic, which eliminates rounding errors and precision-based exploits.

### Overflow Protection

Rust's default integer arithmetic panics on overflow in debug mode. In release mode, Soroban contracts are compiled with `overflow-checks = true` (set in `Cargo.toml`), so integer overflow will panic rather than silently wrap.

### Sandboxed Execution

Soroban contracts run in a WASM sandbox. The contract has no access to:
- The host filesystem
- Network calls
- Other contracts (unless explicitly invoked)
- Arbitrary memory outside its own WASM linear memory

### Determinism

Soroban execution is fully deterministic. Given the same inputs and ledger state, every validator produces the same result. There are no random values, timestamps, or external data sources that could be manipulated.

---

## Dependency Security

The contract depends on `soroban-sdk`. This is the official SDK maintained by the Stellar Development Foundation. We pin the SDK version in `Cargo.toml` and commit `Cargo.lock` to ensure reproducible builds.

To audit dependencies:

```bash
cargo audit
```

Install `cargo-audit` if needed:

```bash
cargo install cargo-audit
```

---

## Frontend Security

- All network configuration is injected via environment variables — no hardcoded secrets
- `.env` is in `.gitignore` — never committed
- The frontend performs read-only RPC calls by default — no private keys are handled in the UI
- Write operations (future) will use Freighter wallet — private keys never leave the browser extension

---

## Responsible Disclosure

We follow a **coordinated disclosure** model:

1. Reporter submits vulnerability privately
2. We confirm and assess within 48 hours
3. We develop and test a fix
4. We deploy the fix
5. We publish a security advisory
6. We credit the reporter (with permission)

We ask that reporters give us a reasonable window (typically 90 days) to address issues before public disclosure.
