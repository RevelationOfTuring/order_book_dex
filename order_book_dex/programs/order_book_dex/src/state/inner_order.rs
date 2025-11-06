use crate::Side;

pub struct InnerOrder {
    pub side: Side,
    // Terminate the matching if this is set to true
    pub should_terminate: bool,
    // This is the most aggressive price than an order can be filled at
    pub limit_price_in_ticks: u64,
    // Available base lots to fill against the book adjusted for fees
    pub base_lot_budget: u64,
    // Available adjusted quote lots to fill against the book adjusted for fees
    // Note: adjusted quote lots = value, not the quote lots
    pub adjusted_quote_lot_budget: u64,
    // Number of lots matched in the trade
    pub matched_base_lots: u64,
    // Number of adjusted quote lots matched in the trade
    // Note: adjusted quote lots = value, not the quote lots
    pub matched_adjusted_quote_lots: u64,
    // Number of quote lots paid in fees
    pub quote_lot_fees: u64,
    pub last_valid_slot: Option<u64>,
    pub last_valid_unix_timestamp_in_seconds: Option<u64>,
}

impl InnerOrder {
    pub fn new(
        side: Side,
        limit_price_in_ticks: u64,
        base_lot_budget: u64,
        adjusted_quote_lot_budget: u64,
        last_valid_slot: Option<u64>,
        last_valid_unix_timestamp_in_seconds: Option<u64>,
    ) -> Self {
        Self {
            side,
            should_terminate: false,
            limit_price_in_ticks,
            base_lot_budget,
            adjusted_quote_lot_budget,
            matched_adjusted_quote_lots: 0,
            matched_base_lots: 0,
            quote_lot_fees: 0,
            last_valid_slot,
            last_valid_unix_timestamp_in_seconds,
        }
    }

    #[inline(always)]
    pub fn in_progress(&self) -> bool {
        self.base_lot_budget > 0 && self.adjusted_quote_lot_budget > 0 && !self.should_terminate
    }

    pub fn process_match(&mut self, matched_adjusted_quote_lots: u64, matched_base_lots: u64) {
        self.base_lot_budget -= matched_base_lots;
        self.adjusted_quote_lot_budget -= matched_adjusted_quote_lots;
        self.matched_base_lots += matched_base_lots;
        self.matched_adjusted_quote_lots += matched_adjusted_quote_lots;
    }
}
