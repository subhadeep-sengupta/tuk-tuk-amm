use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub seed: u64,            // Seed to be able to create different pools / configs
    pub mint_x: Pubkey,       // Token X
    pub mint_y: Pubkey,       // Token Y
    pub fee: u64,             // Swap fee in basis points
    pub locked: bool,         // If the pool is locked
    pub config_bump: u8,      // Bump seed for the config account
    pub lp_bump: u8,          // Bump seed for the LP token
    pub sweep_threshold: u64, // e.g. 1_000_000 = 1 token (6 decimals)
    pub accrued_fees: u64,
    pub admin: Pubkey,
}
