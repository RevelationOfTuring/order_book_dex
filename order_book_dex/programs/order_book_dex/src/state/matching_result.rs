#[derive(Default)]
#[repr(C)]
pub struct MatchingResult {
    pub num_quote_lots_in: u64,
    pub num_base_lots_in: u64,
    pub num_quote_lots_out: u64,
    pub num_base_lots_out: u64,
    pub num_quote_lots_posted: u64,
    pub num_base_lots_posted: u64,
    pub num_free_quote_lots_used: u64,
    pub num_free_base_lots_used: u64,
}
