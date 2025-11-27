// FILE: programs/dloom_vault/src/instructions/agent_burn_empty_position.rs

use super::agent_base::require_agent_authorized;
use crate::{errors::VaultError, state::Vault};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
use dloom_flow::{
    cpi::{self, accounts::BurnEmptyPosition},
    program::DloomFlow,
    state::Position as DloomPosition,
};

pub fn handler(ctx: Context<AgentBurnEmptyPosition>) -> Result<()> {
    require_agent_authorized(&ctx.accounts.vault, &ctx.accounts.agent)?;

    let seeds = &[
        b"vault".as_ref(),
        ctx.accounts.vault.user.as_ref(),
        &[ctx.accounts.vault.bump],
    ];
    let signer = &[&seeds[..]];

    cpi::burn_empty_position(CpiContext::new_with_signer(
        ctx.accounts.dloom_program.to_account_info(),
        BurnEmptyPosition {
            owner: ctx.accounts.vault.to_account_info(),
            position: ctx.accounts.position.to_account_info(),
            position_mint: ctx.accounts.position_mint.to_account_info(),
            user_position_nft_account: ctx.accounts.position_token_account.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
        },
        signer,
    ))?;

    Ok(())
}

#[derive(Accounts)]
pub struct AgentBurnEmptyPosition<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(mut, has_one = user @ VaultError::NotAuthorized)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    /// CHECK: This is the user's wallet, the destination for closing the position account.
    pub user: AccountInfo<'info>,
    pub dloom_program: Program<'info, DloomFlow>,
    #[account(
        mut,
        constraint = position.owner == vault.key() @ VaultError::NotAuthorized,
        close = user
    )]
    pub position: Account<'info, DloomPosition>,
    #[account(mut)]
    pub position_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub position_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}