// FILE: programs/dloom_vault/src/instructions/revoke_authority.rs

use crate::{errors::VaultError, state::Vault, events::AuthorityRevoked};
use anchor_lang::prelude::*;

pub fn handle_revoke_authority(ctx: Context<RevokeAuthority>) -> Result<()> {
    ctx.accounts.vault.agent_pubkey = Pubkey::default();
    ctx.accounts.vault.is_delegated = false;

    emit!(AuthorityRevoked {
        user: ctx.accounts.user.key(),
        vault: ctx.accounts.vault.key(),
    });

    Ok(())
}

#[derive(Accounts)]
pub struct RevokeAuthority<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut, has_one = user @ VaultError::NotAuthorized)]
    pub vault: Account<'info, Vault>,
}