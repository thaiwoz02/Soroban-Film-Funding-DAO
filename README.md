# Soroban Film Funding DAO

A decentralized platform built on the Soroban (Stellar) smart contract ecosystem that enables communities to collectively fund, govern, and benefit from film and media projects.

## Project Structure

```
Soroban-Film-Funding-DAO/
├── contracts/          # Rust/Soroban smart contracts
│   ├── dao/            # DAO governance contract
│   ├── funding/        # Crowdfunding & escrow contract
│   └── revenue/        # Revenue sharing contract
├── frontend/           # Next.js UI & marketplace
├── backend/            # Node.js/Express API
└── docs/               # Documentation
```

## Technology Stack

- **Smart Contracts**: Rust (Soroban SDK)
- **Frontend**: Next.js
- **Backend**: Node.js / Express
- **Blockchain**: Soroban (Stellar ecosystem)
- **Storage**: IPFS (media assets)

## Getting Started

### Prerequisites

- Rust + `cargo` with `wasm32-unknown-unknown` target
- Soroban CLI
- Node.js >= 18
- npm or yarn

### Smart Contracts

```bash
cd contracts/dao
cargo build --target wasm32-unknown-unknown --release

cd ../funding
cargo build --target wasm32-unknown-unknown --release

cd ../revenue
cargo build --target wasm32-unknown-unknown --release
```

### Frontend

```bash
cd frontend
npm install
npm run dev
```

### Backend

```bash
cd backend
npm install
npm run dev
```

## Implementation Phases

- **Phase 1**: Core DAO governance + crowdfunding contracts
- **Phase 2**: Marketplace UI + user dashboards
- **Phase 3**: Revenue distribution + advanced voting
- **Phase 4**: Ecosystem growth + streaming integrations

## License

MIT
