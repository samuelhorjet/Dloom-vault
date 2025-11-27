// FILE: programs/dloom_vault/src/state.rs

use anchor_lang::prelude::*;

#[account]
pub struct Vault {
    pub user: Pubkey,
    pub agent_pubkey: Pubkey,
    pub is_delegated: bool,
    pub recovery_wallet: Option<Pubkey>,
    pub bump: u8,
}