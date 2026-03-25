🚀 NFT Minting Platform (Soroban on Stellar)
<img width="960" height="540" alt="image" src="https://github.com/user-attachments/assets/499f348c-3157-4ae1-8711-7ae0c08e48a0" />

## 📌 Project Description

The **NFT Minting Platform** is a smart contract built using **Soroban SDK on the Stellar blockchain**. It allows users to mint, store, and transfer NFTs (Non-Fungible Tokens) in a simple and decentralized way.

This project demonstrates how NFTs can be implemented on Stellar using Soroban smart contracts.
<img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/7faedae0-6681-44f7-b84a-fe1c59b5705c" />

---

## ⚙️ What it does

* Allows users to mint NFTs with unique token IDs
* Stores NFT ownership and metadata on-chain
* Enables transfer of NFTs between users
* Provides a way to retrieve all minted NFTs

---

## ✨ Features

* 🔹 Simple NFT minting mechanism
* 🔹 On-chain storage of NFT data
* 🔹 Ownership tracking
* 🔹 Transfer functionality
* 🔹 Lightweight and beginner-friendly implementation
* 🔹 Built using Soroban smart contracts (Rust)

---

## 🛠️ Tech Stack

* **Blockchain:** Stellar
* **Smart Contracts:** Soroban SDK
* **Language:** Rust

---

## 📜 Smart Contract Functions

### 1. `mint(to, token_id, metadata)`

Creates a new NFT and assigns it to a user.

### 2. `get_all()`

Returns all NFTs stored in the contract.

### 3. `transfer(from, to, token_id)`

Transfers ownership of an NFT from one user to another.

---

## 🌐 Deployed Smart Contract Link

👉 NFT Minting Platform: https://stellar.expert/explorer/testnet/contract/CDDKIPSOXBONOKIUFFADQOLLLS4ADRGKB2IH4E7O4DSPSXKOSTF6GQMS
```

---

## 🚧 Future Improvements

* Add NFT metadata URI (IPFS support)
* Add approval system (like ERC-721)
* Add marketplace (buy/sell NFTs)
* Add royalty mechanism for creators
* Pagination for large NFT collections

---

## 🧑‍💻 How to Run

1. Install Stellar CLI and Soroban tools
2. Build the contract:

   ```bash
   cargo build --target wasm32-unknown-unknown --release
   ```
3. Deploy to Stellar testnet:

   ```bash
   soroban contract deploy --wasm target/wasm32-unknown-unknown/release/nft_contract.wasm
   ```
4. Interact using CLI or frontend

---

## 📄 License

MIT License

---

## 💡 Author

Built for learning and demonstration of Soroban smart contracts on Stellar.



