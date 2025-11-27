// FILE: programs/dloom_vault/src/instructions/agent_swap.rs

use super::agent_base::*;  // Import the helper from the sibling module // <-- CORRECTED IMPORT
use anchor_lang::prelude::*;
use dloom_flow::cpi::{self, accounts::Swap};

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, AgentSwap<'info>>,
    amount_in: u64,
    min_amount_out: u64,
    a_to_b: bool,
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

    let (user_source_token_account, user_destination_token_account, source_vault, destination_vault) =
        if a_to_b {
            (
                ctx.accounts.agent_base.vault_token_a.to_account_info(),
                ctx.accounts.agent_base.vault_token_b.to_account_info(),
                ctx.accounts
                    .agent_base
                    .dloom_token_a_vault
                    .to_account_info(),
                ctx.accounts
                    .agent_base
                    .dloom_token_b_vault
                    .to_account_info(),
            )
        } else {
            (
                ctx.accounts.agent_base.vault_token_b.to_account_info(),
                ctx.accounts.agent_base.vault_token_a.to_account_info(),
                ctx.accounts
                    .agent_base
                    .dloom_token_b_vault
                    .to_account_info(),
                ctx.accounts
                    .agent_base
                    .dloom_token_a_vault
                    .to_account_info(),
            )
        };

    cpi::swap(
        CpiContext::new_with_signer(
            ctx.accounts.agent_base.dloom_program.to_account_info(),
            Swap {
                trader: vault.to_account_info(),
                pool: ctx.accounts.agent_base.dloom_pool.to_account_info(),
                token_a_mint: ctx.accounts.agent_base.token_a_mint.to_account_info(),
                token_b_mint: ctx.accounts.agent_base.token_b_mint.to_account_info(),
                user_source_token_account,
                user_destination_token_account,
                source_vault,
                destination_vault,
                token_a_program: ctx.accounts.agent_base.token_program.to_account_info(),
                token_b_program: ctx.accounts.agent_base.token_program.to_account_info(),
            },
            signer,
        )
        .with_remaining_accounts(ctx.remaining_accounts.to_vec()),
        amount_in,
        min_amount_out,
    )?;
    Ok(())
}

#[derive(Accounts)]
pub struct AgentSwap<'info> {
    pub agent_base: AgentBase<'info>,
}