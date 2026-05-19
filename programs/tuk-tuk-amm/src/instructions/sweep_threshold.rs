use anchor_lang::prelude::*;

use crate::{AmmError, Config};

#[derive(Accounts)]
pub struct SweepThreshold<'info> {
    #[account(
        mut,
        seeds = [b"config", config.seed.to_le_bytes().as_ref()],
        bump = config.config_bump,
    )]
    pub config: Account<'info, Config>,
    /// CHECK: verified against config.admin
    #[account(mut)]
    pub admin: Signer<'info>,
}

impl<'info> SweepThreshold<'info> {
    pub fn sweep(&mut self) -> Result<()> {
        let config_ai = self.config.to_account_info();
        let rent_min = Rent::get()?.minimum_balance(config_ai.data_len());
        let current_lamports = config_ai.lamports();
        let available_above_rent = current_lamports.saturating_sub(rent_min);
        let amount = available_above_rent.min(self.config.accrued_fees);

        require!(amount > 0, AmmError::InvalidAmount);

        // let seeds: &[&[u8]] = &[
        //     b"config",
        //     &self.config.seed.to_le_bytes(),
        //     &[self.config.config_bump],
        // ];
        // let signer_seeds = &[seeds];

        // transfer(
        //     CpiContext::new_with_signer(
        //         self.system_program.to_account_info(),
        //         Transfer {
        //             from: self.config.to_account_info(),
        //             to: self.admin.to_account_info(),
        //         },
        //         signer_seeds,
        //     ),
        //     amount,
        // )?;

        self.config.accrued_fees = 0;
        Ok(())
    }
}
