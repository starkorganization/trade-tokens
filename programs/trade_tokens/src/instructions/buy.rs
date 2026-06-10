use anchor_lang::prelude::*;
use crate::state::Buy;
use crate::errors::ErrorCode;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};

pub fn buy( 
    ctx: Context<BuyOrder>, 
    mint_a: Pubkey, 
    mint_b: Pubkey, 
    start_price: u64, 
    end_price: u64, 
    time_to_expire: i64,
) -> Result<()> {

    let buy_order = &mut ctx.accounts.buy;

    require!(mint_a != mint_b, ErrorCode::InvalidTokenMint);

    buy_order.token_mint_a = mint_a.key();
    buy_order.token_mint_b = mint_b.key();

    require!( start_price != 0 && end_price != 0, ErrorCode::InvalidOrderPrice);

    buy_order.start_price = start_price;
    buy_order.end_price = end_price;

    require!( time_to_expire > 0 && time_to_expire != Clock::get()?.unix_timestamp, ErrorCode::InvalidTimeToExpire);

    buy_order.time_to_expire = time_to_expire;
    buy_order.open_order = true;


    let cpi_accounts = TransferChecked {
        mint: ctx.accounts.token_mint_a.to_account_info(),
        from: ctx.accounts.buyer_ata_a.to_account_info(),
        to: ctx.accounts.escrow_ata.to_account_info(),
        authority: ctx.accounts.buyer.to_account_info()
    };

    let cpi_program = ctx.accounts.token_program.to_account_info().key();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

    let token_mint_a = &ctx.accounts.token_mint_a;
    token_interface::transfer_checked(cpi_ctx, start_price, token_mint_a.decimals)?;

    Ok(())

}

#[derive(Accounts)]
#[instruction(mint_a: Pubkey, mint_b: Pubkey, start_price: u64, end_price: u64, time_to_expire: i64)]
pub struct BuyOrder<'info> {

    #[account(mut)]
    pub buyer: Signer<'info>,

    #[account(
        init_if_needed,
        payer = buyer,
        space = 8 + Buy::INIT_SPACE,
        seeds = [b"buy", buyer.key().as_ref(), mint_a.key().as_ref()],
        bump,
    )]

    //buy order account (PDA do buy order)
    pub buy: Account<'info, Buy>,

    // Mint A — token que o buyer deposita no escrow
    #[account(address = mint_a, mint::token_program = token_program)]
    pub token_mint_a: InterfaceAccount<'info, Mint>,

    // Mint B — token que o buyer quer receber no sell (só validar/guardar agora)
    #[account(address = mint_b, mint::token_program = token_program)]
    pub token_mint_b: InterfaceAccount<'info, Mint>,

    // buyer ata a (buyer token account)
    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = buyer,
        associated_token::token_program = token_program,
    )]
    pub buyer_ata_a: InterfaceAccount<'info, TokenAccount>,

    // escrow ata (escrow token account ou cria um novo se nao existir)
    #[account(
        init_if_needed,
        payer = buyer,
        associated_token::mint = token_mint_a,
        associated_token::authority = buy,
        associated_token::token_program = token_program,
    )]
    pub escrow_ata: InterfaceAccount<'info, TokenAccount>,

    // chama o token program para transferir o token do buyer para o escrow
    pub token_program: Interface<'info, TokenInterface>,
    // chama o associated token program para criar o escrow token account se nao existir
    pub associated_token_program: Program<'info, AssociatedToken>,
    // chama o system program para pagar o fee de criação do buy order account
    pub system_program: Program<'info, System>,

}