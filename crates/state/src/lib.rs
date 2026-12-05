//! Read-only state abstractions and development genesis.
#![forbid(unsafe_code)]

use std::{collections::BTreeMap, num::NonZeroU32};

use nullcat_crypto::{Digest, commitment};
use nullcat_money::{Claims, ExactNc, GENESIS_NC, Nc, WcIndex, effective_supply};

/// Opaque development account identifier. Production address derivation is separate.
pub type AccountId = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevelopmentCommitment(Digest);

impl DevelopmentCommitment {
    pub const fn bytes(self) -> Digest {
        self.0
    }
}

/// A read-only state view whose commitment scheme is identified by its type.
pub trait CommittedState {
    type Commitment;

    fn commitment(&self) -> Self::Commitment;
    fn nc_balance(&self, account: &AccountId) -> Nc;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenesisError {
    Empty,
    ZeroAllocation,
    DuplicateAccount,
    IncorrectSupply,
    Arithmetic(nullcat_money::Error),
}

/// Immutable development state with no signer roles or mutable issuance entry points.
#[derive(Debug)]
pub struct DevelopmentGenesis {
    network: NonZeroU32,
    balances: BTreeMap<AccountId, Nc>,
    effective_supply: ExactNc,
    commitment: DevelopmentCommitment,
}

impl DevelopmentGenesis {
    pub fn initialize(
        network: NonZeroU32,
        allocations: impl IntoIterator<Item = (AccountId, Nc)>,
    ) -> Result<Self, GenesisError> {
        let mut balances = BTreeMap::new();
        let mut total = 0u128;
        for (account, amount) in allocations {
            if amount.atoms() == 0 {
                return Err(GenesisError::ZeroAllocation);
            }
            if balances.insert(account, amount).is_some() {
                return Err(GenesisError::DuplicateAccount);
            }
            total = total
                .checked_add(u128::from(amount.atoms()))
                .ok_or(GenesisError::Arithmetic(nullcat_money::Error::Overflow))?;
            if total > u128::from(GENESIS_NC.atoms()) {
                return Err(GenesisError::IncorrectSupply);
            }
        }
        if balances.is_empty() {
            return Err(GenesisError::Empty);
        }
        if total != u128::from(GENESIS_NC.atoms()) {
            return Err(GenesisError::IncorrectSupply);
        }
        let effective_supply = effective_supply(
            total,
            0,
            Claims::default(),
            WcIndex::INITIAL,
            ExactNc::default(),
        )
        .map_err(GenesisError::Arithmetic)?;

        // Versioned development-only context and sorted fixed-width records.
        let mut hasher = commitment("NullCat development genesis commitment v1");
        let mut header = Vec::new();
        nullcat_codec::write_u32(&mut header, network.get());
        nullcat_codec::write_u128(&mut header, WcIndex::INITIAL.scaled());
        hasher.update(&header);
        let mut encoded = Vec::with_capacity(8);
        for (account, balance) in &balances {
            hasher.update(account);
            encoded.clear();
            nullcat_codec::write_u64(&mut encoded, balance.atoms());
            hasher.update(&encoded);
        }
        Ok(Self {
            network,
            balances,
            effective_supply,
            commitment: DevelopmentCommitment(*hasher.finalize().as_bytes()),
        })
    }

    pub const fn network(&self) -> NonZeroU32 {
        self.network
    }

    pub const fn effective_supply(&self) -> ExactNc {
        self.effective_supply
    }
}

impl CommittedState for DevelopmentGenesis {
    type Commitment = DevelopmentCommitment;

    fn commitment(&self) -> Self::Commitment {
        self.commitment
    }

    fn nc_balance(&self, account: &AccountId) -> Nc {
        self.balances.get(account).copied().unwrap_or_default()
    }
}
