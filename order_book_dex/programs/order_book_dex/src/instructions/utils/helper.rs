use crate::{OrderTree, Side};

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
