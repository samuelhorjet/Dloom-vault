// FILE: programs/dloom_vault/src/instructions/transfer_between_vaults.rs

use crate::{events::VaultsTransferred, state::Vault};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
        transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
    },
};

pub fn handle_transfer_between_vaults(ctx: Context<TransferBetweenVaults>, amount: u64) -> Result<()> {
    let from_vault = &ctx.accounts.from_vault;

    let seeds = &[
        b"vault".as_ref(),
        from_vault.user.as_ref(),
        &[from_vault.bump],
    ];
    let signer = &[&seeds[..]];

    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.from_vault_token_account.to_account_info(),
                to: ctx.accounts.to_vault_token_account.to_account_info(),
                authority: from_vault.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
            },
            signer,
        ),
        amount,
        ctx.accounts.mint.decimals,
    )?;

    emit!(VaultsTransferred {
        from_vault: ctx.accounts.from_vault.key(),
        to_vault: ctx.accounts.to_vault.key(),
        mint: ctx.accounts.mint.key(),
        amount,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct TransferBetweenVaults<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut, has_one = user)]
    pub from_vault: Account<'info, Vault>,
    #[account(mut)]
    pub to_vault: Account<'info, Vault>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = from_vault
    )]
    pub from_vault_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = mint,
        associated_token::authority = to_vault
    )]
    pub to_vault_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}