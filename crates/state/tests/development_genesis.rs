use std::num::NonZeroU32;

use nullcat_money::{EXACT_PER_NC, GENESIS_NC, Nc};
use nullcat_state::{CommittedState, DevelopmentGenesis, GenesisError};

#[test]
fn deterministic_genesis_binds_network_and_allocations() {
    let net = NonZeroU32::new(1).unwrap();
    let a = ([1; 32], Nc::from_atoms(1));
    let b = ([2; 32], GENESIS_NC.checked_sub(a.1).unwrap());
    let state = DevelopmentGenesis::initialize(net, [a, b]).unwrap();
    let reversed = DevelopmentGenesis::initialize(net, [b, a]).unwrap();
    let other_net = DevelopmentGenesis::initialize(NonZeroU32::new(2).unwrap(), [a, b]).unwrap();
    let other_balances = DevelopmentGenesis::initialize(net, [(b.0, a.1), (a.0, b.1)]).unwrap();
    assert_eq!(state.commitment(), reversed.commitment());
    assert_ne!(state.commitment(), other_net.commitment());
    assert_ne!(state.commitment(), other_balances.commitment());
    assert_eq!(state.nc_balance(&a.0), a.1);
    assert_eq!(state.nc_balance(&[9; 32]), Nc::default());
    assert_eq!(state.effective_supply().units(), 50_000_000 * EXACT_PER_NC);
}

#[test]
fn rejects_invalid_genesis_totals_and_records() {
    let net = NonZeroU32::new(1).unwrap();
    for (allocations, expected) in [
        (vec![], GenesisError::Empty),
        (vec![([0; 32], Nc::default())], GenesisError::ZeroAllocation),
        (
            vec![([0; 32], Nc::from_atoms(1)); 2],
            GenesisError::DuplicateAccount,
        ),
        (
            vec![([0; 32], Nc::from_atoms(1))],
            GenesisError::IncorrectSupply,
        ),
        (
            vec![([0; 32], Nc::from_atoms(u64::MAX))],
            GenesisError::IncorrectSupply,
        ),
    ] {
        assert_eq!(
            DevelopmentGenesis::initialize(net, allocations).unwrap_err(),
            expected
        );
    }
}
