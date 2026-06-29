use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Withdraw exceeds per-transaction limit")]
    ExceedsPerTransactionLimit,
    #[msg("Not enough funds in vault")]
    InsufficientFunds,
    #[msg("Only the vault authority can do this")]
    Unauthorized,
}
