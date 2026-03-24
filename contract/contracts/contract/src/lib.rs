#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol, Vec};

#[contracttype]
#[derive(Clone)]
pub struct NFT {
    pub owner: Address,
    pub token_id: u64,
    pub metadata: Symbol,
}

#[contract]
pub struct NFTContract;

#[contractimpl]
impl NFTContract {
    // Mint a new NFT
    pub fn mint(env: Env, to: Address, token_id: u64, metadata: Symbol) {
        let key = Symbol::new(&env, "NFT");
        let mut nfts: Vec<NFT> = env.storage().instance().get(&key).unwrap_or(Vec::new(&env));

        let nft = NFT {
            owner: to.clone(),
            token_id,
            metadata,
        };

        nfts.push_back(nft);
        env.storage().instance().set(&key, &nfts);
    }

    // Get all NFTs
    pub fn get_all(env: Env) -> Vec<NFT> {
        let key = Symbol::new(&env, "NFT");
        env.storage().instance().get(&key).unwrap_or(Vec::new(&env))
    }

    // Transfer NFT ownership
    pub fn transfer(env: Env, from: Address, to: Address, token_id: u64) {
        let key = Symbol::new(&env, "NFT");
        let mut nfts: Vec<NFT> = env.storage().instance().get(&key).unwrap();

        for i in 0..nfts.len() {
            let mut nft = nfts.get(i).unwrap();
            if nft.token_id == token_id && nft.owner == from {
                nft.owner = to.clone();
                nfts.set(i, nft);
                break;
            }
        }

        env.storage().instance().set(&key, &nfts);
    }
}