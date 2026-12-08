use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, MintTo, Token, TokenAccount};

declare_id!("9wjbivekuFVQnaYC6cGhrJRfBip42gRo16bc6ZqXjUqF");

#[program]
pub mod boc {
    use super::*;

    // 검증기관과 BOC 민트를 한 번만 설정 (먼저 호출한 사람이 검증기관)
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.config.verifier = ctx.accounts.verifier.key();
        ctx.accounts.config.mint = ctx.accounts.mint.key();
        ctx.accounts.config.bump = ctx.bumps.config;
        Ok(())
    }

    pub fn register_vessel(ctx: Context<RegisterVessel>, imo: u64) -> Result<()> {
        ctx.accounts.vessel.owner = ctx.accounts.owner.key();
        ctx.accounts.vessel.imo = imo;
        Ok(())
    }

    pub fn submit_capture_report(ctx: Context<Submit>, voyage: u64, tonnes: u64) -> Result<()> {
        require!(tonnes > 0, BocError::ZeroAmount);
        let r = &mut ctx.accounts.report;
        r.vessel = ctx.accounts.vessel.key();
        r.voyage = voyage;
        r.tonnes = tonnes;
        r.minted = false;
        Ok(())
    }

    // 소수점 3자리: 1 BOC = 1 t, 최소 단위 = 1 kg
    pub fn verify_and_mint(ctx: Context<Verify>) -> Result<()> {
        require!(!ctx.accounts.report.minted, BocError::AlreadyMinted);
        let amount = ctx.accounts.report.tonnes.checked_mul(1000).ok_or(BocError::Overflow)?;
        let seeds: &[&[u8]] = &[b"config", &[ctx.accounts.config.bump]];
        token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.owner_token.to_account_info(),
                    authority: ctx.accounts.config.to_account_info(),
                },
                &[seeds],
            ),
            amount,
        )?;
        ctx.accounts.report.minted = true;
        Ok(())
    }

    pub fn retire_credits(ctx: Context<Retire>, amount: u64) -> Result<()> {
        require!(amount > 0, BocError::ZeroAmount);
        token::burn(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                Burn {
                    mint: ctx.accounts.mint.to_account_info(),
                    from: ctx.accounts.owner_token.to_account_info(),
                    authority: ctx.accounts.owner.to_account_info(),
                },
            ),
            amount,
        )?;
        emit!(Retired { owner: ctx.accounts.owner.key(), amount });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = verifier, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(init, payer = verifier, mint::decimals = 3, mint::authority = config)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub verifier: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(imo: u64)]
pub struct RegisterVessel<'info> {
    #[account(init, payer = owner, space = 8 + Vessel::INIT_SPACE,
        seeds = [b"vessel", imo.to_le_bytes().as_ref()], bump)]
    pub vessel: Account<'info, Vessel>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(voyage: u64)]
pub struct Submit<'info> {
    #[account(has_one = owner)]
    pub vessel: Account<'info, Vessel>,
    #[account(init, payer = owner, space = 8 + Report::INIT_SPACE,
        seeds = [b"report", vessel.key().as_ref(), voyage.to_le_bytes().as_ref()], bump)]
    pub report: Account<'info, Report>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Verify<'info> {
    #[account(seeds = [b"config"], bump = config.bump, has_one = verifier, has_one = mint)]
    pub config: Account<'info, Config>,
    pub verifier: Signer<'info>,
    pub vessel: Account<'info, Vessel>,
    #[account(mut, has_one = vessel)]
    pub report: Account<'info, Report>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint, token::authority = vessel.owner)]
    pub owner_token: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Retire<'info> {
    #[account(seeds = [b"config"], bump = config.bump, has_one = mint)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint, token::authority = owner)]
    pub owner_token: Account<'info, TokenAccount>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Config { pub verifier: Pubkey, pub mint: Pubkey, pub bump: u8 }
#[account]
#[derive(InitSpace)]
pub struct Vessel { pub owner: Pubkey, pub imo: u64 }
#[account]
#[derive(InitSpace)]
pub struct Report { pub vessel: Pubkey, pub voyage: u64, pub tonnes: u64, pub minted: bool }

#[event]
pub struct Retired { pub owner: Pubkey, pub amount: u64 }

#[error_code]
pub enum BocError {
    #[msg("amount must be positive")] ZeroAmount,
    #[msg("report already minted")] AlreadyMinted,
    #[msg("overflow")] Overflow,
}
