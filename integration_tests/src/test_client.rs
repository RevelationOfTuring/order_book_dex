use crate::{
    common::helper::*,
    params::{CancelOrderParams, DepositParams, InitializeParams, WithdrawParams},
    state::{OrderData, OrderTree, Side, State, TraderAccount, TraderTree},
};
use anchor_lang::{AnchorDeserialize, AnchorSerialize};
#[allow(unused_imports)]
use anchor_spl::{token::ID as TOKEN_PROGRAM_ID, token_2022::ID as TOKEN_2022_PROGRAM_ID};
use bytemuck::try_from_bytes;
use litesvm::{LiteSVM, types::TransactionResult};
use num_bigint::BigInt;
use num_traits::{FromPrimitive, ToPrimitive};
use order_book_dex::{ANCHOR_DISCRIMINATOR, ID, ORDER_TREE_MAX_SIZE, TRADER_TREE_MAX_SIZE};

#[allow(deprecated)]
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    system_program,
    transaction::Transaction,
};
const INIT_SOL_BAL: u64 = 1_000_000_000_000;

pub struct TestClient {
    pub svm: LiteSVM,
    pub admin_kepair: Keypair,
    pub admin: Pubkey,
    pub users_keypairs: Vec<Keypair>,
    pub users: Vec<Pubkey>,
    current_user_index: usize,
    pub testing_program_id: Pubkey,
    pub mint_base: Pubkey,
    pub mint_quote: Pubkey,
    pub atas_base: Vec<Pubkey>,
    pub atas_quote: Vec<Pubkey>,
    // pda
    pub state: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub base_vault_bump: u8,
    pub quote_vault_bump: u8,

    // tree
    pub asks: Pubkey,
    pub bids: Pubkey,
    pub traders: Pubkey,
}

impl TestClient {
    pub fn new(users_num: u8) -> Self {
        let (mut pubkeys, mut keypairs): (Vec<Pubkey>, Vec<Keypair>) = (0..=users_num)
            .map(|_| {
                let keypair = Keypair::new();
                (keypair.pubkey(), keypair)
            })
            .unzip();

        Self {
            svm: LiteSVM::new(),
            admin_kepair: keypairs.remove(0),
            admin: pubkeys.remove(0),
            users_keypairs: keypairs,
            users: pubkeys,
            testing_program_id: ID,
            mint_base: Pubkey::default(),
            mint_quote: Pubkey::default(),
            atas_base: Vec::new(),
            atas_quote: Vec::new(),
            current_user_index: 0,
            base_vault: Pubkey::default(),
            quote_vault: Pubkey::default(),
            state: Pubkey::default(),
            asks: Pubkey::default(),
            bids: Pubkey::default(),
            traders: Pubkey::default(),
            base_vault_bump: 0,
            quote_vault_bump: 0,
        }
    }

    pub fn setup_env(
        &mut self,
        base_mint_decimal: u8,
        quote_mint_decimal: u8,
        init_user_base_bal: u64,
        init_user_quote_bal: u64,
    ) {
        // deploy program
        self.svm
            .add_program_from_file(
                self.testing_program_id,
                "../order_book_dex/target/deploy/order_book_dex.so",
            )
            .unwrap();

        self.svm.airdrop(&self.admin, INIT_SOL_BAL).unwrap();
        self.users
            .iter()
            .for_each(|p| _ = self.svm.airdrop(p, INIT_SOL_BAL).unwrap());

        // cal pda
        (self.state, _) = Pubkey::find_program_address(&[b"state"], &self.testing_program_id);
        (self.base_vault, self.base_vault_bump) =
            Pubkey::find_program_address(&[b"base_vault"], &self.testing_program_id);
        (self.quote_vault, self.quote_vault_bump) =
            Pubkey::find_program_address(&[b"quote_vault"], &self.testing_program_id);

        // create 3 trees accounts
        self.asks = create_common_account(
            &mut self.svm,
            ANCHOR_DISCRIMINATOR + 32 + 64 * ORDER_TREE_MAX_SIZE,
            &self.testing_program_id,
            &self.admin_kepair,
        );
        println!("Create asks account: {}", self.asks);
        self.bids = create_common_account(
            &mut self.svm,
            ANCHOR_DISCRIMINATOR + 32 + 64 * ORDER_TREE_MAX_SIZE,
            &self.testing_program_id,
            &self.admin_kepair,
        );
        println!("Create bids account: {}", self.bids);
        self.traders = create_common_account(
            &mut self.svm,
            ANCHOR_DISCRIMINATOR + 32 + 80 * TRADER_TREE_MAX_SIZE,
            &self.testing_program_id,
            &self.admin_kepair,
        );
        println!("Create traders account: {}", self.traders);

        // create base & quote mint
        self.mint_base = create_token_mint(
            &mut self.svm,
            base_mint_decimal,
            &self.admin_kepair,
            &self.admin,
        );
        self.mint_quote = create_token_mint(
            &mut self.svm,
            quote_mint_decimal,
            &self.admin_kepair,
            &self.admin,
        );

        // create base ata & quote ata for each user
        (self.atas_base, self.atas_quote) = self
            .users
            .iter()
            .map(|pk| {
                (
                    create_ata(&mut self.svm, &self.admin_kepair, pk, &self.mint_base),
                    create_ata(&mut self.svm, &self.admin_kepair, pk, &self.mint_quote),
                )
            })
            .unzip();

        // mint to base & quote
        mint_to_token(
            &mut self.svm,
            &self.mint_base,
            &self.atas_base,
            &self.admin_kepair,
            &vec![init_user_base_bal; self.users.len()],
        );
        mint_to_token(
            &mut self.svm,
            &self.mint_quote,
            &self.atas_quote,
            &self.admin_kepair,
            &vec![init_user_quote_bal; self.users.len()],
        );
    }

