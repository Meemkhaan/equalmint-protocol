use anchor_lang::prelude::*;

#[account]
pub struct Milestone {
    pub creator: Pubkey,
    pub status: u8,
}
