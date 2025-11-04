use anchor_lang::prelude::*;

use crate::{
    NodeAllocatorMap, RedBlackTree, TraderAccount, TraderId, SENTINEL, TRADER_TREE_MAX_SIZE,
};
use static_assertions::const_assert_eq;

#[account(zero_copy)]
pub struct TraderTree {
    pub inner: RedBlackTree<TraderId, TraderAccount, TRADER_TREE_MAX_SIZE>,
}

const_assert_eq!(
    std::mem::size_of::<TraderTree>(),
    32 + 80 * TRADER_TREE_MAX_SIZE
);

impl TraderTree {
    pub fn initialize(&mut self) {
        self.inner.initialize()
    }

    pub fn get_trader_id_from_index(&self, trader_index: u32) -> TraderId {
        self.inner.get_node(trader_index).key
    }

    pub fn get_trader_index_from_trader_id(&self, trader_id: &TraderId) -> Option<u32> {
        let addr = self.inner.get_addr(trader_id);
        if addr != SENTINEL {
            Some(addr)
        } else {
            None
        }
    }

    pub fn get_trader_index_or_register(&mut self, pk: &Pubkey) -> Option<u32> {
        let trader_id = TraderId::new(pk);
        let trader_accounts = &mut self.inner;
        if trader_accounts.contains(&trader_id) {
            self.get_trader_index_from_trader_id(&trader_id)
        } else {
            trader_accounts.insert(trader_id, TraderAccount::default())
        }
    }

    pub fn get_trader_index(&self, pk: &Pubkey) -> Option<u32> {
        let trader_id = TraderId::new(pk);
        if self.inner.contains(&trader_id) {
            self.get_trader_index_from_trader_id(&trader_id)
        } else {
            None
        }
    }

    pub fn get_trader_account_mut_from_pubkey(
        &mut self,
        pk: &Pubkey,
    ) -> Option<&mut TraderAccount> {
        self.inner.get_mut(&TraderId::new(pk))
    }

    pub fn get_trader_account_mut_from_trader_index(
        &mut self,
        trader_index: u32,
    ) -> &mut TraderAccount {
        &mut self.inner.get_node_mut(trader_index).value
    }

    pub fn get_trader_account_from_trader_index(&self, trader_index: u32) -> &TraderAccount {
        &self.inner.get_node(trader_index).value
    }
}
