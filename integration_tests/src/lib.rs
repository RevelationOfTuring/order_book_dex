pub mod common;
pub mod params;
pub mod state;
pub mod test_client;

use litesvm::LiteSVM;
use solana_sdk::{
    message::Message, pubkey::Pubkey, signature::Keypair, signer::Signer,
    system_instruction::transfer, transaction::Transaction,
};

use crate::{common::helper::assert_err_code, params::InitializeParams};

#[tokio::test]
async fn test_minimal_example() {
    let from_k = Keypair::new();
    let from = from_k.pubkey();
    let to = Pubkey::new_unique();
    let mut svm = LiteSVM::new();
    let transaction_metadata = svm.airdrop(&from, 10_000_000).unwrap();
    dbg!(transaction_metadata);
    let ix = transfer(&from, &to, 1024);
    let message = Message::new(&[ix], Some(&from));
    let tx = Transaction::new(&[&from_k], message, svm.latest_blockhash());
    println!(
        "from: {:?}, to: {:?}",
        svm.get_balance(&from),
        svm.get_balance(&to)
    );
    let res = svm.send_transaction(tx).unwrap();
    dbg!(res);
    println!(
        "from: {:?}, to: {:?}",
        svm.get_balance(&from),
        svm.get_balance(&to)
    )
}

#[tokio::test]
async fn test_initialize() {
    let mut test_cli = test_client::TestClient::new(3);

    let base_decimal = 9;
    let quote_decimal = 6;

    let init_user_base_bal = 100 * 10_u64.pow(base_decimal);
    let init_user_quote_bal = 10000 * 10_u64.pow(quote_decimal);
    test_cli.setup_env(
        base_decimal as u8,
        quote_decimal as u8,
        init_user_base_bal,
        init_user_quote_bal,
    );

    // error todo
    let wrong_params = InitializeParams {
        num_quote_lots_per_quote_unit: 10000,
        tick_size_in_quote_lots_per_base_unit: 10000,
        num_base_lots_per_base_unit: 1000,
        maker_fee_bps: 10000,
        taker_fee_bps: 20,
        fee_collector: test_cli.admin,
    };
    let err = test_cli.initialize(&wrong_params).unwrap_err();
    assert_err_code(err, 6000);

    let params = InitializeParams {
        num_quote_lots_per_quote_unit: 10000,
        tick_size_in_quote_lots_per_base_unit: 10000,
        num_base_lots_per_base_unit: 1000,
        maker_fee_bps: 10,
        taker_fee_bps: 20,
        fee_collector: test_cli.admin,
    };

    test_cli.initialize(&params).unwrap();
    let state = test_cli.get_state();
    assert_eq!(state.base_decimal as u32, base_decimal);
    assert_eq!(state.quote_decimal as u32, quote_decimal);
    assert_eq!(state.base_vault_bump, test_cli.base_vault_bump);
    assert_eq!(state.quote_vault_bump, test_cli.quote_vault_bump);
    assert_eq!(state.maker_fee_bps, params.maker_fee_bps);
    assert_eq!(state.taker_fee_bps, params.taker_fee_bps);
    assert_eq!(
        state.base_lot_size,
        10u64.pow(base_decimal) / params.num_base_lots_per_base_unit
    );
    assert_eq!(
        state.quote_lot_size,
        10u64.pow(quote_decimal) / params.num_quote_lots_per_quote_unit
    );
    assert_eq!(
        state.tick_size_in_quote_lots_per_base_unit,
        params.tick_size_in_quote_lots_per_base_unit
    );
    assert_eq!(
        state.tick_size_in_quote_atoms_per_base_unit,
        state.quote_lot_size * state.tick_size_in_quote_lots_per_base_unit
    );
    assert_eq!(state.order_sequence_number, 1);
    assert_eq!(state.base_mint, test_cli.mint_base);
    assert_eq!(state.quote_mint, test_cli.mint_quote);
    assert_eq!(state.base_vault, test_cli.base_vault);
    assert_eq!(state.quote_vault, test_cli.quote_vault);
    assert_eq!(state.authority, test_cli.admin);
    assert_eq!(state.fee_collector, test_cli.admin);
    assert_eq!(state.asks, test_cli.asks);
    assert_eq!(state.bids, test_cli.bids);
    assert_eq!(state.traders, test_cli.traders);
}
