# Fatura Tip Jar

## Project Description

Fatura is a Soroban smart contract project for Stellar that implements a simple on-chain "Tip Jar" page. It stores static donation page content and a QR code URI in contract storage, while tracking total tip amounts.

## What it does

- Stores page metadata for a static donation/Tip Jar page.
- Keeps a QR code URI that can be used by a frontend or wallet scanner.
- Accepts on-chain tip updates to increment the total tip amount.
- Provides read-only access to the title, description, QR URI, and accumulated tip total.

## Features

- `init_page`: initialize the Tip Jar page with title, description, and QR code URI.
- `get_title`: read the stored page title.
- `get_description`: read the stored page description.
- `get_qr_uri`: read the stored QR code URI.
- `tip`: add a tip amount and update the total.
- `total_tips`: read the accumulated tip total.
- Basic unit tests verify initialization, metadata retrieval, and tip accumulation.

## Deployed Smart Contract Link

Deployed Smart Contract Link: XXX

## Repository Structure

```text
.
├── Cargo.toml
├── README.md
└── contracts
    ├── hello-world
    │   ├── Cargo.toml
    │   └── src
    │       ├── lib.rs
    │       └── test.rs
    └── tip-jar
        ├── Cargo.toml
        └── src
            ├── lib.rs
            └── test.rs
```

## Getting Started

1. Install the Soroban CLI and Rust toolchain.
2. Build the contract from the repository root:

   ```bash
   cargo build --release --manifest-path contracts/tip-jar/Cargo.toml
   ```

3. Run tests:

   ```bash
   cargo test --manifest-path contracts/tip-jar/Cargo.toml
   ```

4. Deploy using the Soroban CLI or your preferred Stellar deployment flow.
