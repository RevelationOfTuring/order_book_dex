use crate::common::helper::*;
use litesvm::LiteSVM;
use solana_sdk::{pubkey::Pubkey, signature::Keypair, signer::Signer};

const INIT_SOL_BAL: u64 = 1_000_000_000_000;

pub struct TestClient {
    pub svm: LiteSVM,
    pub admin_kepair: Keypair,
    pub admin: Pubkey,
    pub users_keypairs: Vec<Keypair>,
    pub users: Vec<Pubkey>,
    current_user_index: u8,
    pub testing_program_id: Pubkey,
    pub mint_base: Pubkey,
    pub mint_quote: Pubkey,
    pub atas_base: Vec<Pubkey>,
    pub atas_quote: Vec<Pubkey>,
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
            testing_program_id: Pubkey::default(),
            mint_base: Pubkey::default(),
            mint_quote: Pubkey::default(),
            atas_base: Vec::new(),
            atas_quote: Vec::new(),
            current_user_index: 0,
        }
    }

    pub fn setup_env(
        &mut self,
        base_mint_decimal: u8,
        quote_mint_decimal: u8,
        init_user_base_bal: u64,
        init_user_quote_bal: u64,
    ) {
        self.svm.airdrop(&self.admin, INIT_SOL_BAL).unwrap();
        self.users
            .iter()
            .for_each(|p| _ = self.svm.airdrop(p, INIT_SOL_BAL).unwrap());

        // create base & quote mint
        self.mint_base = create_token2022_mint(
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
                    create_ata2022(&mut self.svm, &self.admin_kepair, pk, &self.mint_base),
                    create_ata(&mut self.svm, &self.admin_kepair, pk, &self.mint_quote),
                )
            })
            .unzip();

        // mint to base & quote
        mint_to_token2022(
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
}
