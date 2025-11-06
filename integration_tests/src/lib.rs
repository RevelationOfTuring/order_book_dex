pub mod common;
pub mod params;
pub mod state;
pub mod test_client;

use litesvm::LiteSVM;
use solana_sdk::{
    message::Message, pubkey::Pubkey, signature::Keypair, signer::Signer,
    system_instruction::transfer, transaction::Transaction,
};

use crate::{
    common::helper::*,
    params::{DepositParams, InitializeParams, WithdrawParams},
};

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

    // Error check! todo more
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

#[tokio::test]
async fn test_deposit() {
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

    test_cli
        .initialize(&InitializeParams {
            num_quote_lots_per_quote_unit: 10000,
            tick_size_in_quote_lots_per_base_unit: 10000,
            num_base_lots_per_base_unit: 1000,
            maker_fee_bps: 10,
            taker_fee_bps: 20,
            fee_collector: test_cli.admin,
        })
        .unwrap();

    let base_vault_bal_before = test_cli.get_base_vault_balance();
    let quote_vault_bal_before = test_cli.get_quote_vault_balance();
    let current_user_base_ata_balance_before = test_cli.get_current_user_base_ata_balance();
    let current_user_quote_ata_balance_before = test_cli.get_current_user_quote_ata_balance();

    let params = DepositParams {
        quote_atoms_to_deposit: 200,
        base_atoms_to_deposit: 10_000_000,
    };

    test_cli.deposit(&params).unwrap();
    let state = test_cli.get_state();
    let trader_account = test_cli.get_trader_account();
    assert_eq!(trader_account.base_lots_locked, 0);
    assert_eq!(trader_account.quote_lots_locked, 0);
    assert_eq!(
        trader_account.base_lots_free,
        params.base_atoms_to_deposit / state.base_lot_size
    );
    assert_eq!(
        trader_account.quote_lots_free,
        params.quote_atoms_to_deposit / state.quote_lot_size
    );

    assert_eq!(
        test_cli.get_base_vault_balance() - base_vault_bal_before,
        params.base_atoms_to_deposit
    );
    assert_eq!(
        test_cli.get_quote_vault_balance() - quote_vault_bal_before,
        params.quote_atoms_to_deposit
    );
    assert_eq!(
        current_user_base_ata_balance_before - test_cli.get_current_user_base_ata_balance(),
        params.base_atoms_to_deposit
    );
    assert_eq!(
        current_user_quote_ata_balance_before - test_cli.get_current_user_quote_ata_balance(),
        params.quote_atoms_to_deposit
    );

    // Error check! todo more
    let wrong_params = DepositParams {
        quote_atoms_to_deposit: 0,
        base_atoms_to_deposit: 0,
    };
    let err = test_cli.deposit(&wrong_params).unwrap_err();
    assert_err_code(err, 6010);
}

#[tokio::test]
async fn test_withdraw() {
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

    test_cli
        .initialize(&InitializeParams {
            num_quote_lots_per_quote_unit: 10000,
            tick_size_in_quote_lots_per_base_unit: 10000,
            num_base_lots_per_base_unit: 1000,
            maker_fee_bps: 10,
            taker_fee_bps: 20,
            fee_collector: test_cli.admin,
        })
        .unwrap();

    test_cli
        .deposit(&DepositParams {
            quote_atoms_to_deposit: 2000,
            base_atoms_to_deposit: 10_000_000,
        })
        .unwrap();

    let base_vault_bal_before = test_cli.get_base_vault_balance();
    let quote_vault_bal_before = test_cli.get_quote_vault_balance();
    let current_user_base_ata_balance_before = test_cli.get_current_user_base_ata_balance();
    let current_user_quote_ata_balance_before = test_cli.get_current_user_quote_ata_balance();

    let params = WithdrawParams {
        quote_atoms_to_withdraw: 0,
        base_atoms_to_withdraw: 5_000_000,
    };

    test_cli.withdraw(&params).unwrap();

    let state = test_cli.get_state();
    let trader_account = test_cli.get_trader_account();
    assert_eq!(trader_account.base_lots_locked, 0);
    assert_eq!(trader_account.quote_lots_locked, 0);
    assert_eq!(
        trader_account.base_lots_free,
        (10_000_000 - params.base_atoms_to_withdraw) / state.base_lot_size
    );
    assert_eq!(
        trader_account.quote_lots_free,
        (2000 - params.quote_atoms_to_withdraw) / state.quote_lot_size
    );

    assert_eq!(
        base_vault_bal_before - test_cli.get_base_vault_balance(),
        params.base_atoms_to_withdraw
    );
    assert_eq!(
        quote_vault_bal_before - test_cli.get_quote_vault_balance(),
        params.quote_atoms_to_withdraw
    );
    assert_eq!(
        test_cli.get_current_user_base_ata_balance() - current_user_base_ata_balance_before,
        params.base_atoms_to_withdraw
    );
    assert_eq!(
        test_cli.get_current_user_quote_ata_balance() - current_user_quote_ata_balance_before,
        params.quote_atoms_to_withdraw
    );

    // Error check! todo more
    let wrong_params = WithdrawParams {
        quote_atoms_to_withdraw: 0,
        base_atoms_to_withdraw: 0,
    };
    let err = test_cli.withdraw(&wrong_params).unwrap_err();
    assert_err_code(err, 6015);
}

