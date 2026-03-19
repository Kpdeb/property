# 🏠 Property Registry — Soroban Smart Contract

> A decentralised property ownership registry built on the **Stellar** blockchain using **Soroban** smart contracts.

---

## 📋 Project Description

**Property Registry** is a trustless, on-chain system for registering, transferring, and managing real estate ownership records. Instead of relying on centralised government databases or paper-based title deeds, every property record lives transparently on the Stellar blockchain — immutable, auditable, and accessible to anyone.

This project demonstrates how Soroban smart contracts can replace legacy land-registry infrastructure with a permissionless, low-cost alternative that settles in seconds.

---

## ⚙️ What It Does

| Action | Who | Description |
|---|---|---|
| `initialize` | Deployer | Bootstrap the registry and assign an admin |
| `register_property` | Any wallet | Create a new property record on-chain |
| `transfer_property` | Current owner | Transfer ownership to a new address |
| `update_valuation` | Owner | Update the assessed property value |
| `flag_dispute` | Admin | Mark a property as disputed |
| `resolve_dispute` | Admin | Clear a dispute and restore Active status |
| `get_property` | Anyone | Fetch full property details by ID |
| `get_properties_by_owner` | Anyone | List all property IDs for an address |
| `get_total_properties` | Anyone | Count of all registered properties |

---

## ✨ Features

- **On-Chain Ownership Records** — Property data (location, size, valuation, owner) is stored persistently in Soroban's ledger storage.
- **Owner-Indexed Lookups** — Instantly query all properties belonging to any wallet address.
- **Ownership Transfer** — Atomic, auth-gated transfers with automatic index updates for both sender and receiver.
- **Dispute Management** — Admin can flag and resolve property disputes without altering ownership history.
- **Valuation Updates** — Owners can update property valuations to reflect market changes.
- **Status Lifecycle** — Every property moves through clear states: `Active → Transferred / Disputed → Active`.
- **Auth-Gated Actions** — All mutating calls use `require_auth()`, ensuring only authorised parties can act.
- **Full Test Suite** — Unit tests covering registration, transfer, and dispute flows using Soroban's `testutils`.

---

## 🗂️ Project Structure

```
property-registry/
├── src/
│   └── lib.rs          # Contract logic, types & tests
├── Cargo.toml          # Dependencies & build profiles
└── README.md
```

---

## 🚀 Getting Started

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target
rustup target add wasm32v1-none

# Install Stellar CLI
cargo install --locked stellar-cli --features opt
```

### Build

```bash
stellar contract build
```

### Test

```bash
cargo test
```

### Deploy to Testnet

```bash
# Fund a test account
stellar keys generate alice --network testnet --fund

# Deploy
stellar contract deploy \
  --wasm target/wasm32v1-none/release/property_registry.wasm \
  --source-account alice \
  --network testnet \
  --alias property_registry
```

### Invoke

```bash
# Initialize
stellar contract invoke --id <CONTRACT_ID> --source alice --network testnet \
  -- initialize --admin <ADMIN_ADDRESS>

# Register a property
stellar contract invoke --id <CONTRACT_ID> --source alice --network testnet \
  -- register_property \
  --owner <OWNER_ADDRESS> \
  --location "123 Main St, Nairobi" \
  --size_sqm 200 \
  --valuation 5000000

# Transfer ownership
stellar contract invoke --id <CONTRACT_ID> --source alice --network testnet \
  -- transfer_property --property_id 1 --new_owner <BUYER_ADDRESS>

# Query a property
stellar contract invoke --id <CONTRACT_ID> --source alice --network testnet \
  -- get_property --property_id 1
```

---

## 📦 Data Model

```rust
pub struct Property {
    pub id: u64,
    pub owner: Address,
    pub location: String,
    pub size_sqm: u64,
    pub valuation: i128,          // in stroops
    pub status: PropertyStatus,   // Active | Transferred | Disputed
    pub registered_at: u64,       // ledger timestamp
}
```

---

## 🔗 Deployed Smart Contract

| Network | Contract ID |
🔗 https://stellar.expert/explorer/testnet/tx/ffa5197e0a54c7d5abbdbd8dc28b09e81c14729b83a86733b6192b2f1ff3ca11
🔗 https://lab.stellar.org/r/testnet/contract/CCYTZGTMS4I5BJA7WBNQVBWJRMKQZ3SB6NTWFAWFUM4CQDILCGARZSSX
| Testnet | [`XXX`](https://stellar.expert/explorer/testnet/contract/XXX) |
| Mainnet | *Coming soon* |

> Replace `XXX` with your deployed contract ID after running `stellar contract deploy`.

---

## 🛠️ Tech Stack

| Tool | Purpose |
|---|---|
| [Soroban SDK](https://docs.rs/soroban-sdk) | Smart contract framework |
| [Stellar CLI](https://github.com/stellar/stellar-cli) | Build, deploy & invoke |
| Rust (`wasm32v1-none`) | Contract language & compilation target |
| [Stellar Expert](https://stellar.expert) | Block explorer |

---

## 📄 License

<img width="1918" height="597" alt="image" src="https://github.com/user-attachments/assets/9644a884-2263-43c8-a481-d687f703c155" />


MIT © 2025
