use anchor_litesvm::{AnchorContext, AnchorLiteSVM};
use anchor_litesvm::{AssertionHelpers, TestHelpers};
use anchor_lang::prelude::*;
use litesvm_utils::Keypair;
use solana_signer::Signer;
use anchor_spl::token::ID as TOKEN_PROGRAM_ID;
use anchor_spl::associated_token::{
    get_associated_token_address_with_program_id,
    ID as ASSOCIATED_TOKEN_PROGRAM_ID,
};

const LAMPORTS_PER_SOL: u64 = 1000000000;
const DEFAULT_MINT_AMOUNT: u64 = 10_000_000;
const START_PRICE: u64 = 5_000_000;
const END_PRICE: u64 = 4_900_000;
const TIME_TO_EXPIRE: i64 = 1_000_000_000;

declare_program!(trade_tokens);

struct MintPair {
    pub mint_a: Keypair,
    pub mint_b: Keypair,
    pub mint_a_ata: Pubkey,
}

struct TestEnv {
    pub ctx: AnchorContext,
    pub authority: Keypair,
    pub buyer_wallet: Keypair,
    pub mints: MintPair,
}

impl TestEnv {
    fn new() -> Self {
        let mut ctx = setup_program();
        let authority = ctx.svm.create_funded_account(LAMPORTS_PER_SOL).unwrap();
        let buyer_wallet = ctx.svm.create_funded_account(LAMPORTS_PER_SOL).unwrap();
        let mints = Self::setup_mints(&mut ctx, &authority, &buyer_wallet, DEFAULT_MINT_AMOUNT);

        Self {
            ctx,
            authority,
            buyer_wallet,
            mints,
        }
    }

    fn setup_mints(
        ctx: &mut AnchorContext,
        authority: &Keypair,
        buyer_wallet: &Keypair,
        amount: u64,
    ) -> MintPair {
        let mint_a = ctx.svm.create_token_mint(authority, 6).unwrap();
        let buyer_ata_a = ctx
            .svm
            .create_associated_token_account(&mint_a.pubkey(), buyer_wallet)
            .unwrap();

        ctx.svm
            .mint_to(&mint_a.pubkey(), &buyer_ata_a, authority, amount)
            .unwrap();

        let mint_b = ctx.svm.create_token_mint(authority, 6).unwrap();
        let buyer_ata_b = ctx
            .svm
            .create_associated_token_account(&mint_b.pubkey(), buyer_wallet)
            .unwrap();

        ctx.svm
            .mint_to(&mint_b.pubkey(), &buyer_ata_b, authority, amount)
            .unwrap();

        MintPair {
            mint_a,
            mint_b,
            mint_a_ata: buyer_ata_a.key(),
        }
    }

    fn mint_a_pubkey(&self) -> Pubkey {
        self.mints.mint_a.pubkey()
    }

    fn mint_b_pubkey(&self) -> Pubkey {
        self.mints.mint_b.pubkey()
    }

    fn buy_pda(&self) -> Pubkey {
        let (buy, _bump) = self.ctx.svm.get_pda_with_bump(
            &[
                b"buy",
                self.buyer_wallet.pubkey().as_ref(),
                self.mint_a_pubkey().as_ref(),
            ],
            &trade_tokens::ID,
        );
        buy
    }

    fn escrow_ata(&self) -> Pubkey {
        get_associated_token_address_with_program_id(
            &self.buy_pda(),
            &self.mint_a_pubkey(),
            &TOKEN_PROGRAM_ID,
        )
    }

    fn execute_buy_order(&mut self) {
        let buy = self.buy_pda();
        let escrow_ata = self.escrow_ata();

        let ix = self
            .ctx
            .program()
            .accounts(trade_tokens::client::accounts::OrderBuy {
                buyer: self.buyer_wallet.pubkey(),
                buy,
                token_mint_a: self.mint_a_pubkey(),
                token_mint_b: self.mint_b_pubkey(),
                buyer_ata_a: self.mints.mint_a_ata,
                escrow_ata,
                associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
                token_program: TOKEN_PROGRAM_ID,
                system_program: anchor_lang::system_program::ID,
            })
            .args(trade_tokens::client::args::OrderBuy {
                mint_a: self.mint_a_pubkey(),
                mint_b: self.mint_b_pubkey(),
                start_price: START_PRICE,
                end_price: END_PRICE,
                time_to_expire: TIME_TO_EXPIRE,
            })
            .instruction()
            .unwrap();

        self.ctx
            .execute_instruction(ix, &[&self.buyer_wallet])
            .unwrap()
            .assert_success();

        self.ctx.svm.assert_token_balance(&escrow_ata, START_PRICE);
    }
}

fn setup_program() -> anchor_litesvm::AnchorContext {
    AnchorLiteSVM::build_with_program(
        trade_tokens::ID,
        include_bytes!("../../../target/deploy/trade_tokens.so"),
    )
}

#[test]
fn test_sell_order() {
    let mut env = TestEnv::new();
    env.execute_buy_order();

    let seller_wallet = env.ctx.svm.create_funded_account(LAMPORTS_PER_SOL).unwrap();

    let seller_mint_b_ata = env
        .ctx
        .svm
        .create_associated_token_account(&env.mint_b_pubkey(), &seller_wallet)
        .unwrap();

    env.ctx
        .svm
        .mint_to(
            &env.mint_b_pubkey(),
            &seller_mint_b_ata,
            &env.authority,
            START_PRICE,
        )
        .unwrap();

    let buy = env.buy_pda();

    let seller_ata = get_associated_token_address_with_program_id(
        &seller_wallet.pubkey(),
        &env.mint_a_pubkey(),
        &TOKEN_PROGRAM_ID,
    );

    let seller_ata_b = get_associated_token_address_with_program_id(
        &seller_wallet.pubkey(),
        &env.mint_b_pubkey(),
        &TOKEN_PROGRAM_ID,
    );

    let buyer_ata = get_associated_token_address_with_program_id(
        &env.buyer_wallet.pubkey(),
        &env.mint_b_pubkey(),
        &TOKEN_PROGRAM_ID,
    );

    let ix = env
        .ctx
        .program()
        .accounts(trade_tokens::client::accounts::OrderSell {
            seller: seller_wallet.pubkey(),
            buyer_account: env.buyer_wallet.pubkey(),
            token_mint_a: env.mint_a_pubkey(),
            token_mint_b: env.mint_b_pubkey(),
            escrow_pda: buy,
            escrow_ata: env.escrow_ata(),
            seller_ata,
            seller_ata_b,
            buyer_ata,
            token_program: TOKEN_PROGRAM_ID,
            associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
            system_program: anchor_lang::system_program::ID,
        })
        .args(trade_tokens::client::args::OrderSell {
            mint_a: env.mint_a_pubkey(),
            mint_b: env.mint_b_pubkey(),
            buyer: env.buyer_wallet.pubkey(),
            amount: START_PRICE,
        })
        .instruction()
        .unwrap();

    env.ctx
        .execute_instruction(ix, &[&seller_wallet])
        .unwrap()
        .assert_success();

    env.ctx.svm.assert_token_balance(&seller_ata, START_PRICE);
    env.ctx.svm.assert_token_balance(&env.escrow_ata(), 0);
    env.ctx.svm.assert_token_balance(&seller_ata_b, 0);
    env.ctx
        .svm
        .assert_token_balance(&buyer_ata, DEFAULT_MINT_AMOUNT + START_PRICE);
}
