//! Read-only opening inventory signal. Shadow hiring need is not output.
use super::{World, Sector, FOOD, MILL_OUTPUT, SHOP_OUTPUT, budget};

#[derive(Debug)]
pub struct ShopOpening {
    pub account: usize, pub cash: i64, pub wage: i64, pub food: i64,
    pub trapped: bool, pub budget_blocked: bool,
}
#[derive(Debug)]
pub struct PlanningOpening {
    pub day: u64, pub population: i64, pub previous_demand: i64, pub target: i64,
    pub food: i64, pub partitions: [i64; 5],
    pub trapped_food: i64, pub budget_blocked_food: i64,
    pub original_need: i64, pub shadow_need: i64,
    pub wholesale: i64, pub shops: Vec<ShopOpening>,
}
impl World {
    /// Capture without mutating world or consuming RNG. POP food is checked by
    /// the baseline exporter (custom test worlds may contain POP inventory).
    pub fn planning_opening(&self) -> PlanningOpening {
        let population = self.population();
        let target = if self.day == 0 { population } else {
            (population + self.last.retail_food.demand) / 2
        };
        let mut partitions = [0; 5]; // farm, mill, shop, POP, other
        let mut known = vec![false; self.inventory.len()];
        let mut shops = Vec::new();
        for f in &self.firms {
            let food = self.inventory[f.account][FOOD];
            let k = match f.sector { Sector::Farm=>0, Sector::Mill=>1, Sector::Shop=>2 };
            partitions[k] += food;
            known[f.account] = true;
            if f.sector == Sector::Shop {
                let cash = self.cash_of(f.account);
                let trapped = cash < f.wage;
                let budget_blocked = !trapped && self.shop_budget &&
                    (cash as i128) < budget::input_cost(1, f.wage, SHOP_OUTPUT, food, self.prices.wholesale_food);
                if budget_blocked { assert!(food < SHOP_OUTPUT); }
                shops.push(ShopOpening { account:f.account, cash, wage:f.wage, food, trapped, budget_blocked });
            }
        }
        for p in &self.pops {
            partitions[3] += self.inventory[p.account][FOOD];
            known[p.account] = true;
        }
        for (i, inventory) in self.inventory.iter().enumerate() {
            if !known[i] { partitions[4] += inventory[FOOD]; }
        }
        let food = self.stock(FOOD);
        assert_eq!(partitions.iter().sum::<i64>(), food);
        let trapped_food = shops.iter().filter(|s|s.trapped).map(|s|s.food).sum();
        let budget_blocked_food = shops.iter().filter(|s|s.budget_blocked).map(|s|s.food).sum();
        let need = |stock: i64| ((target-stock).max(0)+MILL_OUTPUT-1)/MILL_OUTPUT;
        PlanningOpening { day:self.day+1, population, previous_demand:self.last.retail_food.demand,
            target, food, partitions, trapped_food, budget_blocked_food,
            original_need:need(food), shadow_need:need(food-trapped_food),
            wholesale:self.prices.wholesale_food, shops }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot;
    #[test]
    fn trapped_inventory_changes_only_shadow_request() {
        let mut w=World::new(42,1,1);
        let shop=w.firms.iter().find(|f|f.sector==Sector::Shop).unwrap().account;
        let mill=w.firms.iter().find(|f|f.sector==Sector::Mill).unwrap().account;
        w.day=1; w.last.retail_food.demand=40; // target70
        w.ledger.transfer(shop,w.landlord,w.cash_of(shop)-299);
        w.inventory[shop][FOOD]=60; w.inventory[mill][FOOD]=10;
        let before=snapshot::save(&w);
        let o=w.planning_opening();
        assert_eq!((o.target,o.original_need,o.shadow_need,o.trapped_food),(70,0,9,60));
        assert_eq!(before,snapshot::save(&w));
        for _ in 0..10 { w.tick(); assert_eq!(w.cash_of(shop),299); assert_eq!(w.inventory[shop][FOOD],60); }
    }
    #[test]
    fn one_worker_budget_boundary_and_recovery_quote() {
        let mut w=World::new(42,1,1);
        let shop=w.firms.iter().find(|f|f.sector==Sector::Shop).unwrap().account;
        w.ledger.transfer(shop,w.landlord,w.cash_of(shop)-399);
        w.inventory[shop][FOOD]=5; w.prices.wholesale_food=100;
        let o=w.planning_opening(); assert_eq!(o.budget_blocked_food,5); assert_eq!(o.trapped_food,0);
        w.prices.wholesale_food=99; assert_eq!(w.planning_opening().budget_blocked_food,0);
        w.prices.wholesale_food=100; w.inventory[shop][FOOD]=6;
        assert!(!w.planning_opening().shops[0].budget_blocked);
        w.inventory[shop][FOOD]=5; w.set_shop_budget(false);
        assert!(!w.planning_opening().shops[0].budget_blocked);
    }
    #[test]
    fn partition_covers_pop_and_other_accounts() {
        let mut w=World::new(7,1,1);
        w.inventory[0][FOOD]=2; w.inventory[w.landlord][FOOD]=3;
        let o=w.planning_opening(); assert_eq!(o.partitions,[0,0,0,2,3]); assert_eq!(o.food,5);
    }
    #[test]
    fn planning_observation_preserves_replay() {
        let mut w=World::new(7,10,3); let mut plain=w.clone();
        for _ in 0..1001 {
            let o=w.planning_opening(); assert_eq!(o.partitions[3],0);
            w.tick_with_diagnostics(); plain.tick();
            assert_eq!(snapshot::save(&w),snapshot::save(&plain));
        }
    }
}
