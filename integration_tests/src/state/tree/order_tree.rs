use crate::state::{
    NodeAllocatorMap, ORDER_TREE_MAX_SIZE, OrderId, OrderedNodeAllocatorMap, RedBlackTree,
    RestingOrder,
};
use anchor_lang::prelude::*;
use static_assertions::const_assert_eq;

// #[account(zero_copy)]
#[zero_copy]
pub struct OrderTree {
    pub inner: RedBlackTree<OrderId, RestingOrder, ORDER_TREE_MAX_SIZE>,
}

const_assert_eq!(
    std::mem::size_of::<OrderTree>(),
    32 + 64 * ORDER_TREE_MAX_SIZE
);

impl OrderTree {
    pub fn initialize(&mut self) {
        self.inner.initialize();
    }

    pub fn get_min(&mut self) -> Option<(OrderId, RestingOrder)> {
        self.inner.get_min()
    }

    pub fn get_max(&mut self) -> Option<(OrderId, RestingOrder)> {
        self.inner.get_max()
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }

    pub fn insert(&mut self, k: OrderId, v: RestingOrder) -> Option<u32> {
        self.inner.insert(k, v)
    }

    pub fn iter(&self) -> Box<dyn DoubleEndedIterator<Item = (&OrderId, &RestingOrder)> + '_> {
        self.inner.iter()
    }

    pub fn get(&self, k: &OrderId) -> Option<&RestingOrder> {
        self.inner.get(k)
    }

    pub fn remove(&mut self, k: &OrderId) -> Option<RestingOrder> {
        self.inner.remove(k)
    }

    pub fn get_mut(&mut self, k: &OrderId) -> Option<&mut RestingOrder> {
        self.inner.get_mut(k)
    }
}

#[cfg(test)]
mod tests {
    use crate::state::TraderTree;

    #[test]
    fn test_calculate_byte_size() {
        // println!("{}", std::mem::size_of::<OrderTree>());
        println!("{}", std::mem::size_of::<TraderTree>());
    }
}
