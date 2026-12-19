use super::*;
use crate::{Daily, FOOD};

fn fixture(source: usize, farm_funded: bool, shop_funded: bool) -> ChoiceScenario {
    let mut w = World::new(42, 2, 1);
    for (i, p) in w.pops.iter_mut().enumerate() {
        p.children = 0; p.elderly = 0; p.adults = if i == source { 1 } else { 2 };
    }
    w.initial_population = 3;
    w.housing_units = 3;
    let landlord = w.landlord;
    for a in 0..w.ledger.cash.len() {
        if a != landlord { let cash = w.cash_of(a); w.ledger.transfer(a, landlord, cash); }
    }
    w.ledger.transfer(landlord, w.pops[source].account, 500);
    for f in &mut w.firms {
        f.capacity = 1;
        if (f.sector == Sector::Farm && farm_funded) || (f.sector == Sector::Shop && shop_funded) {
            w.ledger.transfer(landlord, f.account, 300);
        }
        if f.sector == Sector::Shop { w.inventory[f.account][FOOD] = 6; }
    }
    ChoiceScenario { inner: Scenario::extract(w, source, 9).unwrap(), last: None }
}
fn firm(s: &ChoiceScenario, sector: Sector) -> Account {
    s.inner.world.firms.iter().find(|f| f.sector == sector).unwrap().account
}
fn consistent(s: &ChoiceScenario, total: Money) {
    assert_eq!(s.cash_total(), total);
    assert_eq!(s.inner.world.workers(), s.inner.world.firms.iter().map(|f| f.workers).sum::<i64>());
    assert!(s.inner.world.ledger.cash.iter().all(|&cash| cash >= 0));
    assert!(s.inner.world.pops[s.inner.source_index+1].employed <= 1);
    s.validate().unwrap();
}

#[test]
fn anyjob_matches_legacy_world_and_receipts_at_every_rotation() {
    // Different source positions exercise both sides of the rotating list.
    for source in 0..4 {
        let mut old = Scenario::new(42, 4, 2, source, 9).unwrap();
        let mut new = ChoiceScenario::new(42, 4, 2, source, 9).unwrap();
        for day in 1..=HORIZON {
            let r = old.advance(9, day).unwrap();
            assert_eq!(new.advance(9, day, LaborChoice::AnyJob).unwrap().personal, r);
            assert_eq!(snapshot::save(&old.world), snapshot::save(&new.inner.world));
            assert_eq!(old.save(), new.inner.save());
        }
    }
}

#[test]
fn skipping_farm_keeps_person_eligible_for_shop_and_does_not_block_npcs() {
    let mut s = fixture(0, true, true);
    let shop = firm(&s, Sector::Shop);
    let farm = firm(&s, Sector::Farm);
    let before = s.inner.world.cash_of(shop);
    let total = s.cash_total();
    let r = s.advance(9, 1, LaborChoice::Sector(Sector::Shop)).unwrap();
    assert_eq!(r.outcome, LaborOutcome::Employed);
    assert_eq!(r.personal.employer, Some(shop));
    assert_eq!(r.personal.wage, 300);
    assert_eq!(s.inner.world.firms.iter().find(|f| f.account == farm).unwrap().workers, 1);
    assert_eq!(s.inner.world.pops[2].employed, 1);
    assert_eq!(s.inner.world.workers(), 2);
    // Shop receives retail proceeds after paying its entire opening wage budget.
    assert_eq!(before, 300);
    assert!(s.inner.world.cash_of(shop) >= 0);
    consistent(&s, total);
}

#[test]
fn rest_retains_needs_and_pool_weight_and_frees_jobs_for_npcs() {
    let mut s = fixture(0, true, true);
    let total = s.cash_total();
    let r = s.advance(9, 1, LaborChoice::Rest).unwrap();
    assert_eq!(r.outcome, LaborOutcome::Rested);
    assert_eq!(r.personal.employer, None);
    assert_eq!(r.personal.wage, 0);
    assert_eq!(r.personal.food_served, 1);
    assert!(r.personal.housed);
    assert!(r.personal.pooled_transfer > 0);
    assert_eq!(s.inner.world.pops[2].employed, 2);
    assert_eq!(s.adults(), 3);
    assert_eq!(s.population(), 3);
    // Explicit pool-weight check independent of the labor outcome.
    let mut pool = fixture(0, false, false);
    let landlord = pool.inner.world.landlord;
    let cash = pool.inner.world.cash_of(landlord);
    let farm = firm(&pool, Sector::Farm);
    pool.inner.world.ledger.transfer(landlord, farm, cash);
    pool.inner.world.ledger.transfer(farm, landlord, 3);
    // Test the isolated distribution on an empty firm payout base instead.
    for f in &mut pool.inner.world.firms { f.capacity = 100_000; }
    let before = pool.cash();
    pool.inner.world.dividends(&mut Daily::default());
    assert_eq!(pool.cash() - before, 1);
    consistent(&s, total);
}

#[test]
fn mismatch_unfunded_and_exhausted_jobs_report_only_notmatched() {
    let mut mismatch = fixture(0, true, true);
    let mut unfunded = fixture(0, true, false);
    let mut exhausted = fixture(1, true, false); // NPCs precede the person.
    for (s, choice) in [(&mut mismatch, LaborChoice::Sector(Sector::Mill)),
                         (&mut unfunded, LaborChoice::Sector(Sector::Shop)),
                         (&mut exhausted, LaborChoice::AnyJob)] {
        let r = s.advance(9, 1, choice).unwrap();
        assert_eq!(r.outcome, LaborOutcome::NotMatched);
        assert_eq!(r.personal.employer, None);
        assert_eq!(r.personal.wage, 0);
    }
}

