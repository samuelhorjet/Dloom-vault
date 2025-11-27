// FILE: programs/dloom_vault/src/instructions/agent_add_liquidity_to_existing_position.rs

use super::agent_base::*;// Import the helper from the sibling module// <-- CORRECTED IMPORT
use anchor_lang::prelude::*;
use dloom_flow::{cpi::{self, accounts::AddLiquidity}, state::Position as DloomPosition};

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, AgentAddLiquidityToExistingPosition<'info>>,
    start_bin_id: i32,
    liquidity_per_bin: u128,
) -> Result<()> {
    let vault = &ctx.accounts.agent_base.vault;
    let agent = &ctx.accounts.agent_base.agent;

    require_agent_authorized(vault, agent)?;

    let seeds = &[
        b"vault".as_ref(),
        vault.user.as_ref(),
        &[vault.bump],
    ];
    let signer = &[&seeds[..]];

    cpi::add_liquidity(
        CpiContext::new_with_signer(
            ctx.accounts.agent_base.dloom_program.to_account_info(),
            AddLiquidity {
                pool: ctx.accounts.agent_base.dloom_pool.to_account_info(),
                position: ctx.accounts.position.to_account_info(),
                owner: vault.to_account_info(),
                token_a_mint: ctx.accounts.agent_base.token_a_mint.to_account_info(),
                token_b_mint: ctx.accounts.agent_base.token_b_mint.to_account_info(),
                user_token_a_account: ctx.accounts.agent_base.vault_token_a.to_account_info(),
                user_token_b_account: ctx.accounts.agent_base.vault_token_b.to_account_info(),
                token_a_vault: ctx.accounts.agent_base.dloom_token_a_vault.to_account_info(),
                token_b_vault: ctx.accounts.agent_base.dloom_token_b_vault.to_account_info(),
                token_a_program: ctx.accounts.agent_base.token_program.to_account_info(),
                token_b_program: ctx.accounts.agent_base.token_program.to_account_info(),
            },
            signer,
        )
        .with_remaining_accounts(ctx.remaining_accounts.to_vec()),
        start_bin_id,
        liquidity_per_bin,
    )?;

    Ok(())
}

#[derive(Accounts)]
pub struct AgentAddLiquidityToExistingPosition<'info> {
    pub agent_base: AgentBase<'info>,
    #[account(
        mut,
        constraint = position.owner == agent_base.vault.key()
    )]
    pub position: Account<'info, DloomPosition>,
} // <-- REMOVED THE EXTRA 'a' and '}' FROM AFTER THIS LINE