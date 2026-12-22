# OS-005 · 设备断开再重连，哪些会话记录才需要重写？

皮哥 · 沐宸AI · 开源工坊

**摘要**　围绕 MoteMQ 的持久会话，用同一条回归测试辨认永久会话换连接、队列变化和有限有效期三类状态对存储批次的影响。

**English summary**　A pinned MoteMQ regression test compares unchanged permanent sessions, expired queued messages and finite expiry transitions. It asserts when storage batches contain operations.

前置课 · [OS-004](https://www.mcai-labs.com/open-source-lab/os-004/)

**发布日期**　2026-12-22

## 先确定哪部分跨重启保存

设备的 TCP 连接关掉了，服务端可能仍保留它的订阅和待交付消息。要判断是否重写会话，先确定持久字段变化。这个版本的 `stage_connection` 会检查 TTL 是否为 `u32::MAX`，新旧持久会话是否相等。如果两项同时成立，它提前返回。永久会话的连接切换不用更新离线到期时刻。有限 TTL 的会话走正常写入路径。

测试里「消息到期」和「会话有到期时间」分别建模。前者给队列中的消息设置 `expires_ms=100`，在恢复的副本上按时刻 100 清理。后者把会话 TTL 改为 60，再对比断开与重连产生的批次。

| 源码入口 | 要核对的字段 |
| --- | --- |
| [决定是否登记存储操作](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/lib.rs#L267-L283) | 永久 TTL、新旧会话相等、零 TTL |
| [上游持久会话回归](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/lib.rs#L1642-L1678) | 首次连接、断开、恢复、清除过期消息 |

## 复跑实验

从任意目录运行。命令使用上游原有测试，首次构建需要获取 Cargo 依赖。本轮使用 macOS 与 Rust 1.100.1。

```sh
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/motemq.git "$sandbox/motemq"
cd "$sandbox/motemq"
git checkout --detach 76953bc4342d74faf73415010164ef3747ddb71d
cargo test --locked -p mqtt-router permanent_session_reconnect_skips_only_unchanged_records
```

每次复跑使用新的临时目录。验证结束后退出该目录，再清理你创建的临时副本。

## 读批次的变化

| 用例 | 批次是否非空 | 上游实测断言 |
| --- | --- | --- |
| 首次登记永久会话 | 是 | 无旧记录，登记持久状态 |
| 永久会话状态相同，仅断开或重连 | 否 | 两个方向都跳过 |
| 恢复时移除一条已过期的队列消息 | 是 | 队列发生变化 |
| 永久 TTL 与有限 TTL 相互切换 | 是 | 两个方向都产生操作 |
| 有限 TTL 离线或重新上线 | 是 | 两个方向都产生操作 |
| 原永久会话替换成默认空会话 | 是 | 旧持久状态需要处理 |

测试通过 1 项。回归通过 `Batch::is_empty` 观察待写操作，证据覆盖会话写入决策。若要证实掉电恢复或写盘效果，需要另建存储集成测试和故障场景。

## FAQ

**只比对永久 TTL 就够了吗？**　还要检查新旧完整会话相等。队列内容变动会让提前返回的条件失效。

**为什么「到期消息」和「到期会话」单独看？**　消息的到期时间决定某条待交付记录是否应该删除。会话 TTL 决定连接断开后会话保留多久。

<details>
<summary>练习 · 在 99 时刻检查队列</summary>

在临时副本把 `message.expired(100)` 改为 `message.expired(99)`，并改成期待批次为空。该待交付消息还没达到 100，保留后新旧永久会话仍相同。先保留原测试，再添加新输入。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