#[test]
fn eligible_firms_cannot_double_hire_and_intention_does_not_persist() {
    let mut s = fixture(0, true, true);
    let farm = firm(&s, Sector::Farm);
    let r = s.advance(9, 1, LaborChoice::AnyJob).unwrap();
    assert_eq!(r.personal.employer, Some(farm));
    assert_eq!(r.personal.wage, 300);
    let r = s.advance(9, 2, LaborChoice::Rest).unwrap();
    assert_eq!(r.outcome, LaborOutcome::Rested);
    assert_eq!(s.person().employed_at, None);
    let r = s.advance(9, 3, LaborChoice::Sector(Sector::Shop)).unwrap();
    assert_ne!(r.outcome, LaborOutcome::Rested);
    if let Some(a) = r.personal.employer { assert_eq!(a, firm(&s, Sector::Shop)); }
}

#[test]
fn mixed_choices_replay_exactly_and_horizon_and_errors_are_atomic() {
    for seed in [42, 7, 1234, 2026, 9001] {
        let mut s = ChoiceScenario::new(seed, 20, 4, 3, 9).unwrap();
        let total = s.cash_total();
        for day in 1..=HORIZON {
            let bytes = s.save();
            assert_eq!(s.advance(8, day, LaborChoice::Rest), Err(Error::WrongController));
            assert_eq!(s.advance(9, day+1, LaborChoice::Rest), Err(Error::Sequence));
            assert_eq!(s.save(), bytes);
            let mut restored = ChoiceScenario::load(&bytes).unwrap();
            let choices = [LaborChoice::AnyJob, LaborChoice::Rest, LaborChoice::Sector(Sector::Farm),
                LaborChoice::Sector(Sector::Mill), LaborChoice::Sector(Sector::Shop)];
            let choice = choices[(day as usize-1) % choices.len()];
            assert_eq!(s.advance(9, day, choice).unwrap(), restored.advance(9, day, choice).unwrap());
            assert_eq!(s.save(), restored.save());
            let after = s.save();
            assert_eq!(s.advance(9, day, choice), Err(Error::Sequence));
            assert_eq!(s.save(), after);
            consistent(&s, total);
        }
        let bytes = s.save();
        let mut restored = ChoiceScenario::load(&bytes).unwrap();
        for choice in [LaborChoice::AnyJob, LaborChoice::Rest, LaborChoice::Sector(Sector::Farm)] {
            assert_eq!(restored.advance(9, 30, choice), Err(Error::HorizonReached));
            assert_eq!(restored.save(), bytes);
        }
    }
}
fn mutate(bytes: &[u8], at: usize, n: u64) -> Vec<u8> {
    let mut b = bytes.to_vec();
    b[at..at+8].copy_from_slice(&n.to_le_bytes());
    let end = b.len()-8;
    let hash = snapshot::fnv1a64(&b[..end]);
    b[end..].copy_from_slice(&hash.to_le_bytes());
    b
}

#[test]
fn choice_format_rejects_unknown_tags_inconsistent_outcomes_and_crossloads() {
    let mut s = fixture(0, true, true);
    assert_eq!(ChoiceScenario::load(&s.save()).unwrap().save(), s.save());
    assert!(ChoiceScenario::load(&s.inner.save()).is_err());
    assert!(Scenario::load(&s.save()).is_err());
    s.advance(9, 1, LaborChoice::Sector(Sector::Shop)).unwrap();
    let bytes = s.save();
    for (at, n) in [(4,2), (12,2), (20,99), (28,99), (20,4), (20,1), (28,0), (28,2), (36,u64::MAX)] {
        assert!(ChoiceScenario::load(&mutate(&bytes, at, n)).is_err(), "offset {at}, value {n}");
    }
    for n in 0..bytes.len() { assert!(ChoiceScenario::load(&bytes[..n]).is_err()); }
    let mut corrupt = bytes.clone(); corrupt[50] ^= 1;
    assert!(ChoiceScenario::load(&corrupt).is_err());
    let mut trailing = bytes[..bytes.len()-8].to_vec();
    trailing.extend_from_slice(&[0; 16]);
    let end = trailing.len()-8;
    let hash = snapshot::fnv1a64(&trailing[..end]);
    trailing[end..].copy_from_slice(&hash.to_le_bytes());
    assert!(ChoiceScenario::load(&trailing).is_err());
    assert_eq!(s.save(), bytes);
    for choice in [LaborChoice::Rest, LaborChoice::Sector(Sector::Mill)] {
        let mut s = fixture(0, true, true);
        s.advance(9, 1, choice).unwrap();
        assert_eq!(ChoiceScenario::load(&s.save()).unwrap().save(), s.save());
    }
}

#[test]
fn labor_boundary_transfers_one_exact_wage_without_later_market_flows() {
    let mut s = fixture(0, true, true);
    let shop = firm(&s, Sector::Shop);
    let farm = firm(&s, Sector::Farm);
    let person = s.person().account;
    let npc = s.inner.world.pops[2].account;
    let before = s.cash();
    let npc_before = s.inner.world.cash_of(npc);
    let total = s.cash_total();
    let mut daily = Daily::default();
    s.inner.world.labor(&mut daily, &mut None, Some((person, LaborChoice::Sector(Sector::Shop))));
    assert_eq!(s.cash(), before + 300);
    assert_eq!(s.inner.world.cash_of(npc), npc_before + 300);
    assert_eq!(s.inner.world.cash_of(shop), 0);
    assert_eq!(s.inner.world.cash_of(farm), 0);
    assert_eq!(daily.wages, 600);
    assert_eq!(s.cash_total(), total);
    assert_eq!(s.inner.world.pops[1].employed, 1);
}
