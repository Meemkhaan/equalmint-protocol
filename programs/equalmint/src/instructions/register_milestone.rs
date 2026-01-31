use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct RegisterMilestone<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
}

pub fn handler(_ctx: Context<RegisterMilestone>) -> Result<()> {
    Ok(())
}
