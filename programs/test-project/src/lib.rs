use anchor_lang::prelude::*;

declare_id!("HtTyKXzsyLm9FnLW1K1UQpC3ExRPoDswjnwvtB3qpPci");

#[program]
pub mod test_project {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings!!!");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}