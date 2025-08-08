use anchor_lang::prelude::*;

declare_id!("CAUwNSUNcv643jjgeRAcQ3PZKGgZqkzFSVpZzdR2qVk");

#[program]
pub mod transfer_hook {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
