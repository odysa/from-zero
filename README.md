> Development stopped on 2026-12-19. Existing results are preserved; IND6 full economic validation was not run. See [final status](HANDOFF.md) and [publication provenance](reports/PUBLICATION.md).

# From Zero

Mobile-first 单机经济社会模拟游戏。以 Victoria 3 的 POP、Needs、Production Methods 和 Markets 为参考，从普通劳动者成长为创业者、投资者与资本所有者。

## 已确定方向
- 当前实验内核为 Rust；网页/PWA 优先，通过 WASM Worker 在本地运行。最终语言选择仍待浏览器测量，历史 Go／原生方案见设计文档。
- iOS / Android 优先，PC 后续；第三方 Mod 仅 PC，官方内容配置化共享。
- 世界自主运行，玩家与 NPC 遵循共同经济规则；暂停、倍速、手动推进，关闭默认暂停。
- 人口、生育、死亡、迁移、住房、门面、产业、就业、商品供需、银行、一级与二级资本市场共同演化。
- 真实库存、实际交易、复式记账，不采用固定收益建筑或预设股票涨幅。

## 设计文档
- [产品与玩法](docs/game-design.md)
- [经济模拟内核](docs/economy.md)
- [人口与房地产](docs/demographics-property.md)
- [金融市场](docs/finance.md)
- [技术与平台架构](docs/architecture.md)
- [内容与 Mod](docs/modding.md)
- [开发路线与验收](docs/roadmap.md)
- [研究资料](docs/references.md)

状态：已有确定性 Rust 经济内核原型及长期场景验证，尚非完整可玩游戏。当前开发优先级与架构以 [HANDOFF.md](HANDOFF.md) 为准；浏览器个人经营体验、银行与资本市场尚待实现。模型及参数尚未校准，不代表实证预测。仓库许可待作者决定。

## 经济诊断

`World::tick_with_diagnostics()` 返回每日企业和人口组的结算记录，普通 `tick()` 保持原有路径。记录区分名义需求、可负担需求与实际成交，以及企业计划用工、可负担用工和实际用工。`cash_operating_surplus` 是销售收款减采购付款与工资，**不是权责发生制利润**；库存成本基础尚未实现。

```sh
cargo test
cargo run --release --example diagnostics -- reports/local-diagnostics
```

导出三种种子的最后一年每日分解，以及最后一天的逐企业和人口组数据。人口组并非单个家庭，记录不能说明组内收入或食物如何分配。

## 当前 core 更新：商店经营预算

新建世界会同时预留工资和缺少的进货款，并抵扣现有库存；不会先把全部现金用于雇工。五个配对种子的百年模拟中，最后一年食物满足率提高0.87–5.44个百分点，总工资提高6.27–10.89%，无员工商店日数全部下降。详细原始数据、限制与预先固定的验收条件见 [shop-budget报告](reports/shop-budget/REPORT.md)。这不是现实经济预测。

旧存档(code0)继续使用原规则，新存档(code3)记录新规则。历史对照可显式调用 `set_shop_budget(false)`。采购限制和库存转售两个未通过的候选规则没有并入默认内核。

```sh
cargo run --release --example shop_budget_experiment -- off 42 --header
cargo run --release --example shop_budget_experiment -- on 42 --header
```

共享机器上运行前须按当地资源协调规则取得时段；不要覆盖 reports 中封存的原始结果。浏览器开发暂缓，当前优先完善 core。

### Mill budget observation
The unchanged mill rules passed a five-seed observation screen with zero cash-limited
grain purchase events across 18.25 million mill-days. No mill budget policy was
adopted; see [the evidence and limitations](reports/mill-observation/REPORT.md).