    pub fn set_current_user_index(&mut self, index: usize) {
        self.current_user_index = index;
    }

    pub fn get_state(&self) -> State {
        let data = &mut &self.svm.get_account(&self.state).unwrap().data[ANCHOR_DISCRIMINATOR..];
        State::deserialize(data).unwrap()
    }

    // program functions
    pub fn initialize(&mut self, params: &InitializeParams) -> TransactionResult {
        let discriminator = generate_discriminator("initialize");

        let mut data = Vec::new();
        data.extend_from_slice(&discriminator);
        params.serialize(&mut data).unwrap();

        let account_meta = vec![
            AccountMeta::new(self.admin, true),
            AccountMeta::new(self.state, false),
            AccountMeta::new_readonly(self.mint_base, false),
            AccountMeta::new_readonly(self.mint_quote, false),
            AccountMeta::new(self.base_vault, false),
            AccountMeta::new(self.quote_vault, false),
            AccountMeta::new(self.asks, false),
            AccountMeta::new(self.bids, false),
            AccountMeta::new(self.traders, false),
            AccountMeta::new_readonly(system_program::ID, false),
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        ];

        let ix = Instruction {
            program_id: self.testing_program_id,
            accounts: account_meta,
            data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[ix],
            Some(&self.admin),
            &[&self.admin_kepair],
            self.svm.latest_blockhash(),
        );

        self.svm.send_transaction(tx)
    }

    #[inline(always)]
    pub fn current_signer(&self) -> &Pubkey {
        &self.users[self.current_user_index]
    }

    #[inline(always)]
    pub fn current_signer_keypair(&self) -> &Keypair {
        &self.users_keypairs[self.current_user_index]
    }

    #[inline(always)]
    pub fn current_user_base_ata(&self) -> &Pubkey {
        &self.atas_base[self.current_user_index]
    }

    #[inline(always)]
    pub fn current_user_quote_ata(&self) -> &Pubkey {
        &self.atas_quote[self.current_user_index]
    }

    pub fn get_base_vault_balance(&self) -> u64 {
        check_atas_balance(&self.svm, &[self.base_vault])[0]
    }

    pub fn get_quote_vault_balance(&self) -> u64 {
        check_atas_balance(&self.svm, &[self.quote_vault])[0]
    }

    pub fn get_current_user_base_ata_balance(&self) -> u64 {
        check_atas_balance(&self.svm, &[*self.current_user_base_ata()])[0]
    }

    pub fn get_current_user_quote_ata_balance(&self) -> u64 {
        check_atas_balance(&self.svm, &[*self.current_user_quote_ata()])[0]
    }

    pub fn get_trader_account(&self) -> TraderAccount {
        let data = &mut &self.svm.get_account(&self.traders).unwrap().data[ANCHOR_DISCRIMINATOR..];
        let traders: &TraderTree = try_from_bytes(data).unwrap();
        let trader_index = traders.get_trader_index(self.current_signer()).unwrap();
        *traders.get_trader_account_from_trader_index(trader_index)
    }

    pub fn get_books(&self) -> (OrderTree, OrderTree) {
        let data_asks =
            &mut &self.svm.get_account(&self.asks).unwrap().data[ANCHOR_DISCRIMINATOR..];
        let asks: OrderTree = *try_from_bytes(data_asks).unwrap();
        let data_bids =
            &mut &self.svm.get_account(&self.bids).unwrap().data[ANCHOR_DISCRIMINATOR..];
        let bids: OrderTree = *try_from_bytes(data_bids).unwrap();
        (asks, bids)
    }

    // Assume to buy 2.5 sol with 100.5u/sol
    pub fn get_price_in_ticks_and_num_base_lots_from_dollar(
        &self,
        // 100.5
        dollar_price: f64,
        // 2.5
        base_amount_without_decimal: f64,
    ) -> (u64, u64) {
        let state = self.get_state();
        let num_quote_lots_b = BigInt::from_f64(
            dollar_price
                * 10u64.pow(state.quote_decimal as u32) as f64
                * base_amount_without_decimal,
        )
        .unwrap()
            / BigInt::from(state.quote_lot_size);
        let num_base_lots =
            (base_amount_without_decimal * state.num_base_lots_per_base_unit as f64) as u64;
        let price_in_ticks = num_quote_lots_b * state.num_base_lots_per_base_unit
            / num_base_lots
            / state.tick_size_in_quote_lots_per_base_unit;
        (price_in_ticks.to_u64().unwrap(), num_base_lots)
    }

