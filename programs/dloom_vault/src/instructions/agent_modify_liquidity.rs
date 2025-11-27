// FILE: programs/dloom_vault/src/instructions/agent_modify_liquidity.rs

use super::agent_base::*;  // Import the helper from the sibling module // <-- CORRECTED IMPORT
use anchor_lang::prelude::*;
use dloom_flow::{cpi::{self, accounts::ModifyLiquidity}, state::Position as DloomPosition};

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, AgentModifyLiquidity<'info>>,
    min_surplus_a_out: u64,
    min_surplus_b_out: u64,
) -> Result<()> {
    let vault = &ctx.accounts.agent_base.vault;
    let agent: &Signer<'info> = &ctx.accounts.agent_base.agent;

    require_agent_authorized(vault, agent)?;

    let seeds = &[
        b"vault".as_ref(),
        vault.user.as_ref(),
        &[vault.bump],
    ];
    let signer = &[&seeds[..]];

    cpi::modify_liquidity(
        CpiContext::new_with_signer(
            ctx.accounts.agent_base.dloom_program.to_account_info(),
            ModifyLiquidity {
                owner: vault.to_account_info(),
                pool: ctx.accounts.agent_base.dloom_pool.to_account_info(),
                old_position: ctx.accounts.old_position.to_account_info(),
                new_position: ctx.accounts.new_position.to_account_info(),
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
        min_surplus_a_out,
        min_surplus_b_out,
    )?;

    Ok(())
}

#[derive(Accounts)]
pub struct AgentModifyLiquidity<'info> {
    pub agent_base: AgentBase<'info>,
    #[account(
        mut,
        constraint = old_position.owner == agent_base.vault.key()
    )]
    pub old_position: Account<'info, DloomPosition>,
    #[account(
        mut,
        constraint = new_position.owner == agent_base.vault.key()
    )]
    pub new_position: Account<'info, DloomPosition>,
}