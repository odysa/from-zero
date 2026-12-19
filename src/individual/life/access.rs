//! Transient observations, never serialized or used by economic decisions.
use crate::{Account, Money, Sector};
use crate::individual::labor_choice::LaborChoice;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hiring {
    pub firm: Account,
    pub sector: Sector,
    pub order: usize,
    pub planned: i64,
    pub wage_affordable: i64,
    pub budget: i64,
    pub accepts_sector: bool,
    pub already_employed: bool,
    pub earlier_hires: i64,
    /// Reconstructed budget at the rank boundary, even if not visited.
    pub at_rank: i64,
    pub visited: bool,
    pub hired: bool,
    pub wage: Money,
    pub total_hires: i64,
    pub residual: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retail {
    pub cash: Money,
    pub price: Money,
    pub affordable: i64,
    pub offered: i64,
    pub aggregate_affordable: i64,
    pub earlier_served: i64,
    /// Reconstructed from actual preceding purchases, not another market run.
    pub at_rank: i64,
    pub served: i64,
    pub paid: Money,
    pub unsold: i64,
    pub total_served: i64,
    pub turnover: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessDay {
    pub day: u64,
    pub account: Account,
    pub index: usize,
    pub rank: usize,
    pub effective_choice: LaborChoice,
    pub firms: Vec<Hiring>,
    pub retail: Retail,
    pub housing: Housing,
    pub aggregate_wages: Money,
    pub pool: Option<crate::individual::pool_rounding::PoolAudit>,
}

/// Cash and housing measured at settlement, before demographics and estate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Housing {
    pub reserve_population:i64, pub reserve_target:i128, pub spendable:Money,
    pub eligible:i64, pub withheld:i64, pub underfunded:bool,
    pub aggregate_submitted:i64, pub aggregate_withheld:i64, pub aggregate_underfunded:usize,
    pub fork:Option<crate::individual::food_reserve::HousingFork>,
    pub pre_food: Money, pub post_food: Money, pub post_rent: Money, pub post_pool: Money,
    pub next_food_price: Money, pub rent_price: Money, pub next_rent_price: Money,
    pub need: i64, pub affordable: i64, pub served: i64, pub unaffordable: i64, pub unserved: i64,
    pub rank: usize, pub available_at_turn: i64,
    pub aggregate_need: i64, pub aggregate_affordable: i64, pub occupied: i64,
    pub supply: i64, pub unused: i64, pub receipts: Money,
    pub landlord_before: Money, pub landlord_after: Money, pub landlord_post_pool: Money,
}
