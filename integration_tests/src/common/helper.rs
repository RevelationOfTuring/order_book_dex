use std::panic;

use anchor_spl::{
    associated_token::{
        get_associated_token_address, get_associated_token_address_with_program_id,
        spl_associated_token_account::instruction::create_associated_token_account,
    },
    token::{
        spl_token::{
            instruction::{initialize_mint2, mint_to},
            state::Account,
        },
        Mint, ID as TOKEN_PROGRAM_ID,
    },
    token_2022::{
        spl_token_2022::{
            self,
            instruction::{initialize_mint2 as initialize_mint2_2022, mint_to as mint_to_2022},
            state::{Account as Account2022, Mint as Mint2022},
        },
        ID as TOKEN_2022_PROGRAM_ID,
    },
};

use litesvm::LiteSVM;
use solana_sdk::{
    instruction::Instruction, program_pack::Pack, pubkey::Pubkey, rent::Rent, signature::Keypair,
    signer::Signer, system_instruction::create_account, transaction::Transaction,
};

pub fn create_token_mint(
    svm: &mut LiteSVM,
    decimal: u8,
    payer_k: &Keypair,
    authority: &Pubkey,
) -> Pubkey {
    let mint_k = Keypair::new();
    let mint = mint_k.pubkey();
    let payer = payer_k.pubkey();

    // create account for mint
    let rent = Rent::default();
    let mint_space = Mint::LEN;
    let create_account_ix = create_account(
        &payer,
        &mint,
        rent.minimum_balance(mint_space),
        mint_space as u64,
        &TOKEN_PROGRAM_ID,
    );
    let initialize_mint2_ix =
        initialize_mint2(&TOKEN_PROGRAM_ID, &mint, authority, None, decimal).unwrap();
    let tx = Transaction::new_signed_with_payer(
        &[create_account_ix, initialize_mint2_ix],
        Some(&payer),
        &[&payer_k, &mint_k],
        svm.latest_blockhash(),
    );

    svm.send_transaction(tx).unwrap();
    println!("Create a token mint: {}", mint);
    mint
}

pub fn create_token2022_mint(
    svm: &mut LiteSVM,
    decimal: u8,
    payer_k: &Keypair,
    authority: &Pubkey,
) -> Pubkey {
    let mint_k = Keypair::new();
    let mint = mint_k.pubkey();
    let payer = payer_k.pubkey();

    // create account for mint
    let rent = Rent::default();
    let mint_space = Mint2022::LEN;
    let create_account_ix = create_account(
        &payer,
        &mint,
        rent.minimum_balance(mint_space),
        mint_space as u64,
        &TOKEN_2022_PROGRAM_ID,
    );
    let initialize_mint2_ix =
        initialize_mint2_2022(&TOKEN_2022_PROGRAM_ID, &mint, authority, None, decimal).unwrap();
    let tx = Transaction::new_signed_with_payer(
        &[create_account_ix, initialize_mint2_ix],
        Some(&payer),
        &[&payer_k, &mint_k],
        svm.latest_blockhash(),
    );

    svm.send_transaction(tx).unwrap();
    println!("Create a token 2022 mint: {}", mint);
    mint
}

pub fn create_ata2022(
    svm: &mut LiteSVM,
    payer_k: &Keypair,
    owner: &Pubkey,
    mint_2022: &Pubkey,
) -> Pubkey {
    let payer = payer_k.pubkey();
    let ata_2022 =
        get_associated_token_address_with_program_id(owner, mint_2022, &TOKEN_2022_PROGRAM_ID);
    let ix = create_associated_token_account(&payer, owner, mint_2022, &TOKEN_2022_PROGRAM_ID);
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer),
        &[&payer_k],
        svm.latest_blockhash(),
    );

    svm.send_transaction(tx).unwrap();
    println!("Create ata 2022 for {}: {}", owner, ata_2022);
    ata_2022
}

pub fn create_ata(svm: &mut LiteSVM, payer_k: &Keypair, owner: &Pubkey, mint: &Pubkey) -> Pubkey {
    let payer = payer_k.pubkey();
    let ata = get_associated_token_address(owner, mint);
    let ix = create_associated_token_account(&payer, owner, mint, &TOKEN_PROGRAM_ID);
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer),
        &[&payer_k],
        svm.latest_blockhash(),
    );

    svm.send_transaction(tx).unwrap();
    println!("Create ata for {}: {}", owner, ata);
    ata
}

pub fn mint_to_token2022(
    svm: &mut LiteSVM,
    mint_2022: &Pubkey,
    atas: &[Pubkey],
    mint_authority_k: &Keypair,
    amounts: &[u64],
) {
    assert_eq!(
        atas.len(),
        amounts.len(),
        "The lengths of atas and amounts aren't equal"
    );
    let mint_authority = mint_authority_k.pubkey();
    let ixs: Vec<Instruction> = atas
        .iter()
        .zip(amounts)
        .map(|(ata, &amount)| {
            mint_to_2022(
                &TOKEN_2022_PROGRAM_ID,
                mint_2022,
                ata,
                &mint_authority,
                &[],
                amount,
            )
            .unwrap()
        })
        .collect();

    let tx = Transaction::new_signed_with_payer(
        &ixs,
        Some(&mint_authority),
        &[mint_authority_k],
        svm.latest_blockhash(),
    );

    svm.send_transaction(tx).unwrap();

    atas.iter()
        .zip(amounts)
        .for_each(|(ata, &amount)| println!("Mint token 2022 {} to {}", ata, amount));
}

pub fn mint_to_token(
    svm: &mut LiteSVM,
    mint: &Pubkey,
    atas: &[Pubkey],
    mint_authority_k: &Keypair,
    amounts: &[u64],
) {
    assert_eq!(
        atas.len(),
        amounts.len(),
        "The lengths of atas and amounts aren't equal"
    );
    let mint_authority = mint_authority_k.pubkey();
    let ixs: Vec<Instruction> = atas
        .iter()
        .zip(amounts)
        .map(|(ata, &amount)| {
            mint_to(&TOKEN_PROGRAM_ID, mint, ata, &mint_authority, &[], amount).unwrap()
        })
        .collect();

    let tx = Transaction::new_signed_with_payer(
        &ixs,
        Some(&mint_authority),
        &[mint_authority_k],
        svm.latest_blockhash(),
    );

    svm.send_transaction(tx).unwrap();
    atas.iter()
        .zip(amounts)
        .for_each(|(ata, &amount)| println!("Mint token {} to {}", ata, amount));
}

pub fn check_atas_balance(svm: &LiteSVM, atas: &[Pubkey]) -> Vec<u64> {
    atas.iter()
        .map(|ata| {
            let account = svm.get_account(ata).unwrap();
            match account.owner {
                TOKEN_2022_PROGRAM_ID => {
                    Account2022::unpack(&account.data[..spl_token_2022::state::Account::LEN])
                        .map(|acc| acc.amount)
                        .unwrap()
                }

                TOKEN_PROGRAM_ID => Account::unpack(&account.data)
                    .map(|acc| acc.amount)
                    .unwrap(),
                _ => panic!("Invalid owner of ata"),
            }
        })
        .collect()
}

pub fn check_sol_balance(svm: &LiteSVM, pks: &[Pubkey]) -> Vec<u64> {
    pks.iter()
        .map(|p: &Pubkey| svm.get_balance(p).unwrap())
        .collect()
}
