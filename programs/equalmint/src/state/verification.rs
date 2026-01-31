use anchor_lang::prelude::*;

#[account]
pub struct Verification {
    pub verifier: Pubkey,
    pub approved: bool,
}
