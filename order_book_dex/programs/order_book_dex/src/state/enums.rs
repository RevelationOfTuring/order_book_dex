use anchor_lang::prelude::*;
// use bytemuck::{Pod, Zeroable};

#[derive(AnchorDeserialize, AnchorSerialize, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Side {
    Bid = 0,
    Ask,
}

impl Side {
    pub fn opposite(&self) -> Self {
        match *self {
            Self::Bid => Self::Ask,
            Self::Ask => Self::Bid,
        }
    }

    pub fn from_order_sequence_number(order_sequence_number: u64) -> Self {
        match order_sequence_number.leading_zeros() {
            0 => Self::Bid,
            _ => Self::Ask,
        }
    }
}

// unsafe impl Zeroable for Side {}
// unsafe impl Pod for Side {}
