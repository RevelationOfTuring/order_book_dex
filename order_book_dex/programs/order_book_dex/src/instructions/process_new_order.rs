use crate::{
    match_orders,
    state::{OrderTree, TraderTree},
    utils::get_book_mut,
    InnerOrder, MatchingResult, OrderBookDexErr, OrderData, OrderId, Side, State, TraderId,
};
use anchor_lang::prelude::*;

pub fn process_new_order(
    order_data: &mut OrderData,
    trader: &Pubkey,
    traders: &mut TraderTree,
    asks: &mut OrderTree,
    bids: &mut OrderTree,
    state: &mut State,
) -> Result<()> {
    // 1. check order data has sufficient funds
    let (num_base_lots_free, num_quote_lots_free) = get_lots_free_for_trader(trader, traders)?;
    require!(
        order_data_has_sufficient_funds(order_data, num_base_lots_free, num_quote_lots_free, state),
        OrderBookDexErr::OrderDataHasInsufficientFunds
    );

    // 2. build clock Fn
    let clock = Clock::get()?;
    let get_clock_fn = || (clock.slot, clock.unix_timestamp as u64);

    // 3. place_order
    place_order(
        &TraderId::new(trader),
        order_data,
        traders,
        asks,
        bids,
        state,
        &get_clock_fn,
    );
    Ok(())
}

// core
pub fn place_order(
    trader_id: &TraderId,
    order_data: &mut OrderData,
    traders: &mut TraderTree,
    asks: &mut OrderTree,
    bids: &mut OrderTree,
    state: &mut State,
    get_clock_fn: &dyn Fn() -> (u64, u64),
) -> Option<(Option<OrderId>, MatchingResult)> {
    let side = order_data.side();
    match side {
        Side::Bid => {
            if order_data.get_price_in_ticks() == 0 {
                msg!("Bid price is 0");
                return None;
            }
        }
        Side::Ask => {
            if order_data.is_limit() {
                // price will be set >=1
                let price_in_ticks = order_data.get_price_in_ticks();
                order_data.set_price_in_ticks(price_in_ticks.max(1));
            } else {
                unreachable!();
            }
        }
    }

    if order_data.num_base_lots() == 0 && order_data.num_quote_lots() == 0 {
        msg!("Either num_base_lots or num_quote_lots must > 0");
        return None;
    }

    let (current_slot, current_unix_timestamp) = get_clock_fn();
    if order_data.is_expired(current_slot, current_unix_timestamp) {
        msg!("Order data is exprired");
        return None;
    }

    // ask: order_data.num_quote_lots = 0, base_lot_budget = num_base_lots
    // bid: order_data.num_base_lots = 0, base_lot_budget = u64Max
    let base_lot_budget = order_data.base_lot_budget();
    // ask: order_data.num_quote_lots = 0, quote_lot_budget = u64Max
    // bid: order_data.num_base_lots = 0, quote_lot_budget = num_quote_lots
    let quote_lot_budget = order_data.quote_lot_budget();

    // adjust qupte lot budget by fee bps
    let adjusted_quote_lot_budget =
        state.get_adjusted_quote_lot_budget_by_fee_bps(side, quote_lot_budget);

    // Build inner_order which will match book order
    let mut inner_order = InnerOrder::new(
        side,
        order_data.get_price_in_ticks(),
        base_lot_budget,
        adjusted_quote_lot_budget,
        order_data.get_last_valid_slot(),
        order_data.get_last_valid_unix_timestamp_in_seconds(),
    );

    let book = get_book_mut(side.opposite(), asks, bids);
    let trader_index = traders.get_trader_index_from_trader_id(trader_id)?;

    let resting_order = match_orders(
        &mut inner_order,
        trader_index,
        current_slot,
        current_unix_timestamp,
        traders,
        book,
        state,
    );

    None
}

fn get_lots_free_for_trader(trader: &Pubkey, traders: &TraderTree) -> Result<(u64, u64)> {
    let trader_index = traders
        .get_trader_index(trader)
        .ok_or(OrderBookDexErr::NoTraderIndex)?;
    let trader_account = traders.get_trader_account_from_trader_index(trader_index);
    Ok((
        trader_account.base_lots_free,
        trader_account.quote_lots_free,
    ))
}

fn order_data_has_sufficient_funds(
    order_data: &OrderData,
    num_base_lots_free: u64,
    num_quote_lots_free: u64,
    state: &State,
) -> bool {
    match order_data.side() {
        Side::Ask => num_base_lots_free >= order_data.num_base_lots(),
        Side::Bid => {
            let num_quote_lots_required = order_data.get_price_in_ticks()
                * state.tick_size_in_quote_lots_per_base_unit
                * order_data.num_base_lots()
                / state.num_base_lots_per_base_unit;

            num_quote_lots_free >= num_quote_lots_required
        }
    }
}