#[tokio::test]
async fn test_place_limit_order() {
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

    test_cli
        .initialize(&InitializeParams {
            // quote lots = 10^(5-1)=10^4
            num_quote_lots_per_quote_unit: 100000,
            // tick size = 10^4
            tick_size_in_quote_lots_per_base_unit: 1000,
            // base lots = 10^(9-3)=10^6
            num_base_lots_per_base_unit: 1000,
            maker_fee_bps: 0,
            taker_fee_bps: 10,
            fee_collector: test_cli.admin,
        })
        .unwrap();

    dbg!(test_cli.get_state());

    test_cli
        .deposit(&DepositParams {
            quote_atoms_to_deposit: 1000 * 10u64.pow(quote_decimal),
            base_atoms_to_deposit: 100 * 10u64.pow(base_decimal),
        })
        .unwrap();

    // Place the first bid order
    test_cli
        .place_limit_order(state::Side::Bid, 100.5, 0.5)
        .unwrap();

    let (asks, mut bids) = test_cli.get_books();
    assert_eq!(asks.len(), 0);
    assert_eq!(bids.len(), 1);
    let (p_in_tks, n_base_lots) =
        test_cli.get_price_in_ticks_and_num_base_lots_from_dollar(100.5, 0.5);
    let (o_id, o) = bids.get_min().unwrap();
    assert_eq!(o_id.price_in_ticks, p_in_tks);
    assert_eq!(o_id.order_sequence_number, !1);
    assert_eq!(o.num_base_lots, n_base_lots);
    assert_eq!(test_cli.get_state().order_sequence_number, 2);

    // Place the second bid order
    test_cli
        .place_limit_order(state::Side::Bid, 101.5, 0.3)
        .unwrap();

    let (asks, mut bids) = test_cli.get_books();
    assert_eq!(asks.len(), 0);
    assert_eq!(bids.len(), 2);
    let (p_in_tks, n_base_lots) =
        test_cli.get_price_in_ticks_and_num_base_lots_from_dollar(101.5, 0.3);
    let (o_id, o) = bids.get_min().unwrap();
    assert_eq!(o_id.price_in_ticks, p_in_tks);
    assert_eq!(o_id.order_sequence_number, !2);
    assert_eq!(o.num_base_lots, n_base_lots);
    assert_eq!(test_cli.get_state().order_sequence_number, 3);

    // Place the first ask order
    test_cli
        .place_limit_order(state::Side::Ask, 111.1, 0.1)
        .unwrap();

    let (mut asks, bids) = test_cli.get_books();
    assert_eq!(asks.len(), 1);
    assert_eq!(bids.len(), 2);
    let (p_in_tks, n_base_lots) =
        test_cli.get_price_in_ticks_and_num_base_lots_from_dollar(111.1, 0.1);
    let (o_id, o) = asks.get_min().unwrap();
    assert_eq!(o_id.price_in_ticks, p_in_tks);
    assert_eq!(o_id.order_sequence_number, 3);
    assert_eq!(o.num_base_lots, n_base_lots);
    assert_eq!(test_cli.get_state().order_sequence_number, 4);

    // Place an ask order to match partially
    test_cli
        .place_limit_order(state::Side::Ask, 1.0, 0.2)
        .unwrap();

    let (asks, mut bids) = test_cli.get_books();
    assert_eq!(asks.len(), 1);
    assert_eq!(bids.len(), 2);
    let (p_in_tks, n_base_lots) =
        test_cli.get_price_in_ticks_and_num_base_lots_from_dollar(101.5, 0.1); // 0.1 = 0.3-0.2(partially match)
    let (o_id, o) = bids.get_min().unwrap();
    assert_eq!(o_id.price_in_ticks, p_in_tks);
    assert_eq!(o.num_base_lots, n_base_lots);
    assert_eq!(test_cli.get_state().order_sequence_number, 4);

    // Place an ask order to match fully
    test_cli
        .place_limit_order(state::Side::Ask, 1.0, 0.1)
        .unwrap();

    let (asks, mut bids) = test_cli.get_books();
    assert_eq!(asks.len(), 1);
    // the aggressive order is fully matched
    assert_eq!(bids.len(), 1);
    // original buy 2 -> buy 1
    let (p_in_tks, n_base_lots) =
        test_cli.get_price_in_ticks_and_num_base_lots_from_dollar(100.5, 0.5);
    let (o_id, o) = bids.get_min().unwrap();
    assert_eq!(o_id.price_in_ticks, p_in_tks);
    assert_eq!(o.num_base_lots, n_base_lots);
    assert_eq!(test_cli.get_state().order_sequence_number, 4);
}

