use anchor_lang::prelude::*;

use crate::state::{Buy};
use crate::errors::ErrorCode;

use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};

pub fn sell(
    ctx: Context<SellOrder>,
    mint_a: Pubkey,
    mint_b: Pubkey,
    buyer: Pubkey,
    amount: u64,
) -> Result<()> {

    let escrow_pda = &mut ctx.accounts.escrow_pda;

    require!(escrow_pda.token_mint_a == mint_a, ErrorCode::InvalidTokenMint);
    require!(escrow_pda.token_mint_b == mint_b, ErrorCode::InvalidTokenMint);
    require!(escrow_pda.open_order, ErrorCode::OrderNotOpen);
    require!(escrow_pda.time_to_expire > Clock::get()?.unix_timestamp, ErrorCode::OrderExpired);

    require!(amount >= escrow_pda.end_price || amount == escrow_pda.start_price, ErrorCode::InvalidAmount);

    let bump = ctx.bumps.escrow_pda;
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"buy",
        buyer.as_ref(),
        mint_a.as_ref(),
        &[bump],
    ]];

    let cpi_escrow_to_seller = TransferChecked {
        mint: ctx.accounts.token_mint_a.to_account_info(),
        from: ctx.accounts.escrow_ata.to_account_info(),
        to: ctx.accounts.seller_ata.to_account_info(),
        authority: escrow_pda.to_account_info(),
    };

    token_interface::transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info().key(),
            cpi_escrow_to_seller,
            signer_seeds,
        ),
        amount,
        ctx.accounts.token_mint_a.decimals,
    )?;

    let cpi_seller_to_buyer = TransferChecked {
        mint: ctx.accounts.token_mint_b.to_account_info(),
        from: ctx.accounts.seller_ata_b.to_account_info(),
        to: ctx.accounts.buyer_ata.to_account_info(),
        authority: ctx.accounts.seller.to_account_info(),
    };

    token_interface::transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info().key(), 
            cpi_seller_to_buyer,
        ),
        amount,
        ctx.accounts.token_mint_b.decimals,
    )?;

    escrow_pda.open_order = false;

    Ok(())
}

#[derive(Accounts)]
#[instruction(mint_a: Pubkey, mint_b: Pubkey, buyer: Pubkey, amount: u64)]
pub struct SellOrder<'info> {

    #[account(mut)]
    pub seller: Signer<'info>,

    /// CHECK: buyer pubkey validated via address constraint and escrow PDA seeds
    #[account(address = buyer)]
    pub buyer_account: UncheckedAccount<'info>,

    #[account(address = mint_a, mint::token_program = token_program)]
    pub token_mint_a: InterfaceAccount<'info, Mint>,

    #[account(address = mint_b, mint::token_program = token_program)]
    pub token_mint_b: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        seeds = [b"buy", buyer.as_ref(), mint_a.as_ref()],
        bump
    )]
    pub escrow_pda: Box<Account<'info, Buy>>,

    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = escrow_pda,
        associated_token::token_program = token_program,
    )]
    pub escrow_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer = seller,
        associated_token::mint = token_mint_a,
        associated_token::authority = seller,
        associated_token::token_program = token_program,
    )]
    pub seller_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = token_mint_b,
        associated_token::authority = seller,
        associated_token::token_program = token_program,
    )]
    pub seller_ata_b: Box<InterfaceAccount<'info, TokenAccount>>,
    
    #[account(
        init_if_needed,
        payer = seller,
        associated_token::mint = token_mint_b,
        associated_token::authority = buyer_account,
        associated_token::token_program = token_program,
    )]
    pub buyer_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
