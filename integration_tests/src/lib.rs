pub mod common;
pub mod test_client;

use litesvm::LiteSVM;
use solana_sdk::{
    message::Message, pubkey::Pubkey, signature::Keypair, signer::Signer,
    system_instruction::transfer, transaction::Transaction,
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
}
