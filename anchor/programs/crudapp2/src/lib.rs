#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

declare_id!("7q8BFoebpvFaMKamjFUSCZzBgzKvU6ZsuDayyVTFNVbr");

#[program]
pub mod crudapp2 {
    use super::*;

    pub fn create_journal_entry(
        ctx: Context<CreateEntry>, 
        title: String, 
        message: String
    ) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.owner = *ctx.accounts.owner.key;
        journal_entry.title = title.into_bytes();
        journal_entry.message = message.into_bytes();
        Ok(())
    } 

    pub fn update_journal_entry(
        ctx: Context<UpdateEntry>, 
        title: String, 
        message: String
    ) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.message = message.into_bytes();
        Ok(())
    }

    pub fn delete_journal_entry(ctx: Context<DeleteEntry>, _title: String) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(title: String)]
pub struct CreateEntry<'info> {
    #[account(
        init, 
        seeds = [title.as_bytes(), owner.key().as_ref()],
        bump,
        space = 8 + JournalEntryState::INIT_SPACE,
        payer = owner,
    )]
    pub journal_entry: Account<'info, JournalEntryState>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,    
}

#[derive(Accounts)]
#[instruction(title: String)]
pub struct UpdateEntry<'info> {
    #[account(
        mut,
        seeds = [title.as_bytes(), owner.key().as_ref()],
        bump,
        realloc = 8 + JournalEntryState::INIT_SPACE,
        realloc::payer = owner,
        realloc::zero = true,
    )]
    pub journal_entry: Account<'info, JournalEntryState>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(title: String)]
pub struct DeleteEntry<'info> {
    #[account(
        mut,
        seeds = [title.as_bytes(), owner.key().as_ref()],
        bump,
        close = owner,
    )]
    pub journal_entry: Account<'info, JournalEntryState>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[account]
pub struct JournalEntryState {
    pub owner: Pubkey,
    pub title: Vec<u8>,   // Store title as a byte array
    pub message: Vec<u8>, // Store message as a byte array
}

impl JournalEntryState {
    pub const MAX_TITLE_LEN: usize = 50;
    pub const MAX_MESSAGE_LEN: usize = 1000;
    pub const INIT_SPACE: usize = 32 + 4 + Self::MAX_TITLE_LEN + 4 + Self::MAX_MESSAGE_LEN; 
}

