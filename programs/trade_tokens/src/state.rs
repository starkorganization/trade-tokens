use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Buy {
    pub token_mint_a: Pubkey,
    pub token_mint_b: Pubkey,
    pub start_price: u64,
    pub end_price: u64,
    pub time_to_expire: i64,
    pub open_order: bool,
}