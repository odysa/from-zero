# PC-only Mod 策略

移动端仅内置官方内容；PC 支持第三方 Mod。核心引擎保持 data-driven，官方内容同样使用 registry 和 schema。PC loader 与未来 Lua runtime 不编译进移动端。

首版：JSON 商品、需求、职业、行业、生产方式、技术、房产、政策、世界剧本。ID 使用 namespace:name。Manifest 包含 id、version、engine_version、dependencies。依赖拓扑排序、循环依赖检测、引用完整性和冲突校验；明确覆盖规则。

后续 PC 脚本候选 Lua，用于 NPC 策略、量化交易、政策和事件。Hook 包括 world_init、day_start/end、market_open、trade_executed、earnings_released、company_bankrupt、funding_round、ipo、month_end。脚本通过受限查询和命令接口参与，不直接修改账本；限制文件、网络、执行预算，提供确定性随机接口。具体解释器与沙盒待验证。

存档包含 Mod ID、版本、加载顺序、哈希与持久化状态。原版存档可在兼容引擎版本间手动迁移；modded 存档仅在依赖满足的 PC 加载。不承诺移除 Mod 后存档仍兼容。未来可增加 Mod Manager、SDK、Steam Workshop。
