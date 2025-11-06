use anchor_lang::prelude::*;

#[event]
pub struct OrderFilled {
    pub taker: Pubkey,
    pub maker: Pubkey,
    pub price_in_ticks: u64,
    pub order_sequence_number: u64,
    pub base_lots_filled: u64,
    pub matched_fee_in_quote_lots: u64,
}

#[event]
pub struct PlaceNewOrder {
    pub maker: Pubkey,
    pub side: u8,
    pub price_in_ticks: u64,
    pub order_sequence_number: u64,
    pub initial_base_lots: u64,
    pub base_lots_placed: u64,
}

#[event]
pub struct TimeInForce {
    pub order_sequence_number: u64,
    pub last_valid_slot: u64,
    pub last_valid_unix_timestamp_in_seconds: u64,
}
