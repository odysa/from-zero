//! Deterministic, closed-cash economic sandbox. No UI or external dependencies.
pub mod diagnostics;
pub mod ownership;
pub mod individual;
pub mod planning_observation;
pub mod snapshot;
mod budget;
#[cfg(test)]
mod budget_tests;
#[cfg(test)]
mod mill_observation_tests;

pub type Money = i64; // cents
pub type Quantity = i64;
pub type Account = usize;
const GRAIN: usize = 0;
const FOOD: usize = 1;
const GOODS: usize = 2;
const WAGE: Money = 300;
const FARM_OUTPUT: Quantity = 8;
const MILL_OUTPUT: Quantity = 7;
const SHOP_OUTPUT: Quantity = 6;

fn wage_cost_per_unit(output: Quantity) -> Money {
    (WAGE + output - 1) / output
}

// Limit posted quotes to a band around full-throughput replacement cost.
// The band represents a fixed markup range in this prototype.
fn commodity_price(price: Money, flow: Flow, unit_cost: Money) -> Money {
    adjust_price(price, flow.demand, flow.supply).clamp(unit_cost, 2 * unit_cost)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sector { Farm, Mill, Shop }

#[derive(Clone, Debug)]
pub struct Pop {
    pub account: Account,
    pub children: i64,
    pub adults: i64,
    pub elderly: i64,
    pub employed: i64,
}
impl Pop {
    pub fn population(&self) -> i64 { self.children + self.adults + self.elderly }
    pub fn households(&self) -> i64 { (self.adults + self.elderly + 1) / 2 }
}

#[derive(Clone, Debug)]
pub struct Firm {
    pub account: Account,
    pub sector: Sector,
    pub capacity: i64,
    pub workers: i64,
    pub wage: Money,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flow {
    pub demand: Quantity,
    pub supply: Quantity,
    pub traded: Quantity,
    pub turnover: Money,
}
#[derive(Clone, Copy, Debug)]
pub struct Prices {
    pub grain: Money,
    pub wholesale_food: Money,
    pub retail_food: Money,
    pub daily_rent: Money,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Daily {
    pub wages: Money,
    pub rent_paid: Money,
    pub dividends: Money,
    pub grain: Flow,
    pub wholesale_food: Flow,
    pub retail_food: Flow,
    pub grain_produced: Quantity,
    pub grain_used: Quantity,
    pub food_produced: Quantity,
    pub food_consumed: Quantity,
    pub housing_demand: i64,
    pub housing_occupied: i64,
    pub births: i64,
    pub deaths: i64,
}

#[derive(Clone, Debug)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    // Deterministic stochastic rounding, not a binomial population model.
    fn rate(&mut self, n: i64, per_million: i64) -> i64 {
        let x = n * per_million;
        x / 1_000_000 + if (self.next() % 1_000_000) < (x % 1_000_000) as u64 { 1 } else { 0 }
    }
}

#[derive(Clone, Debug)]
struct Ledger {
    cash: Vec<Money>,
    initial: Money,
}
impl Ledger {
    fn transfer(&mut self, from: Account, to: Account, amount: Money) {
        assert!(from != to && amount >= 0 && self.cash[from] >= amount);
        self.cash[from] -= amount;
        self.cash[to] += amount;
    }
    fn total(&self) -> Money { self.cash.iter().sum() }
}

#[derive(Clone, Copy, Debug)]
struct Order { account: Account, quantity: Quantity }

// Posted-price batch clearing. Buyers and sellers are distinct account sets.
// Inventory and payment move together; unmatched stock remains with sellers.
fn clear_market(
    ledger: &mut Ledger, inventory: &mut [[Quantity; GOODS]], good: usize,
    buyers: &[Order], sellers: &[Account], price: Money,
) -> Flow {
    assert!(price > 0);
    let mut flow = Flow {
        demand: buyers.iter().map(|b| b.quantity.min(ledger.cash[b.account] / price)).sum(),
        supply: sellers.iter().map(|&s| inventory[s][good]).sum(),
        ..Flow::default()
    };
    let mut seller = 0;
    for b in buyers {
        let mut remaining = b.quantity.min(ledger.cash[b.account] / price);
        while remaining > 0 && seller < sellers.len() {
            let s = sellers[seller];
            if inventory[s][good] == 0 { seller += 1; continue; }
            let q = remaining.min(inventory[s][good]);
            ledger.transfer(b.account, s, q * price);
            inventory[s][good] -= q;
            inventory[b.account][good] += q;
            flow.traded += q;
            flow.turnover += q * price;
            remaining -= q;
        }
    }
    flow
}

// Slow reference-price adjustment, bounded to avoid numerical runaway.
// This is NOT a continuous order book or an equilibrium-price solver.
fn adjust_price(price: Money, demand: i64, supply: i64) -> Money {
    if demand + supply == 0 { return price; }
    let change = ((price as i128) * ((demand - supply) as i128)
        / (20 * (demand + supply) as i128)) as i64;
    let step = if change == 0 && demand != supply { (demand - supply).signum() } else { change };
    (price + step).clamp(1, 1_000_000)
}

#[derive(Clone, Debug)]
pub struct World {
    pub day: u64,
    pub pops: Vec<Pop>,
    pub firms: Vec<Firm>,
    pub prices: Prices,
    pub housing_units: i64,
    pub last: Daily,
    ledger: Ledger,
    inventory: Vec<[Quantity; GOODS]>,
    landlord: Account,
    rng: Rng,
    fertility_ppm: i64,
    initial_population: i64,
    total_births: i64,
    total_deaths: i64,
    /// Shop operating budget (task #9, default on): cap shop hiring by wage plus
    /// inventory-aware input budget. Saved in the snapshot header (rules code 3).
    shop_budget: bool,
}
impl World {
    /// One city, three linked sectors, configurable number of aggregated POPs.
    /// Every POP starts with 100 residents. Firms are created per sector.
    pub fn new(seed: u64, groups: usize, firms_per_sector: usize) -> Self {
        assert!((1..=100_000).contains(&groups));
        assert!((1..=100_000).contains(&firms_per_sector));
        let mut cash = Vec::new();
        let mut pops = Vec::new();
        let mut firms = Vec::new();
        for _ in 0..groups {
            let account = cash.len();
            cash.push(500_000);
            pops.push(Pop { account, children: 22, adults: 60, elderly: 18, employed: 0 });
        }
        let capacity = (groups as i64 * 20 / firms_per_sector as i64).max(1);
        for sector in [Sector::Farm, Sector::Mill, Sector::Shop] {
            for _ in 0..firms_per_sector {
                let account = cash.len();
                cash.push(capacity * 30_000);
                firms.push(Firm { account, sector, capacity, workers: 0, wage: WAGE });
            }
        }
        let landlord = cash.len();
        cash.push(0);
        let inventory = vec![[0; GOODS]; cash.len()];
        let initial = cash.iter().sum();
        Self {
            day: 0, pops, firms, prices: Prices {
                grain: 50, wholesale_food: 100, retail_food: 180, daily_rent: 120,
            },
            housing_units: groups as i64 * 39,
            last: Daily::default(), ledger: Ledger { cash, initial }, inventory,
            landlord, rng: Rng(seed), fertility_ppm: 1_800,
            initial_population: groups as i64 * 100, total_births: 0, total_deaths: 0,
            shop_budget: true,
        }
    }
    pub fn population(&self) -> i64 { self.pops.iter().map(Pop::population).sum() }
    pub fn workers(&self) -> i64 { self.pops.iter().map(|p| p.employed).sum() }
    pub fn adults(&self) -> i64 { self.pops.iter().map(|p| p.adults).sum() }
    pub fn cash_total(&self) -> Money { self.ledger.total() }
    pub fn cash_of(&self, account: Account) -> Money { self.ledger.cash[account] }
    pub fn stock(&self, good: usize) -> Quantity { self.inventory.iter().map(|i| i[good]).sum() }
    /// Monthly births per million adults (stylized, not calibrated TFR).
    pub fn set_fertility(&mut self, ppm: i64) { assert!((0..=10_000).contains(&ppm)); self.fertility_ppm = ppm; }
    pub fn add_housing(&mut self, units: i64) { assert!(units >= 0); self.housing_units += units; }
    /// Joint wage + input budget for shop hiring (new-world default on).
    /// Set false explicitly for historical policy comparisons.
    pub fn set_shop_budget(&mut self, on: bool) { self.shop_budget = on; }
    pub fn shop_budget(&self) -> bool { self.shop_budget }

    fn firms_in(&self, sector: Sector) -> Vec<usize> {
        self.firms.iter().enumerate().filter_map(|(i, f)| (f.sector == sector).then_some(i)).collect()
    }
    fn rotated<T>(xs: &mut [T], day: u64) {
        if !xs.is_empty() { let offset = (day % xs.len() as u64) as usize; xs.rotate_left(offset); }
    }
    fn labor(&mut self, d: &mut Daily, observation: &mut Option<&mut diagnostics::TickDiagnostics>,
             choice: Option<(Account, individual::labor_choice::LaborChoice)>) {
        self.labor_with_hiring(d, observation, choice, None)
    }
    fn labor_with_hiring(&mut self, d: &mut Daily, observation: &mut Option<&mut diagnostics::TickDiagnostics>,
             choice: Option<(Account, individual::labor_choice::LaborChoice)>,
             mut hiring: Option<&mut individual::hiring::Run>) {
        for p in &mut self.pops { p.employed = 0; }
        let mut indices: Vec<_> = (0..self.pops.len()).collect();
        Self::rotated(&mut indices, self.day);
        let mut jobs: Vec<_> = (0..self.firms.len()).collect();
        Self::rotated(&mut jobs, self.day);
        // Hire for anticipated sales rather than keeping every site at full capacity.
        // The common demand proxy is a simplifying assumption, not private forecasts.
        let target = if self.day == 0 { self.population() } else {
            (self.population() + self.last.retail_food.demand) / 2
        };
        let ceil = |n: i64, divisor: i64| (n.max(0) + divisor - 1) / divisor;
        let mut need = [
            ceil(target - self.stock(GRAIN), FARM_OUTPUT),
            ceil(target - self.stock(FOOD), MILL_OUTPUT),
            ceil(target, SHOP_OUTPUT),
        ];
        let mut sites = [0_i64; 3];
        let slot = |s: Sector| match s { Sector::Farm => 0, Sector::Mill => 1, Sector::Shop => 2 };
        for f in &self.firms { sites[slot(f.sector)] += 1; }
        let hiring_indices = if hiring.is_some() {
            let mut v:Vec<_>=(0..self.pops.len()).collect();
            v.sort_unstable_by_key(|&i|self.pops[i].account);v
        } else {Vec::new()};
        let hiring_person = choice.and_then(|(a,_)|hiring_indices.iter().position(|&i|self.pops[i].account==a));
        let mut hiring_pool = hiring.as_ref().map(|_|individual::hiring::DayPool::new(
            hiring_indices.iter().map(|&i|self.pops[i].adults).collect()));
        let mut cursor = 0;
        for fi in jobs {
            let f = &mut self.firms[fi];
            let k = slot(f.sector);
            let planned = ceil(need[k], sites[k].max(1)).min(f.capacity);
            sites[k] -= 1;
            let cash = self.ledger.cash[f.account];
            let wage_affordable = planned.min(cash / f.wage);
            // Joint budget at the quote today's wholesale market will clear at.
            // Computed for shops in both arms (observation only when off).
            let budget_affordable = if f.sector == Sector::Shop {
                budget::shop_budget_workers(
                    wage_affordable, cash, f.wage, self.inventory[f.account][FOOD], self.prices.wholesale_food,
                )
            } else { wage_affordable };
            let mut remaining = if self.shop_budget { budget_affordable } else { wage_affordable };
            if let Some(o) = observation.as_mut() {
                o.firms[fi].planned_workers = planned;
                o.firms[fi].wage_affordable_workers = wage_affordable;
                o.firms[fi].budget_affordable_workers = budget_affordable;
                o.firms[fi].affordable_workers = remaining;
            }
            f.workers = 0;
            if let Some(run) = hiring.as_deref_mut() {
                let pool=hiring_pool.as_mut().expect("hiring pool");
                let excluded=choice.filter(|(_,c)|!c.accepts(f.sector)).and(hiring_person);
                let player_eligible=hiring_person.is_some_and(|i|Some(i)!=excluded && pool.weight(i)>0);
                let already_employed=hiring_person.is_some_and(|i|self.pops[hiring_indices[i]].employed>0);
                let allocation=pool.sample(remaining,excluded,&mut run.rng,run.full);
                let mut personal_hires=0;
                for &(i,n) in &allocation.hires {
                    let pi=hiring_indices[i];let p=&mut self.pops[pi];let pay=n*f.wage;
                    self.ledger.transfer(f.account,p.account,pay);
                    if let Some(o)=observation.as_mut() {
                        if p.population()==1 && n==1 {o.pops[pi].employer_account=Some(f.account);}
                    }
                    p.employed+=n;f.workers+=n;remaining-=n;d.wages+=pay;
                    if Some(i)==hiring_person {personal_hires=n;}
                }
                if run.observe {
                    run.firms.push(individual::hiring::FirmAccess {
                        firm:f.account, sector:f.sector, order:run.firms.len(), planned,
                        wage_affordable, budget:allocation.budget, eligible_adults:allocation.available,
                        seats:allocation.seats, player_eligible, already_employed,
                        hired:personal_hires>0, wage:personal_hires*f.wage,
                        total_hires:f.workers, residual:remaining, draws:allocation.draws,
                        rejections:allocation.rejections,
                        allocations:allocation.opening_weights.as_ref().map_or_else(Vec::new,|weights|
                            hiring_indices.iter().enumerate().map(|(i,&pi)| {
                                let hires=allocation.hires.binary_search_by_key(&i,|x|x.0).map_or(0,|j|allocation.hires[j].1);
                                individual::hiring::AllocationRow {account:self.pops[pi].account,available:weights[i],hires}
                            }).collect()),
                    });
                }
                need[k]=(need[k]-f.workers).max(0);
                continue;
            }
            let mut access = observation.as_ref().and_then(|o| o.personal_access.as_ref()).map(|a| {
                individual::life::access::Hiring {
                    firm: f.account, sector: f.sector, order: a.firms.len(),
                    planned, wage_affordable, budget: remaining,
                    accepts_sector: a.effective_choice.accepts(f.sector),
                    already_employed: self.pops[a.index].employed > 0,
                    earlier_hires: 0, at_rank: remaining, visited: false, hired: false,
                    wage: 0, total_hires: 0, residual: 0,
                }
            });
            let access_rank = observation.as_ref().and_then(|o| o.personal_access.as_ref()).map(|a| a.rank);
            // Restricted applicants remain available to later eligible firms.
            // Legacy callers retain the original shared cursor exactly.
            if choice.is_some() { cursor = 0; }
            while remaining > 0 && cursor < indices.len() {
                let p = &mut self.pops[indices[cursor]];
                if access_rank == Some(cursor) { access.as_mut().unwrap().visited = true; }
                if let Some((account, intention)) = choice {
                    if p.account == account && !intention.accepts(f.sector) {
                        cursor += 1;
                        continue;
                    }
                }
                let available = p.adults - p.employed;
                if available == 0 { cursor += 1; continue; }
                let n = available.min(remaining);
                let pay = n * f.wage;
                if let (Some(a), Some(rank)) = (&mut access, access_rank) {
                    if cursor < rank { a.earlier_hires += n; }
                    if cursor == rank { a.hired = n > 0; a.wage = pay; }
                }
                self.ledger.transfer(f.account, p.account, pay);
                if let Some(o) = observation.as_mut() {
                    // A singleton participant can have exactly one employer today.
                    if p.population() == 1 && n == 1 {
                        o.pops[indices[cursor]].employer_account = Some(f.account);
                    }
                }
                p.employed += n;
                f.workers += n;
                remaining -= n;
                d.wages += pay;
            }
            need[k] = (need[k] - f.workers).max(0);
            if let Some(mut a) = access {
                a.at_rank = a.budget - a.earlier_hires;
                a.total_hires = f.workers; a.residual = remaining;
                observation.as_mut().unwrap().personal_access.as_mut().unwrap().firms.push(a);
            }
        }
    }
    fn housing(&mut self, d: &mut Daily) {
        self.housing_policy(d, individual::food_reserve::Policy::Legacy);
    }
    fn housing_policy(&mut self, d: &mut Daily, policy: individual::food_reserve::Policy) {
        let mut available = self.housing_units;
        let mut order: Vec<_> = (0..self.pops.len()).collect();
        Self::rotated(&mut order, self.day);
        for i in order {
            let p = &self.pops[i];
            let budget = individual::food_reserve::budget(self.ledger.cash[p.account], p.population(), self.prices.retail_food, policy).1;
            let demand = p.households().min(budget / self.prices.daily_rent);
            d.housing_demand += demand;
            let n = demand.min(available);
            let pay = n * self.prices.daily_rent;
            self.ledger.transfer(p.account, self.landlord, pay);
            available -= n;
            d.housing_occupied += n;
            d.rent_paid += pay;
        }
        self.prices.daily_rent = adjust_price(self.prices.daily_rent, d.housing_demand, self.housing_units);
    }
    fn dividends(&mut self, d: &mut Daily) {
        self.dividends_policy(d, individual::pool_rounding::Policy::Legacy, false);
    }
    fn dividends_policy(&mut self, d: &mut Daily, policy: individual::pool_rounding::Policy, audit: bool)
        -> Option<individual::pool_rounding::PoolAudit> {
        // Aggregate domestic ownership: distribute excess cash, not fictional income.
        // Cash buffer is a heuristic; this is not yet profit-based corporate accounting.
        let owners: Vec<_> = self.pops.iter().filter(|p| p.adults > 0).map(|p| (p.account, p.adults)).collect();
        let total_weight: i64 = owners.iter().map(|(_, n)| *n).sum();
        if total_weight == 0 { return audit.then(individual::pool_rounding::PoolAudit::default); }
        // Use the landlord account as a domestic distribution pool in this prototype.
        // Equal per-adult ownership is a placeholder for a real equity ledger.
        for f in &self.firms {
            let excess = (self.ledger.cash[f.account] - f.capacity * 30_000).max(0) / 2;
            self.ledger.transfer(f.account, self.landlord, excess);
        }
        let pool = self.ledger.cash[self.landlord];
        let result = if policy == individual::pool_rounding::Policy::LargestRemainder || audit {
            let result = individual::pool_rounding::allocation(&owners, pool, self.day, policy)
                .expect("validated distribution bounds");
            for row in &result.rows { self.ledger.transfer(self.landlord, row.account, row.paid); }
            Some(result)
        } else {
            let mut left = pool;
            for (i, &(account, weight)) in owners.iter().enumerate() {
                let share = if i + 1 == owners.len() { left } else {
                    (pool as i128 * weight as i128 / total_weight as i128) as i64
                };
                self.ledger.transfer(self.landlord, account, share);
                left -= share;
            }
            None
        };
        d.dividends = pool;
        if audit { result } else { None }
    }
    fn demographics(&mut self, d: &mut Daily, individual: Option<Account>) {
        for p in &mut self.pops {
            if Some(p.account) == individual { continue; }
            let births = self.rng.rate(p.adults, self.fertility_ppm);
            let child_deaths = self.rng.rate(p.children, 80).min(p.children);
            let adult_deaths = self.rng.rate(p.adults, 200).min(p.adults);
            let old_deaths = self.rng.rate(p.elderly, 5_000).min(p.elderly);
            let mature = self.rng.rate(p.children - child_deaths, 4_630);
            let retire = self.rng.rate(p.adults - adult_deaths, 1_770);
            p.children += births - child_deaths - mature;
            p.adults += mature - adult_deaths - retire;
            p.elderly += retire - old_deaths;
            p.employed = p.employed.min(p.adults);
            d.births += births;
            d.deaths += child_deaths + adult_deaths + old_deaths;
        }
        self.total_births += d.births;
        self.total_deaths += d.deaths;
        // Employment is a daily flow; after a demographic boundary,
        // trim the reported firm employment to match the surviving workforce.
        if individual.is_some() {
            for p in &mut self.pops { p.employed = 0; }
            for f in &mut self.firms { f.workers = 0; }
            return;
        }
        let employed = self.workers();
        let mut left = employed;
        for f in &mut self.firms {
            f.workers = f.workers.min(left);
            left -= f.workers;
        }
    }

    pub fn tick(&mut self) -> Daily {
        self.tick_inner(None, None, None, individual::pool_rounding::Policy::Legacy, None)
    }

    /// Observe settlement boundaries without changing decisions or RNG draws.
    /// Rows describe POP groups, not individual households; money is cents.
    pub fn tick_with_diagnostics(&mut self) -> (Daily, diagnostics::TickDiagnostics) {
        let mut observation = diagnostics::TickDiagnostics::opening(self);
        let daily = self.tick_inner(Some(&mut observation), None, None, individual::pool_rounding::Policy::Legacy, None);
        (daily, observation)
    }

    fn tick_with_labor_choice(&mut self, account: Account, choice: individual::labor_choice::LaborChoice)
        -> diagnostics::TickDiagnostics {
        let mut observation = diagnostics::TickDiagnostics::opening(self);
        self.tick_inner(Some(&mut observation), Some((account, choice)), None, individual::pool_rounding::Policy::Legacy, None);
        observation
    }

    fn tick_with_lifecycle(&mut self, account: Account, choice: individual::labor_choice::LaborChoice, access: bool, policy: individual::pool_rounding::Policy, hiring: Option<&mut individual::hiring::Run>)
        -> diagnostics::TickDiagnostics {
        let mut observation = diagnostics::TickDiagnostics::opening(self);
        if access {
            let index = self.pops.iter().position(|p| p.account == account).expect("personal account");
            let rank = (index + self.pops.len() - (self.day % self.pops.len() as u64) as usize) % self.pops.len();
            observation.personal_access = Some(individual::life::access::AccessDay {
                day: self.day + 1, account, index, rank, effective_choice: choice,
                firms: Vec::with_capacity(self.firms.len()), retail: Default::default(), housing: Default::default(), pool: None, aggregate_wages: 0,
            });
        }
        self.tick_inner(Some(&mut observation), Some((account, choice)), Some(account), policy, hiring);
        observation
    }

    fn tick_inner(&mut self, mut observation: Option<&mut diagnostics::TickDiagnostics>,
                  choice: Option<(Account, individual::labor_choice::LaborChoice)>, individual: Option<Account>, policy: individual::pool_rounding::Policy, hiring: Option<&mut individual::hiring::Run>) -> Daily {
        let housing_policy = hiring.as_ref().map_or(individual::food_reserve::Policy::Legacy, |r|r.housing);
        let housing_fork = hiring.as_ref().is_some_and(|r|r.housing_fork);
        let old_grain = self.stock(GRAIN);
        let old_food = self.stock(FOOD);
        let mut d = Daily::default();
        if hiring.is_some() { self.labor_with_hiring(&mut d, &mut observation, choice, hiring); }
        else { self.labor(&mut d, &mut observation, choice); }
        if let Some(o) = observation.as_mut() {
            o.after_labor(self);
            if let Some(a) = o.personal_access.as_mut() { a.aggregate_wages = d.wages; }
        }
        let mut farms = self.firms_in(Sector::Farm);
        let mut mills = self.firms_in(Sector::Mill);
        let mut shops = self.firms_in(Sector::Shop);
        Self::rotated(&mut farms, self.day);
        Self::rotated(&mut mills, self.day);
        Self::rotated(&mut shops, self.day);

        // Farms produce grain. Storage cap limits production when stocks accumulate.
        for &i in &farms {
            let f = &self.firms[i];
            let q = (f.workers * FARM_OUTPUT).min((f.capacity * 40 - self.inventory[f.account][GRAIN]).max(0));
            self.inventory[f.account][GRAIN] += q;
            d.grain_produced += q;
        }
        let buyers: Vec<_> = mills.iter().map(|&i| {
            let f = &self.firms[i];
            Order { account: f.account, quantity: (f.workers * MILL_OUTPUT - self.inventory[f.account][GRAIN]).max(0) }
        }).collect();
        let sellers: Vec<_> = farms.iter().map(|&i| self.firms[i].account).collect();
        if let Some(o) = observation.as_mut() { o.before_grain(self); }
        d.grain = clear_market(&mut self.ledger, &mut self.inventory, GRAIN, &buyers, &sellers, self.prices.grain);
        if let Some(o) = observation.as_mut() { o.after_grain(self); }
        let next_grain =
            commodity_price(self.prices.grain, d.grain, wage_cost_per_unit(FARM_OUTPUT));

        // Fixed-proportion technology: one grain unit becomes one food unit.
        for &i in &mills {
            let f = &self.firms[i];
            let q = (f.workers * MILL_OUTPUT).min(self.inventory[f.account][GRAIN])
                .min((f.capacity * 35 - self.inventory[f.account][FOOD]).max(0));
            self.inventory[f.account][GRAIN] -= q;
            self.inventory[f.account][FOOD] += q;
            d.grain_used += q;
            d.food_produced += q;
        }
        let buyers: Vec<_> = shops.iter().map(|&i| {
            let f = &self.firms[i];
            Order { account: f.account, quantity: (f.workers * SHOP_OUTPUT - self.inventory[f.account][FOOD]).max(0) }
        }).collect();
        let sellers: Vec<_> = mills.iter().map(|&i| self.firms[i].account).collect();
        if let Some(o) = observation.as_mut() { o.before_wholesale(self); }
        d.wholesale_food = clear_market(&mut self.ledger, &mut self.inventory, FOOD, &buyers, &sellers, self.prices.wholesale_food);
        if let Some(o) = observation.as_mut() { o.before_retail(self); }
        let next_wholesale = commodity_price(
            self.prices.wholesale_food,
            d.wholesale_food,
            next_grain + wage_cost_per_unit(MILL_OUTPUT),
        );

        // Only stock supported by today's paid shop labor is offered.
        // The shop target stock is at most today's capacity; previous leftovers
        // may exceed capacity when staffing shrinks, so cap offers explicitly.
        let mut withheld = Vec::with_capacity(shops.len());
        for &i in &shops {
            let f = &self.firms[i];
            let q = (self.inventory[f.account][FOOD] - f.workers * SHOP_OUTPUT).max(0);
            self.inventory[f.account][FOOD] -= q;
            withheld.push((f.account, q));
        }
        let mut buyers: Vec<_> = self.pops.iter().map(|p| Order {
            account: p.account, quantity: p.population(),
        }).collect();
        Self::rotated(&mut buyers, self.day);
        let sellers: Vec<_> = shops.iter().map(|&i| self.firms[i].account).collect();
        d.retail_food = clear_market(&mut self.ledger, &mut self.inventory, FOOD, &buyers, &sellers, self.prices.retail_food);
        for (a, q) in withheld { self.inventory[a][FOOD] += q; }
        if let Some(o) = observation.as_mut() { o.after_retail(self); }
        self.prices.retail_food = commodity_price(
            self.prices.retail_food,
            d.retail_food,
            next_wholesale + wage_cost_per_unit(SHOP_OUTPUT),
        );
        self.prices.grain = next_grain;
        self.prices.wholesale_food = next_wholesale;
        for p in &self.pops {
            d.food_consumed += self.inventory[p.account][FOOD];
            self.inventory[p.account][FOOD] = 0;
        }
        // Households buy food first. Recycle rent and excess firm cash after
        // markets close so those proceeds can fund the next day's purchases.
        if let Some(o) = observation.as_mut() { o.before_housing(self, housing_policy); }
        if housing_fork {
            let fork = individual::food_reserve::fork(self);
            observation.as_mut().unwrap().personal_access.as_mut().unwrap().housing.fork = Some(fork);
        }
        if housing_policy == individual::food_reserve::Policy::Legacy {self.housing(&mut d);}
        else {self.housing_policy(&mut d, housing_policy); }
        if let Some(o) = observation.as_mut() {
            o.after_housing(self);
            if let Some(a) = &o.personal_access {
                assert_eq!(a.housing.aggregate_submitted, d.housing_demand);
                assert_eq!(a.housing.occupied, d.housing_occupied);
                assert_eq!(a.housing.receipts, d.rent_paid);
            }
        }
        let audit = observation.as_ref().is_some_and(|o| o.personal_access.is_some());
        if policy == individual::pool_rounding::Policy::Legacy && !audit {
            self.dividends(&mut d);
        } else {
            let pool = self.dividends_policy(&mut d, policy, audit);
            if let Some(o) = observation.as_mut().and_then(|o| o.personal_access.as_mut()) { o.pool = pool; }
        }
        if let Some(o) = observation.as_mut() { o.closing(self); }
        if (self.day + 1) % 30 == 0 {
            self.demographics(&mut d, individual);
        }
        self.day += 1;
        self.last = d;
        assert_eq!(self.stock(GRAIN), old_grain + d.grain_produced - d.grain_used);
        assert_eq!(self.stock(FOOD), old_food + d.food_produced - d.food_consumed);
        self.validate();
        d
    }

    pub fn validate(&self) {
        assert_eq!(self.ledger.total(), self.ledger.initial, "cash conservation");
        assert!(self.ledger.cash.iter().all(|&c| c >= 0));
        assert!(self.inventory.iter().flatten().all(|&q| q >= 0));
        assert!(self.pops.iter().all(|p| p.children >= 0 && p.adults >= p.employed && p.elderly >= 0 && p.employed >= 0));
        assert_eq!(self.population(), self.initial_population + self.total_births - self.total_deaths);
        assert_eq!(self.workers(), self.firms.iter().map(|f| f.workers).sum::<i64>());
        assert!(self.last.housing_occupied <= self.housing_units);
        for m in [self.last.grain, self.last.wholesale_food, self.last.retail_food] {
            assert!(m.traded <= m.supply && m.traded <= m.demand);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn price_moves_with_imbalance() {
        assert!(adjust_price(100, 200, 100) > 100);
        assert!(adjust_price(100, 100, 200) < 100);
        assert_eq!(adjust_price(100, 100, 100), 100);
    }
    #[test]
    fn market_respects_cash_inventory_and_conserves_cash() {
        let mut ledger = Ledger { cash: vec![250, 1000, 0], initial: 1250 };
        let mut inventory = vec![[0; GOODS]; 3];
        inventory[2][GRAIN] = 5;
        let buyers = [Order { account: 0, quantity: 10 }, Order { account: 1, quantity: 10 }];
        let result = clear_market(&mut ledger, &mut inventory, GRAIN, &buyers, &[2], 100);
        assert_eq!(result.traded, 5);
        assert_eq!(ledger.cash, vec![50, 700, 500]);
        let mut expected = vec![[0; GOODS]; 3];
        expected[0][GRAIN] = 2;
        expected[1][GRAIN] = 3;
        assert_eq!(inventory, expected);
        assert_eq!(ledger.total(), 1250);
    }
    #[test]
    fn long_run_invariants() {
        let mut world = World::new(42, 20, 4);
        let cash = world.cash_total();
        for _ in 0..36_500 { world.tick(); }
        assert_eq!(world.day, 36_500);
        assert_eq!(world.cash_total(), cash);
    }
    #[test]
    fn food_trade_survives_beyond_initial_cash_buffers() {
        let mut world = World::new(42, 100, 10);
        let cash = world.cash_total();
        for _ in 0..3_650 {
            world.tick();
        }
        for _ in 0..365 {
            let need = world.population();
            let daily = world.tick();
            assert!(daily.food_consumed >= need / 2);
            assert!(world.workers() > 0);
        }
        assert_eq!(world.cash_total(), cash);
    }
    #[test]
    fn deterministic_replay() {
        let mut a = World::new(42, 20, 4);
        let mut b = World::new(42, 20, 4);
        for _ in 0..730 { a.tick(); b.tick(); }
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
    }
    #[test]
    fn initial_housing_shock_lowers_rent() {
        let mut a = World::new(42, 20, 4);
        let mut b = a.clone();
        b.add_housing(500);
        a.tick(); b.tick();
        assert!(b.prices.daily_rent < a.prices.daily_rent);
    }
    #[test]
    fn lower_fertility_reduces_population() {
        let mut a = World::new(42, 20, 4);
        let mut b = a.clone();
        b.set_fertility(0);
        for _ in 0..3_600 { a.tick(); b.tick(); }
        assert!(b.population() < a.population());
    }
}

#[cfg(test)]
mod recovery_tests;
