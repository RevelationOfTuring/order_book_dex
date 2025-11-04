use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Debug)]
pub struct State {
    // token params
    pub base_decimal: u8,
    pub quote_decimal: u8,

    // vault
    pub base_vault_bump: u8,
    pub quote_vault_bump: u8,

    // fee
    pub maker_fee_bps: u16,
    pub taker_fee_bps: u16,

    // trade params
    // base/quote lot size * base/quote lots = base/quote underlying atoms
    pub base_lot_size: u64,
    pub quote_lot_size: u64,
    // how many lots does a unit base(1 sol) have
    pub num_base_lots_per_base_unit: u64,
    // price ticks * tick_size_in_quote_lots_per_base_unit = the price of a unit base in quote lots
    pub tick_size_in_quote_lots_per_base_unit: u64,
    // price ticks * tick_size_in_quote_atoms_per_base_unit = the price of a unit base in quote atoms
    pub tick_size_in_quote_atoms_per_base_unit: u64,
    pub order_sequence_number: u64,

    // address
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub authority: Pubkey,
    pub fee_collector: Pubkey,
    pub asks: Pubkey,
    pub bids: Pubkey,
    pub traders: Pubkey,

    // reserved
    pub _padding: [u128; 4],
}
