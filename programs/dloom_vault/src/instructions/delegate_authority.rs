// FILE: programs/dloom_vault/src/instructions/delegate_authority.rs

use crate::{errors::VaultError, state::Vault, events::AuthorityDelegated};
use anchor_lang::prelude::*;

pub fn handle_delegate_authority(ctx: Context<DelegateAuthority>, agent_key: Pubkey) -> Result<()> {
    ctx.accounts.vault.agent_pubkey = agent_key;
    ctx.accounts.vault.is_delegated = true;

    emit!(AuthorityDelegated {
        user: ctx.accounts.user.key(),
        vault: ctx.accounts.vault.key(),
        agent: agent_key,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct DelegateAuthority<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut, has_one = user @ VaultError::NotAuthorized)]
    pub vault: Account<'info, Vault>,
}