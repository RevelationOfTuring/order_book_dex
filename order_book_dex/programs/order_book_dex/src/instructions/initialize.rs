use crate::{OrderBookDexErr, OrderTree, State, TraderTree};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
use std::mem::size_of;

pub const ANCHOR_DISCRIMINATOR: usize = 8;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account[mut]]
    pub admin: Signer<'info>,
    // global setting
    #[account(
        init,
        payer=admin,
        space=ANCHOR_DISCRIMINATOR+size_of::<State>(),
        seeds=[b"state".as_ref()],
        bump,
        )]
    pub state: Box<Account<'info, State>>,

    // base & quote mint
    #[account(
        constraint=base_mint.key()!=quote_mint.key()
    )]
    pub base_mint: Box<InterfaceAccount<'info, Mint>>,
    pub quote_mint: Box<InterfaceAccount<'info, Mint>>,

    // base & quote vault
    #[account(
        init,
        payer=admin,
        seeds=[b"base_vault"],
        bump,
        token::mint=base_mint,
        token::authority=base_vault,
        token::token_program=token_program,
    )]
    pub base_vault: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        init,
        payer=admin,
        seeds=[b"quote_vault"],
        bump,
        token::mint=quote_mint,
        token::authority=quote_vault,
        token::token_program=token_program,
    )]
    pub quote_vault: Box<InterfaceAccount<'info, TokenAccount>>,

    // asks & bids & traders
    #[account(zero)]
    pub asks: AccountLoader<'info, OrderTree>,
    #[account(zero)]
    pub bids: AccountLoader<'info, OrderTree>,
    #[account(zero)]
    pub traders: AccountLoader<'info, TraderTree>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitializeParams {
    // how many lots does a unit quote have
    pub num_quote_lots_per_quote_unit: u64,
    pub tick_size_in_quote_lots_per_base_unit: u64,
    pub num_base_lots_per_base_unit: u64,
    pub maker_fee_bps: u16,
    pub taker_fee_bps: u16,
    pub fee_collector: Pubkey,
}

impl InitializeParams {
    pub fn validate(
        &self,
        base_mint_decimals: u32,
        quote_mint_decimals: u32,
    ) -> Result<(u64, u64, u64)> {
        require!(
            self.maker_fee_bps <= 1000,
            OrderBookDexErr::InvalidMakerFeeBps
        );
        require!(
            self.taker_fee_bps <= 1000,
            OrderBookDexErr::InvalidMakerFeeBps
        );

        // Check num_base_lots_per_base_unit & num_quote_lots_per_quote_unit
        let base_atoms_per_base_unit = 10u64.pow(base_mint_decimals);
        let quote_atoms_per_quote_unit = 10u64.pow(quote_mint_decimals);
        require!(
            base_atoms_per_base_unit % self.num_base_lots_per_base_unit == 0,
            OrderBookDexErr::InvalidNumBaseLots,
        );
        require!(
            quote_atoms_per_quote_unit % self.num_quote_lots_per_quote_unit == 0,
            OrderBookDexErr::InvalidNumQuoteLots,
        );

        // Check tick_size_in_quote_lots_per_base_unit
        require!(
            self.tick_size_in_quote_lots_per_base_unit % self.num_base_lots_per_base_unit == 0,
            OrderBookDexErr::InvalidTickSize
        );

        let quote_lot_size = quote_atoms_per_quote_unit / self.num_quote_lots_per_quote_unit;
        let base_lot_size = base_atoms_per_base_unit / self.num_base_lots_per_base_unit;
        let tick_size_in_quote_atoms_per_base_unit =
            quote_lot_size * self.tick_size_in_quote_lots_per_base_unit;
        Ok((
            tick_size_in_quote_atoms_per_base_unit,
            base_lot_size,
            quote_lot_size,
        ))
    }
}

pub fn handle_initialize(ctx: Context<Initialize>, params: InitializeParams) -> Result<()> {
    let base_mint = &ctx.accounts.base_mint;
    let quote_mint = &ctx.accounts.quote_mint;
    let (tick_size_in_quote_atoms_per_base_unit, base_lot_size, quote_lot_size) =
        params.validate(base_mint.decimals as u32, quote_mint.decimals as u32)?;

    **ctx.accounts.state = State {
        base_decimal: base_mint.decimals,
        quote_decimal: quote_mint.decimals,
        base_vault_bump: ctx.bumps.base_vault,
        quote_vault_bump: ctx.bumps.quote_vault,
        maker_fee_bps: params.maker_fee_bps,
        taker_fee_bps: params.taker_fee_bps,
        base_lot_size,
        quote_lot_size,
        num_base_lots_per_base_unit: params.num_base_lots_per_base_unit,
        tick_size_in_quote_lots_per_base_unit: params.tick_size_in_quote_lots_per_base_unit,
        tick_size_in_quote_atoms_per_base_unit,
        order_sequence_number: 1,
        base_mint: base_mint.key(),
        quote_mint: quote_mint.key(),
        base_vault: ctx.accounts.base_vault.key(),
        quote_vault: ctx.accounts.quote_vault.key(),
        authority: *ctx.accounts.admin.key,
        fee_collector: params.fee_collector,
        asks: ctx.accounts.asks.key(),
        bids: ctx.accounts.bids.key(),
        traders: ctx.accounts.traders.key(),
        _padding: [0u128; 4],
    };

    ctx.accounts.asks.load_init()?.initialize();
    ctx.accounts.bids.load_init()?.initialize();
    ctx.accounts.traders.load_init()?.initialize();

    Ok(())
}
