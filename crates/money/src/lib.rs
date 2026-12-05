//! Exact monetary units and accounting identities.
#![forbid(unsafe_code)]

use ethnum::U256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Overflow,
    Underflow,
    DivisionByZero,
    ZeroIndex,
    BudgetExceeded,
    SupplyMismatch,
    InsufficientClaims,
    ZeroRedemption,
    InvalidCredit,
}

pub const NC_ATOMS_PER_COIN: u64 = 100_000;
pub const WC_ATOMS_PER_COIN: u64 = 1_000;
pub const CLAIMS_PER_WC_ATOM: u128 = 1_000_000_000;
pub const EXACT_PER_NC_ATOM: u128 = 10_u128.pow(19);
pub const EXACT_PER_NC: u128 = 10_u128.pow(24);
pub const GENESIS_NC: Nc = Nc::from_atoms(50_000_000 * NC_ATOMS_PER_COIN);

macro_rules! units {
    ($name:ident, $int:ty, $new:ident, $get:ident) => {
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name($int);

        impl $name {
            pub const fn $new(value: $int) -> Self {
                Self(value)
            }

            pub const fn $get(self) -> $int {
                self.0
            }

            pub fn checked_add(self, other: Self) -> Result<Self, Error> {
                self.0.checked_add(other.0).map(Self).ok_or(Error::Overflow)
            }

            pub fn checked_sub(self, other: Self) -> Result<Self, Error> {
                self.0
                    .checked_sub(other.0)
                    .map(Self)
                    .ok_or(Error::Underflow)
            }
        }
    };
}

units!(Nc, u64, from_atoms, atoms);
units!(Wc, u64, from_atoms, atoms);
units!(Claims, u128, from_units, units);
units!(ExactNc, u128, from_units, units);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WcIndex(u128);

impl WcIndex {
    /// Initial redemption rate, one NC per five WC.
    pub const INITIAL: Self = Self(200_000_000_000);

    pub fn from_scaled(raw: u128) -> Result<Self, Error> {
        if raw == 0 {
            return Err(Error::ZeroIndex);
        }
        Ok(Self(raw))
    }

    pub const fn scaled(self) -> u128 {
        self.0
    }

    pub fn liability(self, claims: Claims) -> Result<ExactNc, Error> {
        self.0
            .checked_mul(claims.0)
            .map(ExactNc)
            .ok_or(Error::Overflow)
    }
}

/// Floor of a*b/d. Two u128 factors always fit the u256 product.
pub fn mul_div_floor(a: u128, b: u128, d: u128) -> Result<u128, Error> {
    if d == 0 {
        return Err(Error::DivisionByZero);
    }
    if let Some(product) = a.checked_mul(b) {
        return Ok(product / d);
    }
    let quotient = U256::from(a) * U256::from(b) / U256::from(d);
    u128::try_from(quotient).map_err(|_| Error::Overflow)
}

/// Simulator-compatible evaluation of the approved annual ceiling.
/// Floor the base and uplift separately, as in the research simulator.
pub fn annual_ceiling(reference: ExactNc) -> ExactNc {
    let genesis = u128::from(GENESIS_NC.atoms()) * EXACT_PER_NC_ATOM;
    // Each term is at most reference/25, so the sum fits u128.
    ExactNc(reference.0 / 100 + reference.0.min(genesis) / 25)
}

pub fn effective_supply(
    outstanding_nc_atoms: u128,
    outstanding_wc_atoms: u128,
    pending: Claims,
    index: WcIndex,
    credits: ExactNc,
) -> Result<ExactNc, Error> {
    let nc = outstanding_nc_atoms
        .checked_mul(EXACT_PER_NC_ATOM)
        .ok_or(Error::Overflow)?;
    let public = outstanding_wc_atoms
        .checked_mul(CLAIMS_PER_WC_ATOM)
        .ok_or(Error::Overflow)?;
    let liability = index.liability(Claims(public).checked_add(pending)?)?;
    ExactNc(nc).checked_add(liability)?.checked_add(credits)
}

/// Reconciles supplied totals against a caller-validated authorization envelope.
pub fn reconcile_period(
    before: ExactNc,
    after: ExactNc,
    new_issuance: ExactNc,
    permanent_burn: ExactNc,
    authorized: ExactNc,
) -> Result<(), Error> {
    if new_issuance > authorized {
        return Err(Error::BudgetExceeded);
    }
    // Compare the exact identity without requiring either sum to fit u128.
    if U256::from(before.0) + U256::from(new_issuance.0)
        != U256::from(after.0) + U256::from(permanent_burn.0)
    {
        return Err(Error::SupplyMismatch);
    }
    Ok(())
}

/// Computes a redemption against one account's selected public WC.
/// The caller must authenticate the account and atomically debit WC and credit NC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Redemption {
    pub remaining_wc: Wc,
    pub minted_nc: Nc,
    pub remaining_credit: ExactNc,
}

pub fn redeem_public(
    balance: Wc,
    selected: Wc,
    index: WcIndex,
    credit: ExactNc,
) -> Result<Redemption, Error> {
    if selected.atoms() == 0 {
        return Err(Error::ZeroRedemption);
    }
    if credit.units() >= EXACT_PER_NC_ATOM {
        return Err(Error::InvalidCredit);
    }
    let remaining_wc = balance
        .checked_sub(selected)
        .map_err(|_| Error::InsufficientClaims)?;
    let claims = Claims(u128::from(selected.0) * CLAIMS_PER_WC_ATOM);
    let value = index.liability(claims)?.checked_add(credit)?;
    Ok(Redemption {
        remaining_wc,
        minted_nc: Nc(u64::try_from(value.0 / EXACT_PER_NC_ATOM).map_err(|_| Error::Overflow)?),
        remaining_credit: ExactNc(value.0 % EXACT_PER_NC_ATOM),
    })
}
