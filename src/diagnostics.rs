//! Observational daily settlement records. No policy, prices, or RNG are changed.
//! Cash operating surplus is NOT accrual profit: inventory cost basis is absent.
use super::{Account, Money, Quantity, Sector, World, FOOD, GRAIN};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirmDay {
    pub account: Account,
    pub sector: Sector,
    pub capacity: i64,
    /// Workers paid today, before the monthly demographic adjustment.
    pub paid_workers: i64,
    pub planned_workers: i64,
    /// Hiring cap actually applied (planned, cash and, if the rule is on, budget).
    pub affordable_workers: i64,
    /// min(planned, opening cash / wage): affordable on wages alone.
    pub wage_affordable_workers: i64,
    /// Shops: largest n <= wage_affordable_workers whose wages plus the inputs
    /// not covered by food on hand fit opening cash at today's wholesale quote.
    /// Computed in both arms; equals wage_affordable_workers for farms and mills.
    pub budget_affordable_workers: i64,
    /// Mills, observation only (never applied to hiring): largest
    /// n <= wage_affordable_workers with
    /// n * wage + max(0, MILL_OUTPUT * n - opening_grain) * grain quote <= opening_cash,
    /// at the grain quote today's grain market clears at. Zero for farms and shops.
    pub mill_budget_affordable_workers: i64,
    pub input_order: Quantity,
    pub input_affordable: Quantity,
    pub input_filled: Quantity,
    /// Affordable input order left unfilled by supply: input_affordable - input_filled.
    /// (input_order - input_affordable is the part limited by cash.)
    pub input_supply_shortfall: Quantity,
    /// Input order units left unbought because cash after wages could not pay
    /// for them: input_order - input_affordable. Mills and shops.
    pub input_cash_limited: Quantity,
    /// Mills only (zero otherwise), production stage. Output units today's paid
    /// labour could make: paid_workers * MILL_OUTPUT.
    pub paid_capacity: Quantity,
    /// Grain on hand after today's grain purchase, before milling.
    pub available_grain: Quantity,
    /// Finished-food room before milling: max(0, capacity * 35 - food on hand).
    pub output_space: Quantity,
    /// Food actually milled: min(paid_capacity, available_grain, output_space).
    pub actual_output: Quantity,
    /// paid_capacity - min(paid_capacity, available_grain), in output units.
    pub input_limited_output: Quantity,
    /// min(paid_capacity, available_grain) - actual_output: output units lost to
    /// finished-food storage, not to cash. Output units, not an independently
    /// attributed count of lost workers. Mills can still sell old food wholesale
    /// without labour, so this is not lost revenue either.
    pub storage_limited_output: Quantity,
    pub input_price: Money,
    pub opening_cash: Money,
    pub after_wages_cash: Money,
    pub wages: Money,
    pub purchases: Money,
    pub sales: Money,
    pub cash_operating_surplus: Money,
    pub owner_payout: Money,
    pub closing_cash: Money,
    pub opening_grain: Quantity,
    pub opening_food: Quantity,
    pub closing_grain: Quantity,
    pub closing_food: Quantity,
    after_grain_cash: Money,
    before_retail_cash: Money,
    after_retail_cash: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopDay {
    pub account: Account,
    /// Set only for an actually hired singleton participant, never inferred from wages.
    pub employer_account: Option<Account>,
    /// Need at settlement, before the end-of-day demographic update.
    pub residents: i64,
    pub housing_need: i64,
    pub opening_cash: Money,
    pub wages: Money,
    pub food_affordable: Quantity,
    pub food_served: Quantity,
    pub food_unaffordable: Quantity,
    /// Affordable demand left unserved by available retail supply.
    pub food_unserved: Quantity,
    pub housing_affordable: i64,
    pub housing_served: i64,
    pub housing_unaffordable: i64,
    pub housing_unserved: i64,
    pub housing_eligible: i64, pub housing_withheld: i64,
    pub reserve_target: i128, pub reserve_budget: i64,
    pub food_paid: Money,
    pub rent_paid: Money,
    pub distributions: Money,
    pub closing_cash: Money,
    before_food_cash: Money,
    after_food_cash: Money,
    after_rent_cash: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TickDiagnostics {
    pub personal_access: Option<crate::individual::life::access::AccessDay>,
    pub day: u64,
    pub retail_price: Money,
    pub rent_price: Money,
    pub firms: Vec<FirmDay>,
    pub pops: Vec<PopDay>,
}

impl TickDiagnostics {
    pub(super) fn opening(w: &World) -> Self {
        Self {
            personal_access: None,
            day: w.day + 1,
            retail_price: w.prices.retail_food,
            rent_price: w.prices.daily_rent,
            firms: w.firms.iter().map(|f| FirmDay {
                account: f.account, sector: f.sector, capacity: f.capacity,
                opening_cash: w.cash_of(f.account),
                opening_grain: w.inventory[f.account][GRAIN],
                opening_food: w.inventory[f.account][FOOD],
                planned_workers: 0, affordable_workers: 0, wage_affordable_workers: 0, budget_affordable_workers: 0, mill_budget_affordable_workers: 0,
                input_order: 0, input_affordable: 0, input_filled: 0, input_supply_shortfall: 0, input_cash_limited: 0,
                paid_capacity: 0, available_grain: 0, output_space: 0, actual_output: 0,
                input_limited_output: 0, storage_limited_output: 0,
                input_price: 0, paid_workers: 0, after_wages_cash: 0, wages: 0, purchases: 0,
                sales: 0, cash_operating_surplus: 0, owner_payout: 0,
                closing_cash: 0, closing_grain: 0, closing_food: 0,
                after_grain_cash: 0, before_retail_cash: 0, after_retail_cash: 0,
            }).collect(),
            pops: w.pops.iter().map(|p| PopDay {
                account: p.account, employer_account: None, residents: p.population(), housing_need: p.households(),
                opening_cash: w.cash_of(p.account), wages: 0, food_affordable: 0,
                food_served: 0, food_unaffordable: 0, food_unserved: 0,
                housing_affordable: 0, housing_served: 0, housing_unaffordable: 0,
                housing_unserved: 0, housing_eligible: 0, housing_withheld: 0, reserve_target: 0, reserve_budget: 0, food_paid: 0, rent_paid: 0, distributions: 0,
                closing_cash: 0, before_food_cash: 0, after_food_cash: 0, after_rent_cash: 0,
            }).collect(),
        }
    }
    pub(super) fn after_labor(&mut self, w: &World) {
        for (row, f) in self.firms.iter_mut().zip(&w.firms) {
            row.paid_workers = f.workers;
            row.after_wages_cash = w.cash_of(f.account);
            row.wages = row.opening_cash - row.after_wages_cash;
            if f.sector == Sector::Mill {
                // Hiring moves no goods and pays out of the firm's own cash only, so
                // opening cash and grain are the values seen at this firm's hiring.
                row.mill_budget_affordable_workers = super::budget::input_budget_workers(
                    row.wage_affordable_workers, row.opening_cash, f.wage,
                    super::MILL_OUTPUT, row.opening_grain, w.prices.grain,
                );
            }
        }
        for p in &mut self.pops {
            p.wages = w.cash_of(p.account) - p.opening_cash;
        }
    }
    pub(super) fn before_grain(&mut self, w: &World) {
        for (row, f) in self.firms.iter_mut().zip(&w.firms) {
            if f.sector == Sector::Mill {
                row.input_price = w.prices.grain;
                row.input_order = (f.workers * super::MILL_OUTPUT - w.inventory[f.account][GRAIN]).max(0);
                row.input_affordable = row.input_order.min(w.cash_of(f.account) / row.input_price);
            }
        }
    }
    pub(super) fn before_wholesale(&mut self, w: &World) {
        for (row, f) in self.firms.iter_mut().zip(&w.firms) {
            if f.sector == Sector::Shop {
                row.input_price = w.prices.wholesale_food;
                row.input_order = (f.workers * super::SHOP_OUTPUT - w.inventory[f.account][FOOD]).max(0);
                row.input_affordable = row.input_order.min(w.cash_of(f.account) / row.input_price);
            }
        }
    }
    pub(super) fn after_grain(&mut self, w: &World) {
        for (f, firm) in self.firms.iter_mut().zip(&w.firms) {
            f.after_grain_cash = w.cash_of(f.account);
            if f.sector == Sector::Mill {
                // Same terms as milling in tick_inner, which follows with no change
                // to mill grain or food in between.
                f.paid_capacity = firm.workers * super::MILL_OUTPUT;
                f.available_grain = w.inventory[f.account][GRAIN];
                f.output_space = (firm.capacity * 35 - w.inventory[f.account][FOOD]).max(0);
                let with_input = f.paid_capacity.min(f.available_grain);
                f.actual_output = with_input.min(f.output_space);
                f.input_limited_output = f.paid_capacity - with_input;
                f.storage_limited_output = with_input - f.actual_output;
            }
            match f.sector {
                Sector::Farm => f.sales = f.after_grain_cash - f.after_wages_cash,
                Sector::Mill => f.purchases = f.after_wages_cash - f.after_grain_cash,
                Sector::Shop => {},
            }
        }
    }
    pub(super) fn before_retail(&mut self, w: &World) {
        if let Some(a) = &mut self.personal_access {
            a.retail.offered = w.firms.iter().filter(|f| f.sector == Sector::Shop)
                .map(|f| w.inventory[f.account][FOOD].min(f.workers * super::SHOP_OUTPUT)).sum();
        }
        for f in &mut self.firms {
            f.before_retail_cash = w.cash_of(f.account);
            match f.sector {
                Sector::Mill => f.sales = f.before_retail_cash - f.after_grain_cash,
                Sector::Shop => f.purchases = f.after_grain_cash - f.before_retail_cash,
                Sector::Farm => {},
            }
        }
        for p in &mut self.pops {
            p.before_food_cash = w.cash_of(p.account);
            p.food_affordable = p.residents.min(p.before_food_cash / self.retail_price);
            p.food_unaffordable = p.residents - p.food_affordable;
        }
    }
    pub(super) fn after_retail(&mut self, w: &World) {
        for f in &mut self.firms {
            f.after_retail_cash = w.cash_of(f.account);
            if f.sector == Sector::Shop {
                f.sales = f.after_retail_cash - f.before_retail_cash;
            }
            if f.input_price > 0 { f.input_filled = f.purchases / f.input_price; }
            f.input_supply_shortfall = f.input_affordable - f.input_filled;
            f.input_cash_limited = f.input_order - f.input_affordable;
            f.cash_operating_surplus = f.sales - f.purchases - f.wages;
        }
        for p in &mut self.pops {
            p.after_food_cash = w.cash_of(p.account);
            p.food_paid = p.before_food_cash - p.after_food_cash;
            p.food_served = p.food_paid / self.retail_price;
            p.food_unserved = p.food_affordable - p.food_served;
            p.housing_affordable = p.housing_need.min(p.after_food_cash / self.rent_price);
            p.housing_unaffordable = p.housing_need - p.housing_affordable;
        }
        if let Some(a) = &mut self.personal_access {
            let p = &self.pops[a.index];
            let r = &mut a.retail;
            r.cash = p.before_food_cash; r.price = self.retail_price;
            r.affordable = p.food_affordable; r.served = p.food_served; r.paid = p.food_paid;
            r.aggregate_affordable = self.pops.iter().map(|p| p.food_affordable).sum();
            let start = (w.day % self.pops.len() as u64) as usize;
            r.earlier_served = (0..a.rank).map(|i| self.pops[(start+i)%self.pops.len()].food_served).sum();
            r.at_rank = r.offered - r.earlier_served;
            r.total_served = self.pops.iter().map(|p| p.food_served).sum();
            r.turnover = self.pops.iter().map(|p| p.food_paid).sum();
            r.unsold = r.offered - r.total_served;
        }
    }
    pub(super) fn before_housing(&mut self, w: &World, policy: crate::individual::food_reserve::Policy) {
        for p in &mut self.pops {
            let (target,budget)=crate::individual::food_reserve::budget(p.after_food_cash,p.residents,w.prices.retail_food,policy);
            p.reserve_target=target;p.reserve_budget=budget;
            p.housing_eligible=p.housing_need.min(budget/self.rent_price);
            p.housing_withheld=p.housing_affordable-p.housing_eligible;
        }
        if let Some(a) = &mut self.personal_access {
            let h = &mut a.housing;
            h.pre_food = self.pops[a.index].before_food_cash;
            h.post_food = self.pops[a.index].after_food_cash;
            h.rent_price = self.rent_price;
            h.next_food_price = w.prices.retail_food;
            h.landlord_before = w.cash_of(w.landlord);
            h.supply = w.housing_units;
            h.aggregate_need = self.pops.iter().map(|p| p.housing_need).sum();
        }
    }
    pub(super) fn after_housing(&mut self, w: &World) {
        for p in &mut self.pops {
            p.after_rent_cash = w.cash_of(p.account);
            p.rent_paid = p.after_food_cash - p.after_rent_cash;
            p.housing_served = p.rent_paid / self.rent_price;
            p.housing_unserved = p.housing_eligible - p.housing_served;
        }
        if let Some(a) = &mut self.personal_access {
            let p = &self.pops[a.index];
            let h = &mut a.housing;
            h.post_rent = p.after_rent_cash;
            h.reserve_population=p.residents;h.reserve_target=p.reserve_target;h.spendable=p.reserve_budget;
            h.eligible=p.housing_eligible;h.withheld=p.housing_withheld;
            h.underfunded=(p.after_food_cash as i128)<p.reserve_target;
            h.aggregate_submitted=self.pops.iter().map(|p|p.housing_eligible).sum();
            h.aggregate_withheld=self.pops.iter().map(|p|p.housing_withheld).sum();
            h.aggregate_underfunded=self.pops.iter().filter(|p|(p.after_food_cash as i128)<p.reserve_target).count();
            h.need = p.housing_need; h.affordable = p.housing_affordable;
            h.served = p.housing_served; h.unaffordable = p.housing_unaffordable;
            h.unserved = p.housing_unserved;
            let start = (w.day % self.pops.len() as u64) as usize;
            h.rank = (a.index + self.pops.len() - start) % self.pops.len();
            let earlier: i64 = (0..h.rank).map(|i| self.pops[(start+i)%self.pops.len()].housing_served).sum();
            h.available_at_turn = h.supply - earlier;
            h.aggregate_affordable = self.pops.iter().map(|p| p.housing_affordable).sum();
            h.occupied = self.pops.iter().map(|p| p.housing_served).sum();
            h.receipts = self.pops.iter().map(|p| p.rent_paid).sum();
            h.unused = h.supply - h.occupied;
            h.next_rent_price = w.prices.daily_rent;
            h.landlord_after = w.cash_of(w.landlord);
        }
    }
    pub(super) fn closing(&mut self, w: &World) {
        if let Some(a) = &mut self.personal_access {
            a.housing.post_pool = w.cash_of(a.account);
            a.housing.landlord_post_pool = w.cash_of(w.landlord);
        }
        for f in &mut self.firms {
            f.closing_cash = w.cash_of(f.account);
            f.owner_payout = f.after_retail_cash - f.closing_cash;
            f.closing_grain = w.inventory[f.account][GRAIN];
            f.closing_food = w.inventory[f.account][FOOD];
        }
        for p in &mut self.pops {
            p.closing_cash = w.cash_of(p.account);
            p.distributions = p.closing_cash - p.after_rent_cash;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observed_replay_is_identical_and_settlements_reconcile() {
        for seed in [7, 42, 2026] {
            let mut plain = World::new(seed, 20, 4);
            plain.set_shop_budget(false); // preserve original-policy reconciliation; budget_tests covers on
            let mut observed = plain.clone();
            for _ in 0..730 {
                plain.tick();
                let (d, o) = observed.tick_with_diagnostics();
                assert_eq!(format!("{plain:?}"), format!("{observed:?}"));
                assert_eq!(o.pops.iter().map(|p| p.wages).sum::<i64>(), d.wages);
                assert_eq!(o.pops.iter().map(|p| p.food_affordable).sum::<i64>(), d.retail_food.demand);
                assert_eq!(o.pops.iter().map(|p| p.food_served).sum::<i64>(), d.food_consumed);
                assert_eq!(o.pops.iter().map(|p| p.housing_affordable).sum::<i64>(), d.housing_demand);
                assert_eq!(o.pops.iter().map(|p| p.housing_served).sum::<i64>(), d.housing_occupied);
                assert_eq!(o.pops.iter().map(|p| p.distributions).sum::<i64>(), d.dividends);
                for p in &o.pops {
                    assert_eq!(p.residents, p.food_unaffordable + p.food_unserved + p.food_served);
                    assert_eq!(p.housing_need, p.housing_unaffordable + p.housing_unserved + p.housing_served);
                    assert!(p.food_unserved >= 0 && p.housing_unserved >= 0);
                    assert_eq!(p.closing_cash, p.opening_cash + p.wages - p.food_paid - p.rent_paid + p.distributions);
                }
                assert_eq!(o.firms.iter().map(|f|f.wages).sum::<i64>(),d.wages);
                assert_eq!(o.firms.iter().filter(|f|f.sector==Sector::Mill).map(|f|f.input_filled).sum::<i64>(),d.grain.traded);
                assert_eq!(o.firms.iter().filter(|f|f.sector==Sector::Shop).map(|f|f.input_filled).sum::<i64>(),d.wholesale_food.traded);
                for f in &o.firms {
                    assert!(f.paid_workers <= f.affordable_workers && f.affordable_workers <= f.planned_workers);
                    assert_eq!(f.affordable_workers, f.wage_affordable_workers, "rule off: wage cap applies");
                    assert!(f.budget_affordable_workers <= f.wage_affordable_workers);
                    assert!(f.input_supply_shortfall >= 0);
                    assert!(f.input_filled <= f.input_affordable && f.input_affordable <= f.input_order);
                    assert!(f.wages >= 0 && f.sales >= 0 && f.purchases >= 0 && f.owner_payout >= 0);
                    assert_eq!(f.closing_cash, f.opening_cash + f.cash_operating_surplus - f.owner_payout);
                }
                for (sector, flow) in [(Sector::Farm, d.grain), (Sector::Mill, d.wholesale_food), (Sector::Shop, d.retail_food)] {
                    assert_eq!(o.firms.iter().filter(|f| f.sector == sector).map(|f| f.sales).sum::<i64>(), flow.turnover);
                }
            }
        }
    }
    #[test]
    fn distinguishes_affordability_from_supply_shortfall() {
        let mut w = World::new(42, 2, 1);
        // No labor or food supply. One POP can afford its needs and one cannot.
        for f in &mut w.firms { f.capacity = 0; }
        let poor = w.pops[0].account;
        let rich = w.pops[1].account;
        let amount = w.cash_of(poor);
        w.ledger.transfer(poor, rich, amount);
        let (_, o) = w.tick_with_diagnostics();
        assert_eq!(o.pops[0].food_unaffordable, 100);
        assert_eq!(o.pops[0].food_unserved, 0);
        assert_eq!(o.pops[1].food_unaffordable, 0);
        assert_eq!(o.pops[1].food_unserved, 100);
    }
}
