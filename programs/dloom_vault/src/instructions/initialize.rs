// FILE: programs/dloom_vault/src/instructions/initialize.rs

use crate::{events::VaultInitialized, state::Vault};
use anchor_lang::prelude::*;

pub fn handle_initialize(ctx: Context<Initialize>, recovery_wallet: Option<Pubkey>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.user = ctx.accounts.user.key();
    vault.agent_pubkey = Pubkey::default();
    vault.is_delegated = false;
    vault.recovery_wallet = recovery_wallet;
    vault.bump = ctx.bumps.vault;

    emit!(VaultInitialized {
        user: ctx.accounts.user.key(),
        vault: vault.key(),
        recovery_wallet,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer = user,
        // 8 (disc) + 32 (user) + 32 (agent) + 1 (is_delegated) + 33 (Option<Pubkey>) + 1 (bump)
        space = 8 + 32 + 32 + 1 + 33 + 1,
        seeds = [b"vault", user.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}