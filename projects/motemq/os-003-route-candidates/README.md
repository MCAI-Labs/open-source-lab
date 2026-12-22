# OS-003 · 一条消息的主题，怎样找到候选订阅者？

皮哥 · 沐宸AI · 开源工坊

**摘要**　给 MoteMQ 路由索引添加三条普通过滤器，用三个主题检查字面量、单层通配符和末尾多层通配符如何合并候选订阅者。

**English summary**　A pinned MoteMQ routing test exercises literal, single-level and multi-level branches over three topics. The resulting peer IDs are candidate sets before publish delivery checks.

前置课 · [OS-002](https://www.mcai-labs.com/open-source-lab/os-002/)

**发布日期**　2026-12-22

## 从发布入口找第一份名单

报文解析得到具体主题后，路由器还要回答「哪些订阅和这条主题有关」。MoteMQ 将订阅按斜杠拆成树。走到某个层级时，可以顺着主题的字面量走，也可以走 `+`。如果当前位置有末尾 `#` 的孩子，这个分支也加入候选。在获取普通候选后，发布路径读取各会话的原过滤器做完整匹配，再决定消息如何分发。

| 顺序 | 代码 | 观察点 |
| --- | --- | --- |
| 1 | [解析发布报文](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-protocol/src/lib.rs#L700-L728) | 具体主题和属性先进入协议层 |
| 2 | [写入路由索引](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/routes.rs#L59-L75) | 过滤器写入相应节点 |
| 3 | [收集候选](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/routes.rs#L138-L162) | 同时查看字面量、`+` 和 `#` |
| 4 | [查阅会话并准备投递](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/messages.rs#L193-L228) | 原过滤器完整匹配、QoS 等判断仍在后面 |

## 先画三条路径

加入三条普通订阅，客户端 ID 依次为 `room`、`any`、`other`。过滤器依次为 `sensor/room1/temp`、`sensor/+/temp`、`sensor/room2/#`。若主题为 `sensor/room1/temp`，在 `sensor` 下分别沿 `room1` 与 `+` 继续，末尾都能抵达 `temp`。第三条只在 `room2` 分支下。

## 复跑实验

从本仓库根目录运行。命令将[验证代码](../../../experiments/front40/motemq-probes.rs)追加到临时源码，首次构建需要获取 Cargo 依赖。本轮使用 macOS 与 Rust 1.100.1。

```sh
lab_root="$(pwd)"
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/motemq.git "$sandbox/motemq"
cd "$sandbox/motemq"
git checkout --detach 76953bc4342d74faf73415010164ef3747ddb71d
cat "$lab_root/experiments/front40/motemq-probes.rs" >> crates/mqtt-router/src/routes.rs
cargo test --locked -p mqtt-router os003_candidates -- --nocapture
```

每次复跑使用新的临时目录。验证结束后退出该目录，再清理你创建的临时副本。

| 主题 | 预期普通候选 | 实测（排序后） |
| --- | --- | --- |
| `sensor/room1/temp` | `any`、`room` | `["any", "room"]` |
| `sensor/room2/temp` | `any`、`other` | `["any", "other"]` |
| `outside/room1/temp` | 空 | `[]` |

测试通过 1 项。排序只用来稳定输出。实验直接访问候选索引，无网络收包量或端到端投递证据。索引只取前八层，深层主题最后仍要用完整过滤器判断。下一课 [OS-004](https://www.mcai-labs.com/open-source-lab/os-004/) 检查同一客户端命中两条订阅后删除其中一条的行为。

## FAQ

**候选的排列能当作投递优先级吗？**　此处对 ID 作字典序排序仅服务于断言和阅读。

**共享订阅也会全部展开成普通候选吗？**　这一版把普通候选和共享组分开保存。该实验只加入普通过滤器。

<details>
<summary>练习 · 用 sensor/room2 复跑</summary>

剩余层数为零时，`sensor/room2/#` 仍能命中其父路径。预期只出现 `other`，因为其他两条都要求 `temp` 这一层。把这个输入和期望加到实验再跑一次。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
