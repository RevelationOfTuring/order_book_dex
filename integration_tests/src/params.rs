use anchor_lang::prelude::*;

use crate::state::Side;

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitializeParams {
    pub num_quote_lots_per_quote_unit: u64,
    pub tick_size_in_quote_lots_per_base_unit: u64,
    pub num_base_lots_per_base_unit: u64,
    pub maker_fee_bps: u16,
    pub taker_fee_bps: u16,
    pub fee_collector: Pubkey,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct DepositParams {
    pub quote_atoms_to_deposit: u64,
    pub base_atoms_to_deposit: u64,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct WithdrawParams {
    pub quote_atoms_to_withdraw: u64,
    pub base_atoms_to_withdraw: u64,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct CancelOrderParams {
    pub side: Side,
    pub price_in_ticks: u64,
    pub order_sequence_number: u64,
}
