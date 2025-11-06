use anchor_lang::prelude::*;

use crate::{
    events, reduce_order_from_book, OrderBookDexErr, OrderId, OrderTree, Side, State, TraderId,
    TraderTree,
};

#[derive(Accounts)]
#[instruction(params:CancelOrderParams)]
pub struct CancelOrder<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds=[b"state".as_ref()],
        bump,
        has_one=traders,
        constraint=match params.side{
                Side::Ask => state.asks == book.key(),
                Side::Bid => state.bids == book.key(),
        }
    )]
    pub state: Box<Account<'info, State>>,

    #[account(mut)]
    pub book: AccountLoader<'info, OrderTree>,
    #[account(mut)]
    pub traders: AccountLoader<'info, TraderTree>,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct CancelOrderParams {
    pub side: Side,
    pub price_in_ticks: u64,
    pub order_sequence_number: u64,
}

pub fn handle_cancel_order(ctx: Context<CancelOrder>, params: CancelOrderParams) -> Result<()> {
    let traders = &mut ctx.accounts.traders.load_mut()?;
    let trader_id = TraderId::new(ctx.accounts.user.key);
    let trader_index = traders
        .get_trader_index_from_trader_id(&trader_id)
        .ok_or(OrderBookDexErr::NoTraderIndex)?;

    let order_id = OrderId::new(params.price_in_ticks, params.order_sequence_number);

    let book = &mut ctx.accounts.book.load_mut()?;
    let order = book.get(&order_id).ok_or(OrderBookDexErr::FailToGetOrder)?;

    require_eq!(
        order.trader_index,
        trader_index as u64,
        OrderBookDexErr::NoOwnershipOfTheOrder
    );

    let size = order.num_base_lots;

    reduce_order_from_book(
        trader_index,
        &order_id,
        params.side,
        Some(order.num_base_lots),
        false,
        traders,
        book,
        &ctx.accounts.state,
    )
    .ok_or(OrderBookDexErr::FailToCancelOrder)?;

    emit!(events::OrderCancelled {
        price_in_ticks: order_id.price_in_ticks,
        order_sequence_number: order_id.order_sequence_number,
        side: params.side,
        size,
    });
    Ok(())
}