#[tokio::test]
async fn test_cancel_order() {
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

    test_cli
        .initialize(&InitializeParams {
            // quote lots = 10^(5-1)=10^4
            num_quote_lots_per_quote_unit: 100000,
            // tick size = 10^4
            tick_size_in_quote_lots_per_base_unit: 1000,
            // base lots = 10^(9-3)=10^6
            num_base_lots_per_base_unit: 1000,
            maker_fee_bps: 0,
            taker_fee_bps: 10,
            fee_collector: test_cli.admin,
        })
        .unwrap();

    dbg!(test_cli.get_state());

    test_cli
        .deposit(&DepositParams {
            quote_atoms_to_deposit: 1000 * 10u64.pow(quote_decimal),
            base_atoms_to_deposit: 100 * 10u64.pow(base_decimal),
        })
        .unwrap();

    // Place the first bid order
    test_cli
        .place_limit_order(state::Side::Bid, 100.5, 0.5)
        .unwrap();
    let order_sequence_num_1 = !1;

    // Place the second bid order
    test_cli
        .place_limit_order(state::Side::Bid, 101.5, 0.3)
        .unwrap();
    let order_sequence_num_2 = !2;

    // Place the first ask order
    test_cli
        .place_limit_order(state::Side::Ask, 111.1, 0.1)
        .unwrap();
    let order_sequence_num_3 = 3;

    // Place an ask order to match partially
    test_cli
        .place_limit_order(state::Side::Ask, 1.0, 0.2)
        .unwrap();

    let (asks, bids) = test_cli.get_books();
    assert_eq!(asks.len(), 1);
    assert_eq!(bids.len(), 2);

    // Error: only owner can cancel the order
    test_cli.set_current_user_index(1);
    test_cli
        .deposit(&DepositParams {
            quote_atoms_to_deposit: 1000 * 10u64.pow(quote_decimal),
            base_atoms_to_deposit: 100 * 10u64.pow(base_decimal),
        })
        .unwrap();
    let err = test_cli
        .cancel_order(state::Side::Bid, 100.5, order_sequence_num_1)
        .unwrap_err();
    assert_err_code(err, 6024);

    // Cancel the first bid order
    test_cli.set_current_user_index(0);
    test_cli
        .cancel_order(state::Side::Bid, 100.5, order_sequence_num_1)
        .unwrap();

    let (asks, bids) = test_cli.get_books();
    assert_eq!(asks.len(), 1);
    assert_eq!(bids.len(), 1);

    // Cancel the second bid order
    test_cli
        .cancel_order(state::Side::Bid, 101.5, order_sequence_num_2)
        .unwrap();

    let (asks, bids) = test_cli.get_books();
    assert_eq!(asks.len(), 1);
    assert_eq!(bids.len(), 0);

    // Cancel the only ask order
    test_cli
        .cancel_order(state::Side::Ask, 111.1, order_sequence_num_3)
        .unwrap();

    let (asks, bids) = test_cli.get_books();
    assert_eq!(asks.len(), 0);
    assert_eq!(bids.len(), 0);
}
