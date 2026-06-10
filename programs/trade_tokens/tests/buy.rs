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

declare_program!(trade_tokens);

struct MintPair { 
    pub mint_a: Keypair,
    pub mint_b: Keypair,
    pub mint_a_ata: Pubkey,
    pub mint_b_ata: Pubkey,
}

struct TestEnv {
    pub ctx: AnchorContext,
    pub _authority: Keypair,
    pub buyer_wallet: Keypair,
    pub mints: MintPair
}

// impl funciona como uma interface para o TestEnv struct e define os metodos para o struct
impl TestEnv {

    fn new() -> Self {

        let mut ctx = setup_program();
        let authority = ctx.svm.create_funded_account(LAMPORTS_PER_SOL).unwrap();
        let buyer_wallet = ctx.svm.create_funded_account(LAMPORTS_PER_SOL).unwrap();

        let mints = Self::setup_mints(&mut ctx, &authority, &buyer_wallet, DEFAULT_MINT_AMOUNT);

        Self { ctx, _authority: authority, buyer_wallet, mints }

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
        .create_associated_token_account(&mint_a.pubkey(), buyer_wallet )
        .unwrap();

        ctx.svm.mint_to(&mint_a.pubkey(), &buyer_ata_a, authority, amount)
        .unwrap();

        let mint_b = ctx.svm.create_token_mint(authority, 6).unwrap();
        let buyer_ata_b = ctx
        .svm
        .create_associated_token_account(&mint_b.pubkey(), buyer_wallet)
        .unwrap();

        ctx
        .svm
        .mint_to(&mint_b.pubkey(), &buyer_ata_b, authority, amount ).unwrap();

        MintPair {
            mint_a,
            mint_b,
            mint_a_ata: buyer_ata_a.key(),
            mint_b_ata: buyer_ata_b.key(),
        }
    }

    fn mint_a_pubkey(&self) -> Pubkey {
        self.mints.mint_a.pubkey()
    }

    fn mint_b_pubkey(&self) -> Pubkey {
        self.mints.mint_b.pubkey()
    }
}

fn setup_program() -> anchor_litesvm::AnchorContext { 

    AnchorLiteSVM::build_with_program(
        trade_tokens::ID,
        include_bytes!("../../../target/deploy/trade_tokens.so"),
    )

}

#[test]
fn test_program() {
    let program = setup_program();
    assert_eq!(program.program_id, trade_tokens::ID);
}

#[test]
fn test_buy_order() {

    let mut env = TestEnv::new();
    
    let (buy, _bump) = env.ctx.svm.get_pda_with_bump(
        &[b"buy", env.buyer_wallet.pubkey().as_ref(), env.mint_a_pubkey().as_ref()],
        &trade_tokens::ID,
    );

    let escrow_ata = get_associated_token_address_with_program_id(
        &buy,
        &env.mint_a_pubkey(),
        &TOKEN_PROGRAM_ID,
    );

    let ix = env
    .ctx
    .program()
    .accounts(trade_tokens::client::accounts::OrderBuy {
        buyer: env.buyer_wallet.pubkey(),
        buy,
        token_mint_a: env.mint_a_pubkey(),
        token_mint_b: env.mint_b_pubkey(),
        buyer_ata_a: env.mints.mint_a_ata,
        escrow_ata: escrow_ata,
        associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
        token_program: TOKEN_PROGRAM_ID,
        system_program: anchor_lang::system_program::ID,
    })
    .args(trade_tokens::client::args::OrderBuy {
        mint_a: env.mint_a_pubkey(),
        mint_b: env.mint_b_pubkey(),
        start_price: 5_000_000, //USDT
        end_price: 4_900_000, //USDT
        time_to_expire: 1000000000,
    })
    .instruction()
    .unwrap();

    env
    .ctx
    .execute_instruction(ix, &[&env.buyer_wallet])
    .unwrap()
    .assert_success();

    env.ctx.svm.assert_token_balance(&escrow_ata, 5_000_000);
    assert_ne!(env.mints.mint_a_ata, env.mints.mint_b_ata);
    assert_ne!(env.mint_a_pubkey(), env.mint_b_pubkey());


}

//continuar testes de errors
