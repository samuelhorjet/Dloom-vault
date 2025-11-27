// FILE: programs/dloom_vault/src/errors.rs

use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError {
    #[msg("The signer is not the authorized and delegated agent for this vault.")]
    NotAuthorized,
    #[msg("Withdrawal is only allowed to the primary or recovery wallet.")]
    UnauthorizedWithdrawalDestination,
    #[msg("Signer is not authorized to perform this action.")]
    UnauthorizedSigner,
}