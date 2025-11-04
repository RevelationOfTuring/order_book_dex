use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

pub fn transfer_token_with_mint_checked<'info>(
    from: &InterfaceAccount<'info, TokenAccount>,
    to: &InterfaceAccount<'info, TokenAccount>,
    amount: u64,
    mint: &InterfaceAccount<'info, Mint>,
    authority: &Signer<'info>,
    token_program: &Interface<'info, TokenInterface>,
) -> Result<()> {
    let accounts_required = TransferChecked {
        from: from.to_account_info(),
        mint: mint.to_account_info(),
        to: to.to_account_info(),
        authority: authority.to_account_info(),
    };

    let cpi_context = CpiContext::new(token_program.to_account_info(), accounts_required);
    transfer_checked(cpi_context, amount, mint.decimals)
}

// Transfer from vault
pub fn transfer_token_with_signer_and_mint_checked<'info>(
    // pda
    from: &InterfaceAccount<'info, TokenAccount>,
    to: &InterfaceAccount<'info, TokenAccount>,
    amount: u64,
    mint: &InterfaceAccount<'info, Mint>,
    authority: &AccountInfo<'info>,
    token_program: &Interface<'info, TokenInterface>,
    pda_seeds: &[&[u8]],
    pda_bump: u8,
) -> Result<()> {
    let accounts_required = TransferChecked {
        from: from.to_account_info(),
        mint: mint.to_account_info(),
        to: to.to_account_info(),
        authority: authority.to_account_info(),
    };

    let mut seeds = pda_seeds.to_vec();
    let extra = &[pda_bump];
    seeds.push(extra);
    let signer_seeds = &[seeds.as_slice()];
    let cpi_context = CpiContext::new(token_program.to_account_info(), accounts_required)
        .with_signer(signer_seeds);
    transfer_checked(cpi_context, amount, mint.decimals)
}
