use anchor_lang::prelude::*;

declare_id!("CedXVnoGjq75uvLcZnFXb6ywC5xuJzCGnNxXcyvH9zxd");

#[program]
pub mod pda_demo {
    use super::*;
    pub fn initialize_vault(ctx : Context<InitializeVault>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.owner = ctx.accounts.user.key();
        vault.balance = 0;
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require_keys_eq!(vault.owner, ctx.accounts.user.key(), CustomError::Unauthorized);
        vault.balance += amount;
        Ok(())
    }
}

#[derive(Accounts)]

pub struct InitializeVault<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", user.key().as_ref()],
        bump,
    )]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>

}

#[derive(Accounts)]

pub struct Deposit<'info> {
    #[account(mut, seeds = [b"vault", user.key().as_ref()],
bump,)]
    pub vault: Account<'info, Vault>,
    pub user: Signer<'info>,
}

#[account]
#[derive(InitSpace)]

pub struct Vault {
    pub owner : Pubkey,
    pub balance : u64,
}

#[error_code]
pub enum CustomError {
    #[msg("You are not authourised.")]
    Unauthorized
}