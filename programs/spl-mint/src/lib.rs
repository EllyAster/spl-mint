use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};


declare_id!("GSrWZ5bQx1CdPip6uUwYX3QtavFwGC96dYsLjnxq848z");

#[program]
pub mod spl_mint {
    use super::*;

       pub fn create_mint(ctx: Context<CreateMint>) -> Result<()> {
        msg!("Created Mint Account: {:?}", ctx.accounts.mint.key());
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateMint<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        init,
        payer = signer,
        mint::decimals = 6,
        mint::authority = signer.key(),
        mint::freeze_authority = signer.key(),
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}