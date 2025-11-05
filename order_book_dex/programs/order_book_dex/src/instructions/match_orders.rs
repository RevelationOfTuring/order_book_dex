use anchor_lang::prelude::*;

use crate::{
    events, reduce_order_from_book, InnerOrder, NodeAllocatorMap, OrderTree,
    OrderedNodeAllocatorMap, RestingOrder, Side, State, TraderTree,
};

pub fn match_orders(
    inner_order: &mut InnerOrder,
    current_trader_index: u32,
    current_slot: u64,
    current_unix_timestamp: u64,
    traders: &mut TraderTree,
    book: &mut OrderTree,
    state: &mut State,
    trader: &Pubkey,
) -> Option<RestingOrder> {
    let mut total_matched_adjusted_quote_lots: u64 = 0;
    while inner_order.in_progress() {
        let (
            trader_index,
            order_id,
            num_base_lots_quoted,
            last_valid_slot,
            last_valid_unix_timestamp_in_seconds,
        ) = {
            // 1. get resting order from book
            let (is_crossed, order_id, resting_order) = if let Some((order_id_, quote)) =
                book.inner.get_min()
            {
                (
                    match inner_order.side {
                        Side::Bid => order_id_.price_in_ticks <= inner_order.limit_price_in_ticks,
                        Side::Ask => order_id_.price_in_ticks >= inner_order.limit_price_in_ticks,
                    },
                    order_id_,
                    quote,
                )
            } else {
                msg!("The book is empty");
                break;
            };

            // 1.1 Stop matching if the order no longer crosses the inner_order.limit_price_in_ticks
            if !is_crossed {
                break;
            }

            // 1.2 Remove the resting order of 0 num_base_lots (tombstoned order)
            if resting_order.num_base_lots == 0 {
                book.inner.remove(&order_id);
                continue;
            }
            (
                resting_order.trader_index as u32,
                order_id,
                resting_order.num_base_lots,
                resting_order.last_valid_slot,
                resting_order.last_valid_unix_timestamp_in_seconds,
            )
        };

        // 2. Check resting order expired
        if (last_valid_slot != 0 && last_valid_slot < current_slot)
            || (last_valid_unix_timestamp_in_seconds != 0
                && last_valid_unix_timestamp_in_seconds < current_unix_timestamp)
        {
            // Remove the expired order from book
            reduce_order_from_book(
                trader_index,
                &order_id,
                inner_order.side.opposite(),
                None,
                true,
                traders,
                book,
                state,
            )?;
            continue;
        }

        // The whole value of the resting order with its order_id.price_in_ticks
        let num_adjusted_quote_lots_quoted = order_id.price_in_ticks
            * state.tick_size_in_quote_lots_per_base_unit
            * num_base_lots_quoted;

        let (matched_base_lots, matched_adjusted_quote_lots) = {
            let has_remaining_adjusted_quote_lots =
                num_adjusted_quote_lots_quoted <= inner_order.adjusted_quote_lot_budget;
            let has_remaining_base_lots = num_base_lots_quoted <= inner_order.base_lot_budget;

            if has_remaining_base_lots && has_remaining_adjusted_quote_lots {
                // The whole resting order is filled fully
                book.inner.remove(&order_id)?;
                (num_base_lots_quoted, num_adjusted_quote_lots_quoted)
            } else {
                // The resting order is partialy filled.
                // If the base lots calculated from the adjusted_quote_lot_budget at order_id.price_in_ticks isn't equal to inner_order.base_lot_budget
                // We choose the min to remove
                let base_lots_to_remove = inner_order.base_lot_budget.min(
                    inner_order.adjusted_quote_lot_budget
                        / (order_id.price_in_ticks * state.tick_size_in_quote_lots_per_base_unit),
                );
                // Quote lots of the matched base
                let adjusted_quote_lots_to_remove = order_id.price_in_ticks
                    * state.tick_size_in_quote_lots_per_base_unit
                    * base_lots_to_remove;

                let matched_order = book.inner.get_mut(&order_id)?;
                matched_order.num_base_lots -= base_lots_to_remove;
                // The user's order has been fully filled. Stop matching
                inner_order.should_terminate = true;
                (base_lots_to_remove, adjusted_quote_lots_to_remove)
            }
        };

        // Update the inner order's budget by the amount matched
        inner_order.process_match(matched_adjusted_quote_lots, matched_base_lots);

        // Calculate the fee
        let matched_fee =
            state.round_adjusted_quote_lots_up_to_multiple_of_base_lots_per_base_unit(
                state.compute_fee_base(matched_adjusted_quote_lots),
            ) / state.num_base_lots_per_base_unit;

        // Increment the matched adjusted quote lots for fee calculation
        total_matched_adjusted_quote_lots += matched_adjusted_quote_lots;
        // base_lots_to_remove==0 means no actual match occurs
        if matched_base_lots != 0 {
            // The fill event is recorded
            emit!(events::OrderFilled {
                taker_id: *trader,
                maker_id: traders.get_trader_id_from_index(trader_index).pk,
                price_in_ticks: order_id.price_in_ticks,
                order_sequence_number: order_id.order_sequence_number,
                base_lots_filled: matched_base_lots,
            });
        } else if !inner_order.should_terminate {
            // Sanity check
            msg!("WARNING: should_terminate should always be true if matched_base_lots is zero");
        }

        let trader_account = traders.get_trader_account_mut_from_trader_index(trader_index);
        match inner_order.side {
            Side::Bid => trader_account.process_limit_sell(
                matched_base_lots,
                matched_adjusted_quote_lots / state.num_base_lots_per_base_unit,
            ),
            Side::Ask => trader_account.process_limit_buy(
                matched_adjusted_quote_lots / state.num_base_lots_per_base_unit,
                matched_base_lots,
            ),
        }
    }

    //  //========================================== end while========================================================
    // inflight_order.quote_lot_fees = market
    //     .round_adjusted_quote_lots_up(market.compute_fee_base(total_matched_adjusted_quote_lots))
    //     / market.num_base_lots_per_base_unit;
    // // update market.unclaimed_quote_lot_fees
    // market.unclaimed_quote_lot_fees += inflight_order.quote_lot_fees;
    // Some(RestingOrder::new(
    //     current_trader_index as u64,
    //     inflight_order.base_lot_budget,
    //     inflight_order.last_valid_slot,
    //     inflight_order.last_valid_unix_timestamp_in_seconds,
    // ))
    None
}
