use anchor_lang::prelude::*;
use anchor_lang::system_program::{create_account, CreateAccount};
use anchor_spl::token_interface::{Mint, TokenAccount};
use spl_discriminator::SplDiscriminate;
use spl_tlv_account_resolution::{
    account::ExtraAccountMeta, seeds::Seed, state::ExtraAccountMetaList,
};
use spl_token_2022_interface::{
    extension::{
        transfer_hook::TransferHookAccount, BaseStateWithExtensions, PodStateWithExtensions,
    },
    pod::PodAccount,
};
use spl_transfer_hook_interface::instruction::{
    ExecuteInstruction, InitializeExtraAccountMetaListInstruction,
};

declare_id!("3A6wsXzgEwcTYdQwd2eeAApjPsJcoCuqKXBFWQNmpuwL");

#[error_code]
pub enum TransferError {
    #[msg("The amount is too big")]
    AmountTooBig,
    #[msg("The counter is overflowing")]
    CounterOverflow,
    #[msg("The account is not currently transferring")]
    IsNotCurrentlyTransferring,
}

#[program]
pub mod hook_tally {
    use super::*;

    #[instruction(discriminator = InitializeExtraAccountMetaListInstruction::SPL_DISCRIMINATOR_SLICE)]
    pub fn initialize_extra_account_meta_list(
        ctx: Context<InitializeExtraAccountMetaList>,
    ) -> Result<()> {
        let extra_account_metas = InitializeExtraAccountMetaList::extra_account_metas()?;

        let account_size = ExtraAccountMetaList::size_of(extra_account_metas.len())
            .map_err(|_| ProgramError::InvalidAccountData)?;
        let lamports = Rent::get()?.minimum_balance(account_size);
        let mint_key = ctx.accounts.mint.key();
        let bump = [ctx.bumps.extra_account_meta_list];
        let signer_seeds: &[&[&[u8]]] = &[&[b"extra-account-metas", mint_key.as_ref(), &bump]];
        create_account(
            CpiContext::new(
                System::id(),
                CreateAccount {
                    from: ctx.accounts.payer.to_account_info(),
                    to: ctx.accounts.extra_account_meta_list.to_account_info(),
                },
            )
            .with_signer(signer_seeds),
            lamports,
            account_size as u64,
            &crate::ID,
        )?;

        ExtraAccountMetaList::init::<ExecuteInstruction>(
            &mut ctx.accounts.extra_account_meta_list.try_borrow_mut_data()?,
            &extra_account_metas,
        )
        .map_err(|_| ProgramError::InvalidAccountData)?;

        ctx.accounts.counter_account.bump = ctx.bumps.counter_account;

        Ok(())
    }

    #[instruction(discriminator = ExecuteInstruction::SPL_DISCRIMINATOR_SLICE)]
    pub fn transfer_hook(ctx: Context<TransferHook>, amount: u64) -> Result<()> {
        check_is_transferring(&ctx)?;

        if amount > 50 {
            msg!("The amount is too big");
            return Err(TransferError::AmountTooBig.into());
        }

        let count = ctx
            .accounts
            .counter_account
            .counter
            .checked_add(1)
            .ok_or(TransferError::CounterOverflow)?;

        ctx.accounts.counter_account.counter = count;

        msg!("This token has been transferred {} times", count);

        Ok(())
    }
}

fn check_is_transferring(ctx: &Context<TransferHook>) -> Result<()> {
    let source_token_info = ctx.accounts.source_token.to_account_info();
    let source_token_data = source_token_info.try_borrow_data()?;
    let account = PodStateWithExtensions::<PodAccount>::unpack(&source_token_data)
        .map_err(|_| ProgramError::InvalidAccountData)?;
    let extension = account
        .get_extension::<TransferHookAccount>()
        .map_err(|_| ProgramError::InvalidAccountData)?;

    if !bool::from(extension.transferring) {
        return err!(TransferError::IsNotCurrentlyTransferring);
    }
    Ok(())
}

#[derive(Accounts)]
pub struct InitializeExtraAccountMetaList<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: ExtraAccountMetaList PDA, allocated manually in the handler via System Program CPI
    #[account(
        mut,
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump,
    )]
    pub extra_account_meta_list: UncheckedAccount<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Counter::LEN,
        seeds = [b"counter", mint.key().as_ref()],
        bump,
    )]
    pub counter_account: Account<'info, Counter>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeExtraAccountMetaList<'info> {
    pub fn extra_account_metas() -> Result<Vec<ExtraAccountMeta>> {
        Ok(vec![ExtraAccountMeta::new_with_seeds(
            &[
                Seed::Literal {
                    bytes: b"counter".to_vec(),
                },
                Seed::AccountKey { index: 1 }, // mint is at index 1 in TransferHook accounts
            ],
            false, // is_signer
            true,  // is_writable — we increment it in the hook
        )
        .map_err(|_| ProgramError::InvalidAccountData)?])
    }
}

#[derive(Accounts)]
pub struct TransferHook<'info> {
    pub source_token: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub destination_token: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: source-token owner — NOT a signer in the hook CPI context
    pub owner: UncheckedAccount<'info>,
    /// CHECK: ExtraAccountMetaList PDA — validated by spl-transfer-hook-interface
    pub extra_account_meta_list: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [b"counter", mint.key().as_ref()],
        bump = counter_account.bump,
    )]
    pub counter_account: Account<'info, Counter>,
}

#[account]
pub struct Counter {
    pub counter: u64,
    pub bump: u8,
}

impl Counter {
    pub const LEN: usize = 8 + 1; // u64 + u8 (Anchor adds 8 more for discriminator on top)
}
