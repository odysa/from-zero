# 技术架构

Go 经济引擎 + React/TypeScript/Vite 移动优先 UI，模块化单体。一套权威世界状态；平台桥接只处理指令和查询。桌面本地 HTTP JSON + SSE，Go embed 前端资源；移动端候选 gomobile/native bridge + WebView，需先验证 iOS 和 Android 真机与生命周期。无需微服务、Redis、Docker、认证、云服务器。

## 目录建议
```
cmd/simulate/          # headless CLI
cmd/desktop/           # desktop launcher
mobile/bridge/         # mobile adapter
internal/sim/          # World, Engine, Clock, Command
internal/economy/      # POP, needs, labor, production, company
internal/market/       # orders, matching, settlement
internal/property/     # land, housing, commercial units
internal/finance/      # ledger, banking, capital, exchange
internal/content/      # registry, schema
internal/statistics/   # GDP, CPI, historical series
internal/save/         # persistence
content/vanilla/       # built-in content
desktop/mod/           # PC-only loader and runtime
web/                   # shared mobile-first UI
```

## Runtime
单 simulation loop 独占写入。Command 先校验后执行；查询读取不可变快照或通过引擎串行执行。事件用于统计、新闻、Mod hook。首版无需异步事件总线、ECS 或并行模拟。

每日 Tick：处理指令→到期合同→家庭/企业计划→批发→生产→零售→结算→证券→统计→时钟。采购交付在投入消耗前结算；不同阶段需明确资金和库存可用性。每周就业、消费预算、房产匹配；每月人口、迁移、建设、投资与政策；每季财报。使用稳定 ID 顺序遍历 map，保存随机数完整状态，实现确定性回放。

存档首版版本化 JSON snapshot（原子写入、校验、备份），历史数据增长后考虑 SQLite。保存时间、随机状态、内容版本和哈希。进入后台保存并默认暂停。历史时间序列按需采样，移动端分批推进以便取消。

API 候选：GET world/player/market/company，POST action/time/save/load，GET events。移动端使用相同语义的本地桥接。前端不自行计算权威游戏状态。
