use anchor_lang::prelude::*;
use anchor_lang::system_program::{self,Transfer};
use crate::constants::VAULT_SEED;
use crate::error::ErrorCode;
use crate::state::Vault;



#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut, 
        seeds = [VAULT_SEED, authority.key().as_ref()],
        bump,
        has_one = authority @ ErrorCode::Unauthorized
    )]
    pub vault: Account<'info, Vault>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
   
}

pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
   let vault = &ctx.accounts.vault;
   require!(
    amount <= vault.max_withdraw_per_tx,
    ErrorCode::ExceedsPerTransactionLimit
   );
   require!(
    amount <= vault.balance,
    ErrorCode::InsufficientFunds
   );
   let authority_key = ctx.accounts.authority.key();
   let seeds = &[
    VAULT_SEED,
    authority_key.as_ref(),
    &[ctx.bumps.vault],
   ];
   let signer_seeds = &[&seeds[..]];
let cpi_accounts = Transfer {
    from: ctx.accounts.vault.to_account_info(),
    to: ctx.accounts.authority.to_account_info(),
};
let cpi_ctx = CpiContext::new_with_signer(
    ctx.accounts.system_program.key(),
    cpi_accounts,
    signer_seeds,
);
system_program::transfer(cpi_ctx, amount)?;
let vault = &mut ctx.accounts.vault;
vault.balance = vault 
.balance
.checked_sub(amount)
.ok_or(ErrorCode::InsufficientFunds)?;

    Ok(())
}
