use anchor_lang::prelude::*;

declare_id!("EqMint1111111111111111111111111111111111");

pub mod instructions;
pub mod state;

use instructions::*;

#[program]
pub mod equalmint {
    use super::*;

    pub fn register_milestone(ctx: Context<RegisterMilestone>) -> Result<()> {
        instructions::register_milestone::handler(ctx)
    }

    pub fn submit_verification(ctx: Context<SubmitVerification>) -> Result<()> {
        instructions::submit_verification::handler(ctx)
    }

    pub fn finalize_milestone(ctx: Context<FinalizeMilestone>) -> Result<()> {
        instructions::finalize_milestone::handler(ctx)
    }
}
