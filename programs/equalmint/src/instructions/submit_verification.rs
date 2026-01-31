use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct SubmitVerification<'info> {
    #[account(mut)]
    pub verifier: Signer<'info>,
}

pub fn handler(_ctx: Context<SubmitVerification>) -> Result<()> {
    Ok(())
}
