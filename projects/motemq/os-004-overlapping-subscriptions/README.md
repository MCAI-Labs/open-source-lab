# OS-004 · 删掉一条订阅，为什么另一条重叠的订阅还在？

皮哥 · 沐宸AI · 开源工坊

**摘要**　同一客户端同时订阅精确主题和带通配符的路径。逐条删除两条过滤器，观察一个客户端的候选资格怎样由剩下的订阅维持。

**English summary**　Three observations show that deduplicating an ordinary routing candidate is separate from deleting a filter. One peer remains a candidate after its exact filter is removed and drops out after its second filter is removed.

前置课 · [OS-003](https://www.mcai-labs.com/open-source-lab/os-003/)

**发布日期**　2026-12-22

## 两条订阅，一位候选

客户端 `a` 同时订阅 `sensor/room1/temp` 和 `sensor/+/temp`。客户端 `b` 订阅 `sensor/#`。查询 `sensor/room1/temp` 时，`a` 在普通候选集合只出现一次。这个去重发生在查询阶段，树的两个不同节点仍各自保留它的订阅。

删除路径由客户端 ID 和原过滤器决定。路由索引沿该路径递归向下，更新终点的计数，节点为空时向上剪枝。删掉精确订阅后，通配符路径仍在。只有第二条也删掉，普通候选里的 `a` 才消失。

| 代码 | 核对点 |
| --- | --- |
| [普通候选合并](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/routes.rs#L32-L55) | 多节点结果按客户端 ID 合并 |
| [按路径删除](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/routes.rs#L102-L127) | 空节点剪枝及普通订阅计数 |
| [上游重叠删除回归](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/routes.rs#L187-L207) | 观察共享组在普通订阅操作后的状态 |

## 复跑实验

从本仓库根目录运行。命令将[验证代码](../../../experiments/front40/motemq-probes.rs)追加到临时源码，首次构建需要获取 Cargo 依赖。本轮使用 macOS 与 Rust 1.100.1。

```sh
lab_root="$(pwd)"
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/motemq.git "$sandbox/motemq"
cd "$sandbox/motemq"
git checkout --detach 76953bc4342d74faf73415010164ef3747ddb71d
cat "$lab_root/experiments/front40/motemq-probes.rs" >> crates/mqtt-router/src/routes.rs
cargo test --locked -p mqtt-router os004_overlap_after_remove -- --nocapture
```

每次复跑使用新的临时目录。验证结束后退出该目录，再清理你创建的临时副本。

## 把三个时点放在一张表

| 查询时点 | `a` 仍然命中的过滤器 | 预期候选 | 实测（排序后） |
| --- | --- | --- | --- |
| 删除前 | 精确过滤器、单层通配符 | `a`、`b` | `["a", "b"]` |
| 删掉 `a` 的精确过滤器 | 单层通配符 | `a`、`b` | `["a", "b"]` |
| 再删掉 `a` 的单层通配符 | 无 | `b` | `["b"]` |

测试通过 1 项。每一步使用同一个查询主题，`b` 是控制组。本课观察普通候选索引。下一课 [OS-005](https://www.mcai-labs.com/open-source-lab/os-005/) 切换到会话记录检查状态变化。

## FAQ

**列表里原本只有一个 `a`，怎么知道有两条订阅？**　候选去重隐藏的是重叠的命中次数。要验证路径状态，可以像本课一样逐条移除，并在每一步重新查询。

**删了 `a` 的精确订阅，`b` 会受到影响吗？**　`b` 的客户端 ID 和路径都不同，这三次查询始终保留它。

<details>
<summary>练习 · 交换删除顺序</summary>

先删 `sensor/+/temp`，再删 `sensor/room1/temp`。第一次查询仍应有 `a` 和 `b`，第二次只剩 `b`。改顺序时同时更新两条日志的说明，便于复核。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
