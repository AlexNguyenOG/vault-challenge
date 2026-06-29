use anchor_lang::prelude::*;
use crate::constants::VAULT_SEED;
use crate::error::ErrorCode;
use crate::state::Vault;


#[derive(Accounts)]
pub struct Close<'info> {
  #[account(
    mut, 
    close = recipient,
    seeds = [VAULT_SEED, authority.key().as_ref()],
    bump,
    has_one = authority @ ErrorCode::Unauthorized,
  )]
  pub vault: Account<'info, Vault>,

  pub authority: Signer<'info>,

  /// CHECK: receives rent + any lamports still in the vault
  #[account(mut)]
  pub recipient: AccountInfo<'info>,
}

pub fn handler(_ctx: Context<Close>) -> Result<()> {
    
    Ok(())
}
