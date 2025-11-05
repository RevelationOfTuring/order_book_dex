use anchor_lang::prelude::*;

#[event]
pub struct OrderFilled {
    pub taker_id: Pubkey,
    pub maker_id: Pubkey,
    pub price_in_ticks: u64,
    pub order_sequence_number: u64,
    pub base_lots_filled: u64,
}
