use anchor_lang::prelude::*;

use crate::Side;

#[account]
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
    // Minimum tradeble unit of the base asset
    // e.g: base_lot_size = 100_000_000 = 0.1 SOL (1 SOL = 1e9 lamports, 0.1 SOL = 1e8 lamports)
    pub base_lot_size: u64,
    // Minimum tradeble unit of the quote asset
    // e.g: quote_lot_size = 10_000 = 0.01 USDC (1 USDC = 1e6 atoms, 0.01 USDC = 1e4 atoms)
    pub quote_lot_size: u64,
    // price ticks * tick_size_in_quote_lots_per_base_unit * num_base_lots / num_base_lots_per_base_unit =  the quote lots of the quoted value of the base (base amount: num_base_lots)
    pub num_base_lots_per_base_unit: u64,
    // price ticks * tick_size_in_quote_lots_per_base_unit * num_base_lots = the quoted value of the base (base amount: num_base_lots)
    pub tick_size_in_quote_lots_per_base_unit: u64,
    // Minimum price change unit
    // e.g: tick_size_in_quote_atoms_per_base_unit = 100 means 0.0001 USDC per SOL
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

impl State {
    pub fn get_adjusted_quote_lot_budget_by_fee_bps(
        &self,
        side: Side,
        quote_lot_budget: Option<u64>,
    ) -> u64 {
        match side {
            Side::Bid => quote_lot_budget.and_then(|quote_lot_budget| {
                self.adjusted_quote_lot_budget_post_fee_adjustment_for_bid(
                    quote_lot_budget * self.num_base_lots_per_base_unit,
                )
            }),
            Side::Ask => quote_lot_budget.and_then(|quote_lot_budget| {
                self.adjusted_quote_lot_budget_post_fee_adjustment_for_ask(
                    quote_lot_budget * self.num_base_lots_per_base_unit,
                )
            }),
        }
        .unwrap_or_else(|| u64::MAX)
    }

    #[inline]
    // Round up the fee to the nearest adjusted quote lot
    pub fn compute_fee_base(&self, size_in_adjusted_quote_lots: u64) -> u64 {
        ((size_in_adjusted_quote_lots as u128 * self.taker_fee_bps as u128 + 10000 - 1) / 10000)
            as u64
    }

    #[inline(always)]
    // Quote lot budget with fees adjusted (bid): Only 997 USDC can be spent when wanting to buy with 1000 USDC (0.3% fee)
    // Target: adjusted_quote_lots / (1 + fee_bps)
    // For accurate numerical precision -> (u64::MAX * adjusted_quote_lots) / (u64::MAX * (1 + fee_bps)
    // No overflow by using u128
    pub fn adjusted_quote_lot_budget_post_fee_adjustment_for_bid(
        &self,
        size_in_adjusted_quote_lots: u64,
    ) -> Option<u64> {
        // Return an option to catch truncation from downcasting to u64
        u64::try_from(
            size_in_adjusted_quote_lots as u128 * u64::MAX as u128
                / self.compute_fee_base(u64::MAX) as u128
                + u64::MAX as u128,
        )
        .ok()
    }

    #[inline(always)]
    // Quote lot budget with fees adjusted (ask)： Sell sol worth 1003 USDC when wanting to sell sol to get 1000 USDC (0.3% fee)
    // Target: adjusted_quote_lots / (1 - fee_bps)
    // For accurate numerical precision -> (u64::MAX * adjusted_quote_lots) / (u64::MAX * (1 - fee_bps)
    // No overflow by using u128
    pub fn adjusted_quote_lot_budget_post_fee_adjustment_for_ask(
        &self,
        size_in_adjusted_quote_lots: u64,
    ) -> Option<u64> {
        // Return an option to catch truncation from downcasting to u64
        u64::try_from(
            size_in_adjusted_quote_lots as u128 * u64::MAX as u128 / u64::MAX as u128
                - self.compute_fee_base(u64::MAX) as u128,
        )
        .ok()
    }

    #[inline(always)]
    // Adjusted quote lots, rounded up to the nearest multiple of base_lots_per_base_unit
    pub fn round_adjusted_quote_lots_up_to_multiple_of_base_lots_per_base_unit(
        &self,
        num_adjusted_quote_lots: u64,
    ) -> u64 {
        (num_adjusted_quote_lots + (self.num_base_lots_per_base_unit - 1))
            / self.num_base_lots_per_base_unit
            * self.num_base_lots_per_base_unit
    }

    #[inline(always)]
    // Adjusted quote lots, rounded down to the nearest multiple of base_lots_per_base_unit
    pub fn round_adjusted_quote_lots_down_to_multiple_of_base_lots_per_base_unit(
        &self,
        num_adjusted_quote_lots: u64,
    ) -> u64 {
        num_adjusted_quote_lots / self.num_base_lots_per_base_unit
            * self.num_base_lots_per_base_unit
    }
}
