use nullcat_money::*;

#[test]
fn annual_ceiling_regression() {
    for (reference, expected) in [
        (0, 0),
        (10_000_000, 500_000),
        (50_000_000, 2_500_000),
        (100_000_000, 3_000_000),
    ] {
        assert_eq!(
            annual_ceiling(ExactNc::from_units(reference * EXACT_PER_NC)).units(),
            expected * EXACT_PER_NC
        );
    }
    // Separate simulator floors differ from flooring a combined rate at this boundary.
    assert_eq!(annual_ceiling(ExactNc::from_units(20)).units(), 0);
}

#[test]
fn wide_arithmetic_and_accounting_fail_closed() {
    assert_eq!(
        mul_div_floor(u128::MAX, u128::MAX, u128::MAX),
        Ok(u128::MAX)
    );
    assert_eq!(mul_div_floor(u128::MAX, 2, 1), Err(Error::Overflow));
    assert_eq!(mul_div_floor(0, 0, 0), Err(Error::DivisionByZero));
    assert_eq!(WcIndex::from_scaled(0), Err(Error::ZeroIndex));
    assert_eq!(
        Nc::from_atoms(u64::MAX).checked_add(Nc::from_atoms(1)),
        Err(Error::Overflow)
    );
    assert_eq!(
        effective_supply(
            u128::MAX,
            0,
            Claims::default(),
            WcIndex::INITIAL,
            ExactNc::default()
        ),
        Err(Error::Overflow)
    );
    let exact = ExactNc::from_units;
    assert_eq!(
        reconcile_period(exact(20), exact(20), exact(4), exact(4), exact(3)),
        Err(Error::BudgetExceeded)
    );
    assert_eq!(
        reconcile_period(exact(20), exact(22), exact(4), exact(4), exact(4)),
        Err(Error::SupplyMismatch)
    );
    assert_eq!(
        reconcile_period(
            exact(u128::MAX),
            exact(u128::MAX),
            exact(1),
            exact(1),
            exact(1)
        ),
        Ok(())
    );
    assert_eq!(
        redeem_public(Wc::default(), Wc::from_atoms(1), WcIndex::INITIAL, exact(0)),
        Err(Error::InsufficientClaims)
    );
}

#[test]
fn generated_partitions_preserve_supply_and_match_full_redemption() {
    // Exhaust the splits of a 65-atom balance across 257 fractional rates.
    let original = Wc::from_atoms(65);
    let pending = Claims::from_units(123);
    for offset in 1..=257 {
        let index = WcIndex::from_scaled(WcIndex::INITIAL.scaled() + offset).unwrap();
        let initial_credit = ExactNc::from_units(EXACT_PER_NC_ATOM - offset);
        let whole = redeem_public(original, original, index, initial_credit).unwrap();
        for split in 1..original.atoms() {
            let first =
                redeem_public(original, Wc::from_atoms(split), index, initial_credit).unwrap();
            let second = redeem_public(
                first.remaining_wc,
                first.remaining_wc,
                index,
                first.remaining_credit,
            )
            .unwrap();
            let before = effective_supply(
                0,
                u128::from(original.atoms()),
                pending,
                index,
                initial_credit,
            )
            .unwrap();
            let intermediate = effective_supply(
                u128::from(first.minted_nc.atoms()),
                u128::from(first.remaining_wc.atoms()),
                pending,
                index,
                first.remaining_credit,
            )
            .unwrap();
            assert_eq!(before, intermediate);
            assert_eq!(
                first.minted_nc.checked_add(second.minted_nc).unwrap(),
                whole.minted_nc
            );
            assert_eq!(second.remaining_credit, whole.remaining_credit);
        }
    }
}

#[test]
fn saved_high_load_year_1000_budget() {
    // O08 distributed H3 seed 42, day 365000. Reference = effective + burn - gross.
    let reference = ExactNc::from_units(70_826_162_722_279_162_439_986_019_622_941_250);
    let expected = ExactNc::from_units(710_261_627_222_791_624_399_860_196_229_412);
    assert_eq!(annual_ceiling(reference), expected);
}
