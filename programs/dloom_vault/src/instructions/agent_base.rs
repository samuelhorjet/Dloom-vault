// FILE: programs/dloom_vault/src/instructions/agent_base.rs

use crate::{errors::VaultError, state::Vault};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};
use dloom_flow::{program::DloomFlow, state::Pool as DloomPool};

#[derive(Accounts)]
pub struct AgentBase<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(
        mut,
        has_one = user @ VaultError::NotAuthorized
    )]
    pub vault: Account<'info, Vault>,
    /// CHECK: The original user/owner of the vault. Not a signer.
    pub user: AccountInfo<'info>,
    pub dloom_program: Program<'info, DloomFlow>,
    #[account(mut)]
    pub dloom_pool: Account<'info, DloomPool>,
    #[account(address = dloom_pool.token_a_mint)]
    pub token_a_mint: InterfaceAccount<'info, Mint>,
    #[account(address = dloom_pool.token_b_mint)]
    pub token_b_mint: InterfaceAccount<'info, Mint>,
    #[account(mut, address = dloom_pool.token_a_vault)]
    /// CHECK: Address checked against dloom_pool.
    pub dloom_token_a_vault: AccountInfo<'info>,
    #[account(mut, address = dloom_pool.token_b_vault)]
    /// CHECK: Address checked against dloom_pool.
    pub dloom_token_b_vault: AccountInfo<'info>,
    #[account(
        init_if_needed,
        payer = agent,
        associated_token::mint = token_a_mint,
        associated_token::authority = vault,
        associated_token::token_program = token_program
    )]
    pub vault_token_a: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer = agent,
        associated_token::mint = token_b_mint,
        associated_token::authority = vault,
        associated_token::token_program = token_program
    )]
    pub vault_token_b: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn require_agent_authorized(vault: &Account<Vault>, agent: &Signer) -> Result<()> {
    require!(
        agent.key() == vault.agent_pubkey && vault.is_delegated,
        VaultError::NotAuthorized
    );
    Ok(())
}