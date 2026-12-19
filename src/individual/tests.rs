use super::*;
use crate::{Sector, FOOD};

#[test]
fn extraction_conserves_cash_population_and_labor_and_forms_household() {
    let s = Scenario::new(42, 2, 1, 0, 9).unwrap();
    assert_eq!(s.cash(), 5000);
    assert_eq!(s.world.cash_of(s.person.source_account), 495000);
    assert_eq!(s.population(), 200);
    assert_eq!(s.adults(), 120);
    assert_eq!(s.world.pops[0].adults, 59);
    assert_eq!(s.world.pops[1].population(), 1);
    assert_eq!(s.world.pops[0].households() + s.world.pops[1].households(), 40);
    assert_eq!(s.world.housing_units, 78);
    assert_eq!(s.cash_total(), World::new(42, 2, 1).cash_total());
    assert_eq!(Scenario::load(&s.save()).unwrap().save(), s.save());

    let mut w = World::new(42, 1, 1);
    w.pops[0].elderly += 1;
    w.initial_population += 1;
    assert_eq!(w.pops[0].households(), 40);
    let s = Scenario::extract(w, 0, 9).unwrap();
    assert_eq!(s.world.pops.iter().map(Pop::households).sum::<i64>(), 40);
}

// A one-adult economy makes exact settlement hand-checkable. This fixture is
// private; public callers cannot migrate or mutate an arbitrary World.
fn one_person(cash: i64, employed: bool, food: bool, housing: bool) -> Scenario {
    let mut w = World::new(42, 1, 1);
    w.pops[0].children = 0;
    w.pops[0].adults = 1;
    w.pops[0].elderly = 0;
    w.initial_population = 1;
    w.housing_units = i64::from(housing);
    let landlord = w.landlord;
    for a in 0..w.ledger.cash.len() {
        if a != landlord {
            let amount = w.cash_of(a);
            w.ledger.transfer(a, landlord, amount);
        }
    }
    w.ledger.transfer(landlord, w.pops[0].account, cash);
    let shop = w.firms.iter().find(|f| f.sector == Sector::Shop).unwrap().account;
    if employed { w.ledger.transfer(landlord, shop, 300); }
    // Joint shop budget requires stock for all six service units per worker.
    if food { w.inventory[shop][FOOD] = 6; }
    Scenario::extract(w, 0, 9).unwrap()
}

#[test]
fn wage_food_rent_and_pool_are_separate_and_reconcile() {
    let mut s = one_person(500, true, true, true);
    let total = s.cash_total();
    let shop = s.world.firms.iter().find(|f| f.sector == Sector::Shop).unwrap().account;
    let r = s.advance(9, 1).unwrap();
    assert_eq!(r.employer, Some(shop));
    assert_eq!(r.wage, 300);
    assert_eq!(r.food_served, 1);
    assert_eq!(r.food_paid, 180);
    assert!(r.housed);
    assert_eq!(r.rent_paid, 120);
    assert_eq!(r.closing_cash - r.pooled_transfer, 500);
    assert_eq!(s.world.workers(), 1);
    assert_eq!(s.world.firms.iter().map(|f| f.workers).sum::<i64>(), 1);
    assert_eq!(s.world.last.food_consumed, 1);
    assert_eq!(s.world.inventory[s.person.account], [0; GOODS]);
    assert_eq!(s.cash_total(), total);
}

#[test]
fn insufficient_employer_cash_and_food_scarcity_are_explicit() {
    let mut s = one_person(500, false, true, false);
    // Inventory without paid shop labor is withheld; no invented job or food.
    let r = s.advance(9, 1).unwrap();
    assert_eq!(r.employer, None);
    assert_eq!(r.wage, 0);
    assert_eq!(r.food_unserved, 1);
    assert_eq!(r.food_unaffordable, 0);
    assert_eq!(r.food_paid, 0);
    assert!(!r.housed);
    assert_eq!(r.rent_paid, 0);
}

#[test]
fn poverty_is_not_supply_shortfall_and_rent_cannot_overdraw() {
    let mut poor = one_person(0, false, false, true);
    let r = poor.advance(9, 1).unwrap();
    assert_eq!(r.food_unaffordable, 1);
    assert_eq!(r.food_unserved, 0);
    assert!(!r.housed);
    assert_eq!(r.rent_paid, 0);
    let mut rent_poor = one_person(100, false, false, true);
    let r = rent_poor.advance(9, 1).unwrap();
    assert_eq!(r.food_unaffordable, 1);
    assert!(!r.housed);
    assert_eq!(r.rent_paid, 0);
}

#[test]
fn duplicate_and_unauthorized_commands_are_atomic() {
    let mut s = Scenario::new(42, 2, 1, 0, 9).unwrap();
    let before = s.save();
    assert_eq!(s.advance(8, 1), Err(Error::WrongController));
    assert_eq!(s.save(), before);
    assert_eq!(s.advance(9, 2), Err(Error::Sequence));
    assert_eq!(s.save(), before);
    s.advance(9, 1).unwrap();
    let after = s.save();
    assert_eq!(s.advance(9, 1), Err(Error::Sequence));
    assert_eq!(s.save(), after);
}

