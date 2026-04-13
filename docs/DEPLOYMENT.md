# Deployment Guide

This guide walks through deploying CredChain to the Stellar testnet and mainnet.

---

## Prerequisites

Make sure you have the following installed before proceeding:

```bash
# Rust and WASM target
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Stellar CLI
cargo install --locked stellar-cli

# Verify
stellar --version
```

---

## Testnet Deployment

### Step 1 — Configure the Testnet Network

```bash
stellar network add testnet \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"
```

Verify it was added:

```bash
stellar network ls
```

---

### Step 2 — Create and Fund a Deployer Account

```bash
# Generate a new keypair
stellar keys generate --global deployer

# Fund it via Friendbot (testnet only — free test XLM)
stellar keys fund deployer --network testnet
```

Check the balance:

```bash
stellar keys address deployer
# Copy the address, then check on: https://stellar.expert/explorer/testnet
```

---

### Step 3 — Build the Contract

```bash
cd contract/credchain-stellar

cargo build --target wasm32-unknown-unknown --release
```

The compiled WASM artifact will be at:

```
target/wasm32-unknown-unknown/release/credchain.wasm
```

---

### Step 4 — Deploy

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/credchain.wasm \
  --source deployer \
  --network testnet
```

The CLI will return a **Contract ID** that looks like:

```
CXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
```

Save this — you'll need it for the frontend and for invoking the contract.

---

### Step 5 — Verify Deployment

Invoke `get_score` on a test address to confirm the contract is live:

```bash
stellar contract invoke \
  --id <YOUR_CONTRACT_ID> \
  --source deployer \
  --network testnet \
  -- get_score \
  --user <ANY_STELLAR_ADDRESS>
```

Expected output: `0`

---

### Step 6 — Initialize a Test User

```bash
stellar contract invoke \
  --id <YOUR_CONTRACT_ID> \
  --source deployer \
  --network testnet \
  -- init_user \
  --user <YOUR_DEPLOYER_ADDRESS>
```

---

### Step 7 — Add a Score

```bash
stellar contract invoke \
  --id <YOUR_CONTRACT_ID> \
  --source deployer \
  --network testnet \
  -- add_score \
  --caller <YOUR_DEPLOYER_ADDRESS> \
  --user <YOUR_DEPLOYER_ADDRESS> \
  --value 10
```

Then verify:

```bash
stellar contract invoke \
  --id <YOUR_CONTRACT_ID> \
  --source deployer \
  --network testnet \
  -- get_score \
  --user <YOUR_DEPLOYER_ADDRESS>
```

Expected output: `10`

---

## Frontend Configuration

Once the contract is deployed, configure the frontend:

```bash
cd frontend/credchain-ui
cp .env.example .env
```

Edit `.env`:

```env
VITE_CONTRACT_ID=CXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
VITE_RPC_URL=https://soroban-testnet.stellar.org
VITE_NETWORK_PASSPHRASE=Test SDF Network ; September 2015
```

Start the dev server:

```bash
npm install
npm run dev
```

---

## Mainnet Deployment

> ⚠️ Mainnet deployment involves real XLM. Double-check everything before proceeding.

### Differences from Testnet

| Setting | Testnet | Mainnet |
|---|---|---|
| RPC URL | `https://soroban-testnet.stellar.org` | `https://mainnet.sorobanrpc.com` |
| Network Passphrase | `Test SDF Network ; September 2015` | `Public Global Stellar Network ; September 2015` |
| Funding | Friendbot (free) | Real XLM required |
| Explorer | `stellar.expert/explorer/testnet` | `stellar.expert/explorer/public` |

### Step 1 — Add Mainnet Network

```bash
stellar network add mainnet \
  --rpc-url https://mainnet.sorobanrpc.com \
  --network-passphrase "Public Global Stellar Network ; September 2015"
```

### Step 2 — Fund Your Deployer

Transfer at least **10 XLM** to your deployer address to cover deployment fees and ledger rent.

### Step 3 — Deploy

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/credchain.wasm \
  --source deployer \
  --network mainnet
```

### Step 4 — Update Frontend `.env`

```env
VITE_CONTRACT_ID=<MAINNET_CONTRACT_ID>
VITE_RPC_URL=https://mainnet.sorobanrpc.com
VITE_NETWORK_PASSPHRASE=Public Global Stellar Network ; September 2015
```

---

## Re-deploying / Upgrading

Soroban contracts are immutable once deployed. To upgrade:

1. Deploy a new contract instance (new Contract ID)
2. Update the frontend `.env` with the new Contract ID
3. Migrate any existing user data if needed (via a migration script that reads old contract state and writes to new)

---

## Troubleshooting

**`Error: account not found`**
The deployer account doesn't exist on the network yet. Fund it first.

**`Error: insufficient balance`**
Not enough XLM to cover fees. Add more XLM to the deployer account.

**`Error: contract already exists`**
The WASM hash is already uploaded. Use `--ignore-checks` or deploy with a modified contract.

**`simulation failed`**
Usually means a bad argument type. Double-check address formats and value types.
