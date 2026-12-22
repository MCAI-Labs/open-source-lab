# OS-002 · 为什么订阅时能写通配符，发布时却要写具体主题？

皮哥 · 沐宸AI · 开源工坊

**摘要**　把同一组字符串送进 MoteMQ 的主题名和过滤器校验函数，找出它们对普通路径、单层通配符和多层通配符的不同约束。

**English summary**　Four inputs are passed to the pinned MoteMQ topic-name and filter validators. The experiment contrasts literal topics with whole-level MQTT wildcards and checks the placement of the multi-level wildcard.

前置课 · [OS-001](https://www.mcai-labs.com/open-source-lab/os-001/)

**发布日期**　2026-12-22

## 两个输入框，同一套斜杠

智慧屏向 `sensor/room1/temp` 发布一条温度读数。后台如果关心所有房间，就会订阅 `sensor/+/temp`。前者给这一条读数一个地址，后者描述接收方希望匹配的一族地址。

先按斜杠切成层级。发布函数 `valid_topic_name` 检查非空、UTF-8 最多 512 字节，并排除 `+`、`#` 和空字符。过滤器函数 `valid_filter` 允许某一层恰好是 `+`，允许最后一层恰好是 `#`。因此 `sensor/r+1/temp` 也不合规则，通配符占的是整个层级。

| 先读哪里 | 要找到的条件 |
| --- | --- |
| [具体主题名校验](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-protocol/src/lib.rs#L24-L27) | 字节上限和禁用字符 |
| [订阅过滤器校验](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-auth/src/lib.rs#L172-L183) | 单层、末尾多层和非法字符分支 |

## 复跑实验

从本仓库根目录运行。命令将[验证代码](../../../experiments/front40/motemq-probes.rs)追加到临时源码，首次构建需要获取 Cargo 依赖。本轮使用 macOS 与 Rust 1.100.1。

```sh
lab_root="$(pwd)"
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/motemq.git "$sandbox/motemq"
cd "$sandbox/motemq"
git checkout --detach 76953bc4342d74faf73415010164ef3747ddb71d
cat "$lab_root/experiments/front40/motemq-probes.rs" >> crates/mqtt-router/src/routes.rs
cargo test --locked -p mqtt-router os002_topic_and_filter -- --nocapture
```

每次复跑使用新的临时目录。验证结束后退出该目录，再清理你创建的临时副本。

## 对照两个布尔值

| 输入 | 发布主题名实测 | 订阅过滤器实测 | 理由 |
| --- | --- | --- | --- |
| `sensor/room1/temp` | `true` | `true` | 三层都为字面量 |
| `sensor/+/temp` | `false` | `true` | `+` 占一整层 |
| `sensor/#/temp` | `false` | `false` | `#` 后仍有一层 |
| `sensor/#` | `false` | `true` | `#` 位于最后一层 |

测试通过 1 项，四组输入均经断言核对。观察范围是两个校验函数。过滤器通过后还要由路由查询去匹配主题，下一课 [OS-003](https://www.mcai-labs.com/open-source-lab/os-003/) 展开这个过程。

## FAQ

**订阅能写具体主题吗？**　能。全是字面量时按具体路径匹配。

**通过过滤器校验就一定能收到消息吗？**　还要满足匹配和投递条件。这里测的是字符串语法，尚未建立会话，也没有发送报文。

<details>
<summary>练习 · 判断 sensor/#/ 和 sensor/+/humidity</summary>

先写两行预测，再把它们加进测试表。第一个过滤器会失败，尾部斜杠还会分出一层。第二个过滤器通过，单层通配符与后面的字面量可以共存。两个字符串都不能作为本课的具体发布主题。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