#[test]
fn all_29_days_resume_exactly_and_horizon_is_atomic() {
    for seed in [42, 7, 1234, 2026, 9001] {
        let mut original = Scenario::new(seed, 20, 4, 3, 9).unwrap();
        let total = original.cash_total();
        for day in 1..=HORIZON {
            let mut restored = Scenario::load(&original.save()).unwrap();
            assert_eq!(original.advance(9, day).unwrap(), restored.advance(9, day).unwrap());
            assert_eq!(original.save(), restored.save());
            assert_eq!(original.cash_total(), total);
            assert_eq!(original.population(), 2000);
            assert_eq!(original.adults(), 1200);
            assert_eq!(original.world.workers(), original.world.firms.iter().map(|f| f.workers).sum::<i64>());
        }
        let bytes = original.save();
        let mut restored = Scenario::load(&bytes).unwrap();
        assert_eq!(restored.advance(9, 30), Err(Error::HorizonReached));
        assert_eq!(restored.save(), bytes);
        assert_eq!(original.world.total_births, 0);
        assert_eq!(original.world.total_deaths, 0);
    }
}

fn rehash(bytes: &mut [u8]) {
    let end = bytes.len() - 8;
    let sum = snapshot::fnv1a64(&bytes[..end]);
    bytes[end..].copy_from_slice(&sum.to_le_bytes());
}
fn change(bytes: &[u8], field: usize, value: u64) -> Vec<u8> {
    let mut result = bytes.to_vec();
    let at = 4 + field * 8;
    result[at..at+8].copy_from_slice(&value.to_le_bytes());
    rehash(&mut result);
    result
}
#[test]
fn malformed_envelopes_rejected_even_with_repaired_checksums() {
    let mut s = Scenario::new(42, 2, 1, 0, 9).unwrap();
    let opening = s.save();
    // version, horizon, controller, source index, person id/account/source,
    // employer, command sequence, optional-receipt tag.
    for (field, value) in [(0, 2), (1, 30), (2, 0), (3, u64::MAX), (4, 2),
                            (5, 0), (6, 999), (7, 999), (8, 1), (9, 2)] {
        assert!(Scenario::load(&change(&opening, field, value)).is_err(), "field {field}");
    }
    assert!(Scenario::load(&snapshot::save(&s.world)).is_err());
    s.advance(9, 1).unwrap();
    let valid = s.save();
    for n in 0..valid.len() { assert!(Scenario::load(&valid[..n]).is_err()); }
    for (field, value) in [(10, 2), (12, u64::MAX), (14, 2), (18, 2), (21, 0)] {
        assert!(Scenario::load(&change(&valid, field, value)).is_err(), "receipt field {field}");
    }
    let mut trailing = valid[..valid.len()-8].to_vec();
    trailing.extend_from_slice(&[0; 9]);
    rehash(&mut trailing);
    assert!(Scenario::load(&trailing).is_err());
    assert_eq!(s.save(), valid);
}

#[test]
fn bad_constructor_arguments_and_repeated_extraction_are_rejected() {
    for (groups, firms, source, controller) in [(0,1,0,9), (100000,1,0,9), (1,0,0,9), (1,1,1,9), (1,1,0,0)] {
        assert!(Scenario::new(42, groups, firms, source, controller).is_err());
    }
    let mut w = World::new(42, 1, 1);
    w.pops[0].adults = 0;
    assert!(Scenario::extract(w, 0, 9).is_err());
    let mut s = Scenario::new(42, 2, 1, 0, 9).unwrap();
    assert!(Scenario::extract(s.world.clone(), 0, 9).is_err());
    s.advance(9, 1).unwrap();
    assert!(Scenario::extract(s.world, 0, 9).is_err());
}

#[test]
fn last_recipient_remainder_is_paid_once_with_removed_adult_weight() {
    let mut s = Scenario::new(42, 1, 1, 0, 9).unwrap();
    let landlord = s.world.landlord;
    let source = s.person.source_account;
    s.world.ledger.transfer(source, landlord, 61);
    let mut daily = crate::Daily::default();
    s.world.dividends(&mut daily);
    assert_eq!(daily.dividends, 61);
    assert_eq!(s.cash(), 5002); // floor(61*59/60)=59; last recipient gets 2
    assert_eq!(s.world.cash_of(landlord), 0);
    assert_eq!(s.adults(), 60);
}

#[test]
fn ordinary_code3_replay_still_matches_pre_person_archive() {
    let mut world = World::new(42, 1000, 100);
    for _ in 0..3650 { world.tick(); }
    let archived = include_bytes!("../../reports/shop-budget/integration/native_42_1000_100_3650.fzsave");
    assert_eq!(snapshot::save(&world), archived.as_slice());
}
