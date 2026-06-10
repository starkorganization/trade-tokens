use anchor_lang::prelude::*;

mod instructions;
mod state;
mod errors;

use instructions::*;

declare_id!("2rLDmFkfU9NkxVTFTjzbVbEYMqyX6Q66YtY7jeivHVJk");

#[program]
pub mod trade_tokens {

use super::*;

    pub fn order_buy(
        ctx: Context<BuyOrder>, 
        mint_a: Pubkey, 
        mint_b: Pubkey, 
        start_price: u64, 
        end_price: u64, 
        time_to_expire: i64
    ) -> Result<()> {
        instructions::buy::buy(ctx, mint_a, mint_b, start_price, end_price, time_to_expire)
    }

    pub fn order_sell(
        ctx: Context<SellOrder>,
        mint_a: Pubkey,
        mint_b: Pubkey,
        buyer: Pubkey,
        amount: u64,
    ) -> Result<()> {
        instructions::sell::sell(ctx, mint_a, mint_b, buyer, amount)
    }
}
