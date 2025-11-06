use anchor_lang::prelude::*;

#[error_code]
pub enum OrderBookDexErr {
    #[msg("Initialize: Maker fee bps can't be greater than 10000")]
    InvalidMakerFeeBps,
    #[msg("Initialize: Taker fee bps can't be greater than 10000")]
    InvalidTakerFeeBps,
    #[msg("Initialize: Base lots per base unit must be a factor of base atoms per base unit")]
    InvalidNumBaseLots,
    #[msg("Initialize: Quote lots per base unit must be a factor of base atoms per quote unit")]
    InvalidNumQuoteLots,
    #[msg("Initialize: The number of quote lots per tick be a multiple of the number of base lots per base unit")]
    InvalidTickSize,
    #[msg("Deposit: Fail to get trader index from the trader tree")]
    FailToGetTraderIndex,
    #[msg("Deposit: Base atoms to deposit should >= base lot size")]
    LessBaseAtomsToDeposit,
    #[msg("Deposit: Base atoms to deposit isn't divisible by base lot size")]
    InvalidBaseAtomsToDepost,
    #[msg("Deposit: Quote atoms to deposit should >= quote lot size")]
    LessQuoteAtomsToDeposit,
    #[msg("Deposit: Quote atoms to deposit isn't divisible by quote lot size")]
    InvalidQuoteAtomsToDeposit,
    #[msg("Deposit: No amount to deposit")]
    ZeroAtomsToDeposit,
    #[msg("Withdraw: Base atoms to withdraw exceeds the record")]
    ExcessiveBaseAtomsToWithdraw,
    #[msg("Withdraw: Quote atoms to withdraw exceeds the record")]
    ExcessiveQuoteAtomsToWithdraw,
    #[msg("Withdraw: Base atoms to withdraw isn't divisible by base lot size")]
    InvalidBaseAtomsToWithdraw,
    #[msg("Withdraw: Quote atoms to withdraw isn't divisible by quote lot size")]
    InvalidQuoteAtomsToWithdraw,
    #[msg("Withdraw: No amount to withdraw")]
    ZeroAtomsToWithdraw,
    #[msg("Place limit order: order type must be Limit")]
    InvalidOrderType,
    #[msg("No trader index")]
    NoTraderIndex,
    #[msg("Place limit order: Order data has insufficient funds")]
    OrderDataHasInsufficientFunds,
    #[msg("Book is full already")]
    BookIsFull,
    #[msg("PlaceOrder: Failed")]
    PlaceOrderFailed,
    #[msg("Check: Deposited funds were insufficient to execute the order")]
    InsufficientFundToExecuteOrder,
    #[msg("Fail to get order with the order id")]
    FailToGetOrder,
    #[msg("Fail to cancel order")]
    FailToCancelOrder,
    #[msg("Cancel order: The order can only be cancelled by its owner")]
    NoOwnershipOfTheOrder,
}
