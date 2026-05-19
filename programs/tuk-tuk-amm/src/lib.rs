use anchor_lang::prelude::*;

mod errors;
mod instructions;
mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("34jQtZLrwp3U3SRsG3euwcpav4d3YRehwb3zasYt16Qk");

#[program]
pub mod tuk_tuk_amm {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, seed: u64, fee: u64) -> Result<()> {
        ctx.accounts.init(seed, fee, ctx.bumps)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64, max_x: u64, max_y: u64) -> Result<()> {
        ctx.accounts.deposit(amount, max_x, max_y)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64, max_x: u64, max_y: u64) -> Result<()> {
        ctx.accounts.withdraw(amount, max_x, max_y)
    }

    pub fn swap(ctx: Context<Swap>, is_x: bool, amount_in: u64, min_amount_out: u64) -> Result<()> {
        ctx.accounts.swap(is_x, amount_in, min_amount_out)
    }

    pub fn sweep_threshold(ctx: Context<SweepThreshold>) -> Result<()> {
        ctx.accounts.sweep()
    }

    pub fn schedule_sweep(ctx: Context<Schedule>, task_id: u16) -> Result<()> {
        ctx.accounts.schedule(task_id, ctx.bumps)
    }
}
