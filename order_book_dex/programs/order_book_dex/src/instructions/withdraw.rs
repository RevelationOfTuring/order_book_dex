use anchor_lang::prelude::*;

use crate::{events, utils, DepositOrWithdraw, OrderBookDexErr};

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct WithdrawParams {
    pub quote_atoms_to_withdraw: u64,
    pub base_atoms_to_withdraw: u64,
}

pub fn handle_withdraw(ctx: Context<DepositOrWithdraw>, params: WithdrawParams) -> Result<()> {
    require!(
        params.base_atoms_to_withdraw + params.quote_atoms_to_withdraw != 0,
        OrderBookDexErr::ZeroAtomsToWithdraw
    );
    let state = &ctx.accounts.state;
    let mut trader_tree = ctx.accounts.traders.load_mut()?;
    let user_key = ctx.accounts.user.key;
    let trader_index = trader_tree
        .get_trader_index(user_key)
        .ok_or(OrderBookDexErr::FailToGetTraderIndex)?;
    let user_account = trader_tree.get_trader_account_mut_from_trader_index(trader_index);

    if params.base_atoms_to_withdraw != 0 {
        require!(
            params.base_atoms_to_withdraw % state.base_lot_size == 0,
            OrderBookDexErr::InvalidBaseAtomsToWithdraw
        );
        let withdraw_base_lots = params.base_atoms_to_withdraw / state.base_lot_size;
        require!(
            withdraw_base_lots <= user_account.base_lots_free,
            OrderBookDexErr::ExcessiveBaseAtomsToWithdraw
        );

        user_account.use_free_base_lots(withdraw_base_lots);

        // transfer
        utils::transfer_token_with_signer_and_mint_checked(
            &ctx.accounts.base_vault,
            &ctx.accounts.user_base_account,
            params.base_atoms_to_withdraw,
            &ctx.accounts.base_mint,
            &ctx.accounts.base_vault.to_account_info(),
            &ctx.accounts.token_program,
            &[b"base_vault"],
            state.base_vault_bump,
        )?
    }
    if params.quote_atoms_to_withdraw != 0 {
        require!(
            params.quote_atoms_to_withdraw % state.quote_lot_size == 0,
            OrderBookDexErr::InvalidQuoteAtomsToWithdraw
        );
        let withdraw_quote_lots = params.quote_atoms_to_withdraw / state.quote_lot_size;
        require!(
            withdraw_quote_lots <= user_account.quote_lots_free,
            OrderBookDexErr::ExcessiveQuoteAtomsToWithdraw
        );

        user_account.use_free_quote_lots(withdraw_quote_lots);

        // transfer
        utils::transfer_token_with_signer_and_mint_checked(
            &ctx.accounts.quote_vault,
            &ctx.accounts.user_quote_account,
            params.quote_atoms_to_withdraw,
            &ctx.accounts.quote_mint,
            &ctx.accounts.quote_vault.to_account_info(),
            &ctx.accounts.token_program,
            &[b"quote_vault"],
            state.quote_vault_bump,
        )?
    }

    emit!(events::Withdraw {
        user: *user_key,
        quote_atoms_to_withdraw: params.quote_atoms_to_withdraw,
        base_atoms_to_withdraw: params.base_atoms_to_withdraw,
    });

    Ok(())
}
