use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct FinalizeMilestone<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
}

pub fn handler(_ctx: Context<FinalizeMilestone>) -> Result<()> {
    Ok(())
}
