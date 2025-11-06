#[derive(Default)]
#[repr(C)]
pub struct MatchingResult {
    pub num_quote_lots_in: u64,
    pub num_base_lots_in: u64,
    pub num_quote_lots_out: u64,
    pub num_base_lots_out: u64,
    // Lock amount by placing order
    pub num_quote_lots_posted: u64,
    pub num_base_lots_posted: u64,
    pub num_free_quote_lots_used: u64,
    pub num_free_base_lots_used: u64,
}

impl MatchingResult {
    pub fn new_from_buyer(num_quote_lots_in: u64, num_base_lots_out: u64) -> Self {
        Self {
            num_quote_lots_in,
            num_base_lots_in: 0,
            num_quote_lots_out: 0,
            num_base_lots_out,
            num_quote_lots_posted: 0,
            num_base_lots_posted: 0,
            num_free_quote_lots_used: 0,
            num_free_base_lots_used: 0,
        }
    }

    pub fn new_from_seller(num_base_lots_in: u64, num_quote_lots_out: u64) -> Self {
        Self {
            num_quote_lots_in: 0,
            num_base_lots_in,
            num_quote_lots_out,
            num_base_lots_out: 0,
            num_quote_lots_posted: 0,
            num_base_lots_posted: 0,
            num_free_quote_lots_used: 0,
            num_free_base_lots_used: 0,
        }
    }

    #[inline(always)]
    pub fn post_quote_lots(&mut self, num_quote_lots: u64) {
        self.num_quote_lots_posted += num_quote_lots;
    }

    #[inline(always)]
    pub fn post_base_lots(&mut self, num_base_lots: u64) {
        self.num_base_lots_posted += num_base_lots;
    }

    #[inline(always)]
    pub fn use_free_quote_lots(&mut self, num_quote_lots: u64) {
        self.num_free_quote_lots_used += num_quote_lots;
    }

    #[inline(always)]
    pub fn use_free_base_lots(&mut self, num_base_lots: u64) {
        self.num_free_base_lots_used += num_base_lots;
    }

    #[inline(always)]
    pub fn num_quote_lots(&self) -> u64 {
        self.num_quote_lots_in + self.num_quote_lots_out
    }

    #[inline(always)]
    pub fn num_base_lots(&self) -> u64 {
        self.num_base_lots_in + self.num_base_lots_out
    }

    #[inline(always)]
    pub fn get_deposit_amount_bid_in_quote_lots(&self) -> u64 {
        self.num_quote_lots_in + self.num_quote_lots_posted - self.num_free_quote_lots_used
    }

    #[inline(always)]
    pub fn get_deposit_amount_ask_in_base_lots(&self) -> u64 {
        self.num_base_lots_in + self.num_base_lots_posted - self.num_free_base_lots_used
    }
}
