use crate::{OrderTree, Side};

#[inline(always)]
pub fn get_book_mut<'a>(
    side: Side,
    asks: &'a mut OrderTree,
    bids: &'a mut OrderTree,
) -> &'a mut OrderTree {
    match side {
        Side::Bid => bids,
        Side::Ask => asks,
    }
}

#[inline(always)]
pub fn get_book<'a>(side: Side, asks: &'a OrderTree, bids: &'a OrderTree) -> &'a OrderTree {
    match side {
        Side::Bid => bids,
        Side::Ask => asks,
    }
}
