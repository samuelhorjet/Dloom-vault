// FILE: programs/dloom_vault/src/lib.rs

use anchor_lang::prelude::*;
pub mod errors;
pub mod instructions;
pub mod state;
pub mod events; // <-- Add this line
// We now only use the structs from the instructions module
use instructions::*;

declare_id!("G5GgAeAQnm4aPmd1S1sX4uvgp4M2VE8fNw7P7P1J3rQd"); // Keep your Program ID

#[program]
pub mod dloom_vault {
    use super::*;

    // --- USER-FACING INSTRUCTIONS ---
    pub fn initialize(ctx: Context<Initialize>, recovery_wallet: Option<Pubkey>) -> Result<()> {
        instructions::initialize::handle_initialize(ctx, recovery_wallet)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handle_deposit(ctx, amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::withdraw::handle_withdraw(ctx, amount)
    }

    // --- ADD THIS INSTRUCTION BACK ---
    pub fn transfer_between_vaults(ctx: Context<TransferBetweenVaults>, amount: u64) -> Result<()> {
        instructions::transfer_between_vaults::handle_transfer_between_vaults(ctx, amount)
    }

    pub fn delegate_authority(ctx: Context<DelegateAuthority>, agent_key: Pubkey) -> Result<()> {
        instructions::delegate_authority::handle_delegate_authority(ctx, agent_key)
    }

    pub fn revoke_authority(ctx: Context<RevokeAuthority>) -> Result<()> {
        instructions::revoke_authority::handle_revoke_authority(ctx)
    }
}