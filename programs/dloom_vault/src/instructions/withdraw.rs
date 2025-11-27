// FILE: programs/dloom_vault/src/instructions/withdraw.rs

use crate::{events::TokensWithdrawn, state::Vault, errors::VaultError};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

pub fn handle_withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &ctx.accounts.vault;
    let destination_owner = &ctx.accounts.user_token_account.owner;

    // Check if the destination account is owned by the primary user or the recovery wallet
    let is_destination_authorized = if let Some(recovery_wallet) = vault.recovery_wallet {
        *destination_owner == vault.user.key() || *destination_owner == recovery_wallet
    } else {
        *destination_owner == vault.user.key()
    };
    require!(
        is_destination_authorized,
        VaultError::UnauthorizedWithdrawalDestination
    );

    let seeds = &[
        b"vault".as_ref(),
        ctx.accounts.user.to_account_info().key.as_ref(),
        &[ctx.accounts.vault.bump],
    ];
    let signer = &[&seeds[..]];

    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.vault.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
            },
            signer,
        ),
        amount,
        ctx.accounts.mint.decimals,
    )?;
    
    emit!(TokensWithdrawn {
        user: ctx.accounts.user.key(),
        vault: ctx.accounts.vault.key(),
        mint: ctx.accounts.mint.key(),
        amount,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut, has_one = user)]
    pub vault: Account<'info, Vault>,
    #[account(mut, token::mint = mint)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = vault
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}