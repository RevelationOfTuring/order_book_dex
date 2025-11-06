use crate::{
    events, match_orders,
    state::{OrderTree, TraderTree},
    utils::{get_book, get_book_mut},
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
    // 1. Check order data has sufficient funds
    let (num_base_lots_free, num_quote_lots_free) = get_lots_free_for_trader(trader, traders)?;
    require!(
        order_data_has_sufficient_funds(order_data, num_base_lots_free, num_quote_lots_free, state),
        OrderBookDexErr::OrderDataHasInsufficientFunds
    );

    // 2. Get clock
    let clock = Clock::get()?;

    // 3. Place order
    let (_, match_res) = place_order(
        &TraderId::new(trader),
        order_data,
        traders,
        asks,
        bids,
        state,
        clock.slot,
        clock.unix_timestamp as u64,
    )
    .ok_or(OrderBookDexErr::PlaceOrderFailed)?;

    // Sanity check
    require!(
        match_res.get_deposit_amount_bid_in_quote_lots() == 0
            || match_res.get_deposit_amount_ask_in_base_lots() == 0,
        OrderBookDexErr::InsufficientFundToExecuteOrder
    );

    Ok(())
}

// Core
pub fn place_order(
    trader_id: &TraderId,
    order_data: &mut OrderData,
    traders: &mut TraderTree,
    asks: &mut OrderTree,
    bids: &mut OrderTree,
    state: &mut State,
    current_slot: u64,
    current_unix_timestamp: u64,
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

    let trader_index = if order_data.is_take_only() {
        traders
            .get_trader_index_from_trader_id(trader_id)
            .unwrap_or(u32::MAX)
    } else {
        traders.get_trader_index_or_register(&trader_id.pk)?
    };

    if order_data.num_base_lots() == 0 && order_data.num_quote_lots() == 0 {
        msg!("Either num_base_lots or num_quote_lots must > 0");
        return None;
    }

    if order_data.is_expired(current_slot, current_unix_timestamp) {
        msg!("Order data is exprired");
        return None;
    }

    // Ask: order_data.num_quote_lots = 0, base_lot_budget = num_base_lots
    // Bid: order_data.num_base_lots = 0, base_lot_budget = u64Max
    let base_lot_budget = order_data.base_lot_budget();
    // Ask: order_data.num_quote_lots = 0, quote_lot_budget = u64Max
    // Bid: order_data.num_base_lots = 0, quote_lot_budget = num_quote_lots
    let quote_lot_budget = order_data.quote_lot_budget();

    // adjust quote lot budget by fee bps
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
    let resting_order = match_orders(
        &mut inner_order,
        trader_index,
        current_slot,
        current_unix_timestamp,
        traders,
        book,
        state,
        &trader_id.pk,
    )
    .map_or_else(
        || {
            msg!("Error happens during the order matching");
            None
        },
        Some,
    )?;

    // matched_adjusted_quote_lots is rounded down to the nearest tick for buys and up for
    // sells to yield a whole number of matched_quote_lots.
    let matched_quote_lots = match side {
        // Add the quote_lot_fees to account for the fee being paid on a buy order
        Side::Bid => {
            state.round_adjusted_quote_lots_up_to_multiple_of_base_lots_per_base_unit(
                inner_order.matched_adjusted_quote_lots,
            ) / state.num_base_lots_per_base_unit
                + inner_order.quote_lot_fees
        }
        // Subtract the quote_lot_fees to account for the fee being paid on a sell order
        Side::Ask => {
            state.round_adjusted_quote_lots_down_to_multiple_of_base_lots_per_base_unit(
                inner_order.matched_adjusted_quote_lots,
            ) / state.num_base_lots_per_base_unit
                - inner_order.quote_lot_fees
        }
    };

    let mut matching_res = match side {
        Side::Bid => {
            MatchingResult::new_from_buyer(matched_quote_lots, inner_order.matched_base_lots)
        }
        Side::Ask => {
            MatchingResult::new_from_seller(inner_order.matched_base_lots, matched_quote_lots)
        }
    };

    // Place new order
    let mut placed_order_id: Option<OrderId> = None;

    if !matches!(order_data, OrderData::ImmediateOrCancel { .. }) {
        let price_in_ticks = order_data.get_price_in_ticks();
        // Build order id for current order
        let (order_id, is_book_full) = match side {
            Side::Bid => (
                OrderId::new(price_in_ticks, !state.order_sequence_number),
                bids.len() == bids.capacity(),
            ),
            Side::Ask => (
                OrderId::new(price_in_ticks, state.order_sequence_number),
                asks.len() == asks.capacity(),
            ),
        };

        // Gets the most competitive valid resting order on the opposite book
        let best_price_on_opposite_book = get_book(side.opposite(), asks, bids)
            .iter()
            .find(|(_, resting_order)| {
                !resting_order.is_expired(current_slot, current_unix_timestamp)
                    && resting_order.num_base_lots > 0
            })
            .map(|(order_id, _)| order_id.price_in_ticks)
            // If don't have valid resting order
            .unwrap_or_else(|| match side {
                Side::Bid => u64::MAX,
                Side::Ask => 0,
            });
        let does_limit_order_cross = match side {
            Side::Bid => order_data.get_price_in_ticks() >= best_price_on_opposite_book,
            Side::Ask => order_data.get_price_in_ticks() <= best_price_on_opposite_book,
        };

        // Place new order when matched resting_order is not empty and no price cross happens
        if resting_order.num_base_lots > 0 && !does_limit_order_cross {
            placed_order_id = Some(order_id);
            if is_book_full {
                msg!("Book is full");
                return None;
            }
            // Add order into the book
            get_book_mut(side, asks, bids)
                .insert(order_id, resting_order)
                .map_or_else(
                    || {
                        msg!("Failed to insert order into book");
                        None
                    },
                    Some,
                )?;

            // Update trader state and matching result
            let trader_account = traders.get_trader_account_mut_from_trader_index(trader_index);
            match side {
                Side::Bid => {
                    // Get min( order amount quote lots, trader account free quote lots)
                    let quote_lots_to_lock = order_id.price_in_ticks
                        * state.tick_size_in_quote_lots_per_base_unit
                        * resting_order.num_base_lots
                        / state.num_base_lots_per_base_unit;
                    let quote_lots_free_to_use =
                        quote_lots_to_lock.min(trader_account.quote_lots_free);
                    // Decrease free quote lots
                    trader_account.use_free_quote_lots(quote_lots_free_to_use);
                    // Increase lock quote lots
                    trader_account.lock_quote_lots(quote_lots_to_lock);
                    matching_res.post_quote_lots(quote_lots_to_lock);
                    matching_res.use_free_quote_lots(quote_lots_free_to_use);
                }
                Side::Ask => {
                    // Get min( order amount base lots, trader account free base lots)
                    let base_lots_free_to_use = resting_order
                        .num_base_lots
                        .min(trader_account.base_lots_free);
                    // Decrease free quote lots
                    trader_account.use_free_base_lots(base_lots_free_to_use);
                    // Increase lock quote lots
                    trader_account.lock_base_lots(resting_order.num_base_lots);
                    matching_res.post_base_lots(resting_order.num_base_lots);
                    matching_res.use_free_base_lots(base_lots_free_to_use);
                }
            }

            emit!(events::PlaceNewOrder {
                maker: trader_id.pk,
                side: side as u8,
                price_in_ticks,
                order_sequence_number: order_id.order_sequence_number,
                initial_base_lots: order_data.num_base_lots(),
                base_lots_placed: resting_order.num_base_lots,
            });

            if resting_order.last_valid_slot != 0
                || resting_order.last_valid_unix_timestamp_in_seconds != 0
            {
                emit!(events::TimeInForce {
                    order_sequence_number: order_id.order_sequence_number,
                    last_valid_slot: resting_order.last_valid_slot,
                    last_valid_unix_timestamp_in_seconds: resting_order
                        .last_valid_unix_timestamp_in_seconds,
                })
            }

            state.order_sequence_number += 1;
        }

        // If the trader is a registered trader, check if they have free lots and update the situation of consumption
        if trader_index != u32::MAX {
            let trader_account = traders.get_trader_account_mut_from_trader_index(trader_index);
            match side {
                Side::Bid => {
                    let quote_lots_free_to_use = trader_account
                        .quote_lots_free
                        .min(matching_res.num_quote_lots());
                    trader_account.use_free_quote_lots(quote_lots_free_to_use);
                    matching_res.use_free_quote_lots(quote_lots_free_to_use);
                    trader_account.deposit_base_lots(matching_res.num_base_lots_out);
                    matching_res.num_base_lots_out = 0;
                }
                Side::Ask => {
                    let base_lots_free_to_use = trader_account
                        .base_lots_free
                        .min(matching_res.num_base_lots());
                    trader_account.use_free_base_lots(base_lots_free_to_use);
                    matching_res.use_free_base_lots(base_lots_free_to_use);
                    trader_account.deposit_quote_lots(matching_res.num_quote_lots_out);
                    matching_res.num_quote_lots_out = 0;
                }
            }
        }
    }

    Some((placed_order_id, matching_res))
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
