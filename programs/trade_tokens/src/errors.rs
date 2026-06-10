use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid token mint")]
    InvalidTokenMint,

    #[msg("Invalid start or end price")]
    InvalidOrderPrice,

    #[msg("Invalid time to expire")]
    InvalidTimeToExpire,

    #[msg("Order is not open")]
    OrderNotOpen,

    #[msg("Order has expired")]
    OrderExpired,

    #[msg("Invalid amount")]    
    InvalidAmount,
}