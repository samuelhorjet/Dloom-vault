// FILE: programs/dloom_vault/src/instructions/agent_open_position_and_add_liquidity.rs

use super::agent_base::*;    // Import the helper from the sibling module
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use dloom_flow::cpi::{self, accounts::*};

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, AgentOpenPositionAndAddLiquidity<'info>>,
    lower_bin_id: i32,
    upper_bin_id: i32,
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

    cpi::open_position(
        CpiContext::new_with_signer(
            ctx.accounts.agent_base.dloom_program.to_account_info(),
            OpenPosition {
                pool: ctx.accounts.agent_base.dloom_pool.to_account_info(),
                position: ctx.accounts.position.to_account_info(),
                owner: vault.to_account_info(),
                position_mint: ctx.accounts.position_mint.to_account_info(),
                user_position_nft_account: ctx.accounts.position_token_account.to_account_info(),
                token_a_mint: ctx.accounts.agent_base.token_a_mint.to_account_info(),
                token_b_mint: ctx.accounts.agent_base.token_b_mint.to_account_info(),
                metadata_account: ctx.accounts.metadata_account.to_account_info(),
                master_edition_account: ctx.accounts.master_edition_account.to_account_info(),
                system_program: ctx.accounts.agent_base.system_program.to_account_info(),
                token_program: ctx.accounts.agent_base.token_program.to_account_info(),
                associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
                token_metadata_program: ctx.accounts.token_metadata_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
            signer,
        ),
        lower_bin_id,
        upper_bin_id,
    )?;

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
pub struct AgentOpenPositionAndAddLiquidity<'info> {
    pub agent_base: AgentBase<'info>,
    
    /// CHECK: This account is initialized by the dloom_flow program in the open_position CPI.
    #[account(mut)]
    pub position: UncheckedAccount<'info>,
    
    #[account(mut)]
    pub position_mint: Signer<'info>,
    
    /// CHECK: This token account is created by the associated_token_program during the open_position CPI.
    #[account(mut)]
    pub position_token_account: UncheckedAccount<'info>,
    
    /// CHECK: This metadata account is created by the token_metadata_program during the open_position CPI.
    #[account(mut)]
    pub metadata_account: UncheckedAccount<'info>,
    
    /// CHECK: This master edition account is created by the token_metadata_program during the open_position CPI.
    #[account(mut)]
    pub master_edition_account: UncheckedAccount<'info>,
    
    pub associated_token_program: Program<'info, AssociatedToken>,
    
    pub rent: Sysvar<'info, Rent>,
     
    /// CHECK: This metadata account is created by the token_metadata_program during the open_position CPI. 
    #[account(address = mpl_token_metadata::ID)]
    pub token_metadata_program: UncheckedAccount<'info>,
}