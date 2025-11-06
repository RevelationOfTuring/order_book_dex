use crate::Side;
use anchor_lang::prelude::*;

#[derive(AnchorDeserialize, AnchorSerialize)]
pub enum OrderData {
    Limit {
        side: Side,
        // The price of the order in ticks
        price_in_ticks: u64,
        // Number of base lots to place on the book
        num_base_lots: u64,
        // Order will be expired after the slot if it's set
        last_valid_slot: Option<u64>,
        // Order will be expired after the timestamp if it's set
        last_valid_unix_timestamp_in_seconds: Option<u64>,
    },
    ImmediateOrCancel {
        side: Side,
        // If None, then the order will be treated as a market order
        price_in_ticks: Option<u64>,
        // Number of base lots to fill against the book
        num_base_lots: u64,
        // Number of quote lots to fill against the book
        num_quote_lots: u64,
        // Order will be expired after the slot if it's set
        last_valid_slot: Option<u64>,
        // Order will be expired after the timestamp if it's set
        last_valid_unix_timestamp_in_seconds: Option<u64>,
    },
    // further dev
    FullOrKill {},
    PostOnly {},
}

impl OrderData {
    pub fn is_limit(&self) -> bool {
        matches!(self, OrderData::Limit { .. })
    }

    pub fn is_ioc(&self) -> bool {
        matches!(self, Self::ImmediateOrCancel { .. })
    }

    pub fn is_take_only(&self) -> bool {
        self.is_ioc()
    }

    pub fn side(&self) -> Side {
        match self {
            Self::Limit { side, .. } => *side,
            Self::ImmediateOrCancel { side, .. } => *side,
            // further dev
            _ => unreachable!("unexpected"),
        }
    }

    pub fn get_price_in_ticks(&self) -> u64 {
        match self {
            Self::Limit { price_in_ticks, .. } => *price_in_ticks,
            Self::ImmediateOrCancel { price_in_ticks, .. } => {
                // if price_in_ticks is None, it acts like an market order
                price_in_ticks.unwrap_or(match self.side() {
                    Side::Bid => u64::MAX,
                    Side::Ask => u64::MIN,
                })
            }
            // further dev
            _ => unreachable!("unexpected"),
        }
    }

    pub fn set_price_in_ticks(&mut self, price_in_ticks: u64) {
        match self {
            Self::Limit {
                price_in_ticks: old_price_in_ticks,
                ..
            } => *old_price_in_ticks = price_in_ticks,
            _ => unreachable!("unexpected"),
        }
    }

    pub fn num_base_lots(&self) -> u64 {
        match self {
            Self::Limit { num_base_lots, .. } => *num_base_lots,
            Self::ImmediateOrCancel { num_base_lots, .. } => *num_base_lots,
            // further dev
            _ => unreachable!("unexpected"),
        }
    }

    pub fn num_quote_lots(&self) -> u64 {
        match self {
            Self::Limit { .. } => 0,
            Self::ImmediateOrCancel { num_quote_lots, .. } => *num_quote_lots,
            // further dev
            _ => unreachable!("unexpected"),
        }
    }

    pub fn get_last_valid_slot(&self) -> Option<u64> {
        match self {
            Self::Limit {
                last_valid_slot, ..
            } => *last_valid_slot,
            Self::ImmediateOrCancel {
                last_valid_slot, ..
            } => *last_valid_slot,
            // further dev
            _ => unreachable!("unexpected"),
        }
    }

    pub fn get_last_valid_unix_timestamp_in_seconds(&self) -> Option<u64> {
        match self {
            Self::Limit {
                last_valid_unix_timestamp_in_seconds,
                ..
            } => *last_valid_unix_timestamp_in_seconds,
            Self::ImmediateOrCancel {
                last_valid_unix_timestamp_in_seconds,
                ..
            } => *last_valid_unix_timestamp_in_seconds,
            // further dev
            _ => unreachable!("unexpected"),
        }
    }

    pub fn is_expired(&self, current_slot: u64, current_unix_timestamp_in_seconds: u64) -> bool {
        if let Some(last_valid_slot) = self.get_last_valid_slot() {
            if current_slot > last_valid_slot {
                return true;
            }
        }
        if let Some(last_valid_unix_timestamp_in_seconds) =
            self.get_last_valid_unix_timestamp_in_seconds()
        {
            if current_unix_timestamp_in_seconds > last_valid_unix_timestamp_in_seconds {
                return true;
            }
        }
        false
    }

    pub fn base_lot_budget(&self) -> u64 {
        let base_lots = self.num_base_lots();
        if base_lots == 0 {
            u64::MAX
        } else {
            base_lots
        }
    }

    pub fn quote_lot_budget(&self) -> Option<u64> {
        let quote_lots = self.num_quote_lots();
        if quote_lots == 0 {
            None
        } else {
            Some(quote_lots)
        }
    }
}
