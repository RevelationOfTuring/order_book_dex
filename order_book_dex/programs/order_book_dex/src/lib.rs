#![allow(unexpected_cfgs)]
#![allow(deprecated)]

use anchor_lang::prelude::*;
pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use errors::OrderBookDexErr;
pub use instructions::*;
pub use state::*;

declare_id!("eJMSc3Xc4pnaLDdCuQhYJ2eCHwBnjKc3uBZKZzi9HKU");

#[program]
pub mod order_book_dex {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, params: InitializeParams) -> Result<()> {
        handle_initialize(ctx, params)
    }

    pub fn deposit(ctx: Context<DepositOrWithdraw>, params: DepositParams) -> Result<()> {
        handle_deposit(ctx, params)
    }

    pub fn withdraw(ctx: Context<DepositOrWithdraw>, params: WithdrawParams) -> Result<()> {
        handle_withdraw(ctx, params)
    }

    pub fn place_limit_order(ctx: Context<PlaceLimitOrder>, order_data: OrderData) -> Result<()> {
        handle_place_limit_order(ctx, order_data)
    }

    pub fn cancel_order(ctx: Context<CancelOrder>, params: CancelOrderParams) -> Result<()> {
        handle_cancel_order(ctx, params)
    }
}
