use anchor_lang::prelude::*;

#[zero_copy]
#[derive(PartialEq, Eq, Default, Debug)]
pub struct TraderId {
    pub pk: Pubkey,
}

impl PartialOrd for TraderId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.pk.partial_cmp(&other.pk)
    }
}

impl Ord for TraderId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.pk.cmp(&other.pk)
    }
}

impl TraderId {
    pub fn new(pk: &Pubkey) -> Self {
        Self { pk: *pk }
    }
}

#[zero_copy]
#[derive(Eq, PartialEq, Default, Debug)]
pub struct TraderAccount {
    pub quote_lots_locked: u64,
    pub quote_lots_free: u64,
    pub base_lots_locked: u64,
    pub base_lots_free: u64,
}

impl TraderAccount {
    #[inline(always)]
    pub fn lock_quote_lots(&mut self, quote_lots: u64) {
        self.quote_lots_locked += quote_lots;
    }

    #[inline(always)]
    pub fn lock_base_lots(&mut self, base_lots: u64) {
        self.base_lots_locked += base_lots;
    }

    #[inline(always)]
    pub fn unlock_quote_lots(&mut self, quote_lots: u64) {
        self.quote_lots_locked -= quote_lots;
        self.quote_lots_free += quote_lots;
    }

    #[inline(always)]
    pub fn unlock_base_lots(&mut self, base_lots: u64) {
        self.base_lots_locked -= base_lots;
        self.base_lots_free += base_lots;
    }

    #[inline(always)]
    pub fn process_limit_sell(&mut self, base_lots_removed: u64, quote_lots_received: u64) {
        self.base_lots_locked -= base_lots_removed;
        self.quote_lots_free += quote_lots_received
    }

    #[inline(always)]
    pub fn process_limit_buy(&mut self, quote_lots_removed: u64, base_lots_received: u64) {
        self.quote_lots_locked -= quote_lots_removed;
        self.base_lots_free += base_lots_received;
    }

    #[inline(always)]
    pub fn deposit_quote_lots(&mut self, quote_lots: u64) {
        self.quote_lots_free += quote_lots
    }

    #[inline(always)]
    pub fn deposit_base_lots(&mut self, base_lots: u64) {
        self.base_lots_free += base_lots
    }

    #[inline(always)]
    pub fn withdraw_quote_lots(&mut self, quote_lots: u64) {
        self.quote_lots_free -= quote_lots
    }

    #[inline(always)]
    pub fn withdraw_base_lots(&mut self, base_lots: u64) {
        self.base_lots_free -= base_lots
    }
}