    pub fn deposit(&mut self, params: &DepositParams) -> TransactionResult {
        let discriminator = generate_discriminator("deposit");

        let mut data = Vec::new();
        data.extend_from_slice(&discriminator);
        params.serialize(&mut data).unwrap();

        let account_meta = vec![
            AccountMeta::new(*self.current_signer(), true),
            AccountMeta::new_readonly(self.state, false),
            AccountMeta::new_readonly(self.mint_base, false),
            AccountMeta::new_readonly(self.mint_quote, false),
            AccountMeta::new(*self.current_user_base_ata(), false),
            AccountMeta::new(*self.current_user_quote_ata(), false),
            AccountMeta::new(self.base_vault, false),
            AccountMeta::new(self.quote_vault, false),
            AccountMeta::new(self.traders, false),
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        ];

        let ix = Instruction {
            program_id: self.testing_program_id,
            accounts: account_meta,
            data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[ix],
            Some(self.current_signer()),
            &[self.current_signer_keypair()],
            self.svm.latest_blockhash(),
        );

        self.svm.send_transaction(tx)
    }

    pub fn withdraw(&mut self, params: &WithdrawParams) -> TransactionResult {
        let discriminator = generate_discriminator("withdraw");

        let mut data = Vec::new();
        data.extend_from_slice(&discriminator);
        params.serialize(&mut data).unwrap();

        let account_meta = vec![
            AccountMeta::new(*self.current_signer(), true),
            AccountMeta::new_readonly(self.state, false),
            AccountMeta::new_readonly(self.mint_base, false),
            AccountMeta::new_readonly(self.mint_quote, false),
            AccountMeta::new(*self.current_user_base_ata(), false),
            AccountMeta::new(*self.current_user_quote_ata(), false),
            AccountMeta::new(self.base_vault, false),
            AccountMeta::new(self.quote_vault, false),
            AccountMeta::new(self.traders, false),
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        ];

        let ix = Instruction {
            program_id: self.testing_program_id,
            accounts: account_meta,
            data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[ix],
            Some(self.current_signer()),
            &[self.current_signer_keypair()],
            self.svm.latest_blockhash(),
        );

        self.svm.send_transaction(tx)
    }

    pub fn place_limit_order(
        &mut self,
        side: Side,
        // 100.5
        dollar_price: f64,
        // 2.5
        base_amount_without_decimal: f64,
    ) -> TransactionResult {
        let discriminator = generate_discriminator("place_limit_order");
        let (price_in_ticks, num_base_lots) = self
            .get_price_in_ticks_and_num_base_lots_from_dollar(
                dollar_price,
                base_amount_without_decimal,
            );

        let order_data = OrderData::Limit {
            side,
            price_in_ticks,
            num_base_lots,
            last_valid_slot: None,
            last_valid_unix_timestamp_in_seconds: None,
        };

        let mut data = Vec::new();
        data.extend_from_slice(&discriminator);
        order_data.serialize(&mut data).unwrap();

        let account_meta = vec![
            AccountMeta::new(*self.current_signer(), true),
            AccountMeta::new(self.state, false),
            AccountMeta::new(self.asks, false),
            AccountMeta::new(self.bids, false),
            AccountMeta::new(self.traders, false),
        ];

        let ix = Instruction {
            program_id: self.testing_program_id,
            accounts: account_meta,
            data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[ix],
            Some(self.current_signer()),
            &[self.current_signer_keypair()],
            self.svm.latest_blockhash(),
        );

        self.svm.send_transaction(tx)
    }

    pub fn cancel_order(
        &mut self,
        side: Side,
        dollar_price: f64,
        order_sequence_number: u64,
    ) -> TransactionResult {
        let discriminator = generate_discriminator("cancel_order");
        let (price_in_ticks, _) =
            self.get_price_in_ticks_and_num_base_lots_from_dollar(dollar_price, 1.0);

        let params = CancelOrderParams {
            side,
            price_in_ticks,
            order_sequence_number,
        };

        let mut data = Vec::new();
        data.extend_from_slice(&discriminator);
        params.serialize(&mut data).unwrap();

        let account_meta = vec![
            AccountMeta::new(*self.current_signer(), true),
            AccountMeta::new(self.state, false),
            AccountMeta::new(
                match side {
                    Side::Bid => self.bids,
                    Side::Ask => self.asks,
                },
                false,
            ),
            AccountMeta::new(self.traders, false),
        ];

        let ix = Instruction {
            program_id: self.testing_program_id,
            accounts: account_meta,
            data,
        };

        let tx = Transaction::new_signed_with_payer(
            &[ix],
            Some(self.current_signer()),
            &[self.current_signer_keypair()],
            self.svm.latest_blockhash(),
        );

        self.svm.send_transaction(tx)
    }
}
