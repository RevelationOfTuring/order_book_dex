use anchor_lang::emit;

use crate::{
    events::{self, OrderFilled},
    MatchingResult, OrderId, OrderTree, Side, State, TraderTree,
};

#[inline(always)]
pub fn reduce_order_from_book(
    trader_index: u32,
    order_id: &OrderId,
    side: Side,
    size_to_reduce: Option<u64>,
    is_order_expired: bool,
    traders: &mut TraderTree,
    book: &mut OrderTree,
    state: &State,
) -> Option<MatchingResult> {
    let removed_base_lots = {
        let (should_remove_order_from_book, base_lots_to_remove) = {
            // 1. Get the target order
            if let Some(resting_order) = book.get(order_id) {
                let base_lots_to_remove = size_to_reduce
                    // Prevent over-reduce
                    .map(|base_lots| base_lots.min(resting_order.num_base_lots))
                    .unwrap_or(resting_order.num_base_lots);
                // Sanity check
                if resting_order.trader_index != trader_index as u64 {
                    return None;
                }

                if is_order_expired {
                    // Remove the whole resting order from the book if it's expired
                    (true, resting_order.num_base_lots)
                } else {
                    (
                        base_lots_to_remove == resting_order.num_base_lots,
                        base_lots_to_remove,
                    )
                }
            } else {
                // Return the default MatchingResult if no order with order_id from the book
                return Some(MatchingResult::default());
            }
        };

        if should_remove_order_from_book {
            // Remove the whole order
            book.remove(order_id)?;
        } else {
            // Reduce base lots in the order
            let resting_order = book.get_mut(order_id)?;
            resting_order.num_base_lots -= base_lots_to_remove;
        };

        base_lots_to_remove
    };

    // Release the fund locked
    let trader_account = traders.get_trader_account_mut_from_trader_index(trader_index);
    match side {
        // If the order to remove is a bid order, release quote lots
        Side::Bid => {
            // quote_lots is the number of quote lot to the value of removed_base_lots at order_id.price_in_ticks
            let quote_lots = order_id.price_in_ticks
                * state.tick_size_in_quote_lots_per_base_unit
                * removed_base_lots
                / state.num_base_lots_per_base_unit;
            trader_account.unlock_quote_lots(quote_lots);
        }
        // If the order to remove is a ask order, release base lots
        Side::Ask => {
            trader_account.unlock_base_lots(removed_base_lots);
        }
    }

    Some(MatchingResult::default())
}
