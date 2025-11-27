// FILE: programs/dloom_vault/src/events.rs

use anchor_lang::prelude::*;

#[event]
pub struct VaultInitialized {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub recovery_wallet: Option<Pubkey>,
}

#[event]
pub struct TokensDeposited {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub mint: Pubkey,
    pub amount: u64,
}

#[event]
pub struct TokensWithdrawn {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub mint: Pubkey,
    pub amount: u64,
}

#[event]
pub struct AuthorityDelegated {
    pub user: Pubkey,
    pub vault: Pubkey,
    pub agent: Pubkey,
}

#[event]
pub struct AuthorityRevoked {
    pub user: Pubkey,
    pub vault: Pubkey,
}

#[event]
pub struct VaultsTransferred {
    pub from_vault: Pubkey,
    pub to_vault: Pubkey,
    pub mint: Pubkey,
    pub amount: u64,
}