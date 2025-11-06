use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{events, utils, OrderBookDexErr, State, TraderTree};

#[derive(Accounts)]
pub struct DepositOrWithdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        seeds=[b"state".as_ref()],
        bump,
        has_one=traders,
        has_one=base_mint,
        has_one=quote_mint,
        has_one=base_vault,
        has_one=quote_vault,
    )]
    pub state: Box<Account<'info, State>>,
    // base & quote mint
    pub base_mint: Box<InterfaceAccount<'info, Mint>>,
    pub quote_mint: Box<InterfaceAccount<'info, Mint>>,

    // user base & quote account
    #[account(
        mut,
        token::mint = base_mint
    )]
    pub user_base_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = quote_mint
    )]
    pub user_quote_account: InterfaceAccount<'info, TokenAccount>,
    // base & quote vault
    #[account(
        mut,
        token::mint = base_mint,
    )]
    pub base_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = quote_mint,
    )]
    pub quote_vault: InterfaceAccount<'info, TokenAccount>,
    // trader tree
    #[account(mut)]
    pub traders: AccountLoader<'info, TraderTree>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct DepositParams {
    pub quote_atoms_to_deposit: u64,
    pub base_atoms_to_deposit: u64,
}

pub fn handle_deposit(ctx: Context<DepositOrWithdraw>, params: DepositParams) -> Result<()> {
    require!(
        params.base_atoms_to_deposit + params.quote_atoms_to_deposit != 0,
        OrderBookDexErr::ZeroAtomsToDeposit
    );
    let state = &ctx.accounts.state;
    let mut trader_tree = ctx.accounts.traders.load_mut()?;
    let user_key = ctx.accounts.user.key;
    let trader_index = trader_tree
        .get_trader_index_or_register(user_key)
        .ok_or(OrderBookDexErr::FailToGetTraderIndex)?;
    let user_account = trader_tree.get_trader_account_mut_from_trader_index(trader_index);
    if params.base_atoms_to_deposit != 0 {
        require!(
            params.base_atoms_to_deposit >= state.base_lot_size,
            OrderBookDexErr::LessBaseAtomsToDeposit
        );
        require!(
            params.base_atoms_to_deposit % state.base_lot_size == 0,
            OrderBookDexErr::InvalidBaseAtomsToDepost
        );
        let deposit_base_lots = params.base_atoms_to_deposit / state.base_lot_size;
        user_account.deposit_base_lots(deposit_base_lots);
        // transfer
        utils::transfer_token_with_mint_checked(
            &ctx.accounts.user_base_account,
            &ctx.accounts.base_vault,
            params.base_atoms_to_deposit,
            &ctx.accounts.base_mint,
            &ctx.accounts.user,
            &ctx.accounts.token_program,
        )?
    }
    if params.quote_atoms_to_deposit != 0 {
        require!(
            params.quote_atoms_to_deposit >= state.quote_lot_size,
            OrderBookDexErr::LessQuoteAtomsToDeposit
        );
        require!(
            params.quote_atoms_to_deposit % state.quote_lot_size == 0,
            OrderBookDexErr::InvalidQuoteAtomsToDeposit
        );
        let deposit_quote_lots = params.quote_atoms_to_deposit / state.quote_lot_size;
        user_account.deposit_quote_lots(deposit_quote_lots);
        // transfer
        utils::token_transfer::transfer_token_with_mint_checked(
            &ctx.accounts.user_quote_account,
            &ctx.accounts.quote_vault,
            params.quote_atoms_to_deposit,
            &ctx.accounts.quote_mint,
            &ctx.accounts.user,
            &ctx.accounts.token_program,
        )?
    }

    emit!(events::Deposit {
        user: *user_key,
        quote_atoms_to_deposit: params.quote_atoms_to_deposit,
        base_atoms_to_deposit: params.base_atoms_to_deposit,
    });

    Ok(())
}
