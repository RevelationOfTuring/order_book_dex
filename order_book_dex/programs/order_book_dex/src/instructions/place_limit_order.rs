use anchor_lang::prelude::*;

use crate::process_new_order;
use crate::{OrderBookDexErr, OrderData, OrderTree, State, TraderTree};

#[derive(Accounts)]
pub struct PlaceLimitOrder<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds=[b"state".as_ref()],
        bump,
        has_one=asks,
        has_one=bids,
        has_one=traders,
    )]
    pub state: Box<Account<'info, State>>,

    // 3 trees
    #[account(mut)]
    pub asks: AccountLoader<'info, OrderTree>,
    #[account(mut)]
    pub bids: AccountLoader<'info, OrderTree>,
    #[account(mut)]
    pub traders: AccountLoader<'info, TraderTree>,
}

pub fn handle_place_limit_order(
    ctx: Context<PlaceLimitOrder>,
    mut order_data: OrderData,
) -> Result<()> {
    require!(order_data.is_limit(), OrderBookDexErr::InvalidOrderType);
    let state = &mut ctx.accounts.state;
    let asks = &mut ctx.accounts.asks.load_mut()?;
    let bids = &mut ctx.accounts.bids.load_mut()?;
    let traders = &mut ctx.accounts.traders.load_mut()?;

    process_new_order::process_new_order(
        &mut order_data,
        ctx.accounts.user.key,
        traders,
        asks,
        bids,
        state,
    )
}
