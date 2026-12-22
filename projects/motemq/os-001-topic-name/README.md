# OS-001 · MoteMQ 怎样判断一个主题名能不能用？

皮哥 · 沐宸AI · 开源工坊 / Rust 与 MQTT

**摘要**　MQTT Topic 可以写 +、# 或空字符串吗？本文用 MoteMQ 的固定版本区分发布主题名、订阅过滤器和 MQTT 5 主题别名，复跑 UTF-8 字节边界和 Topic Name Invalid（0x90）报文解析用例。

**English summary**　This MoteMQ revision limits concrete topic names to 512 UTF-8 bytes. Its MQTT 5 parser can also decode an empty topic field when a Topic Alias is present. Six Rust tests check the validator and packet parser independently of broker routing or delivery.

## MQTT Topic 出现 0x90，先查哪三处？

- **发布主题名。** 先检查主题有没有误用 `+` 或 `#`，再检查 UTF-8 字节数和该 Broker 的实现上限。这版 MoteMQ 在主题校验失败时让解析器返回 `0x90`。
- **订阅过滤器。** `room/+/temp` 用于匹配主题。过滤器的校验与发布主题名是两条路径，可用 [OS-002 的对照实验](https://www.mcai-labs.com/open-source-lab/os-002/)核对两者。
- **MQTT 5 主题别名。** 主题字段为空时，检查报文中是否带有别名，再确认当前连接是否建立了对应映射。下面的实验只核验报文解析这一步。

## 01 · 同一个空字符串，为什么有两个答案？

先看两句判断。

1. 把空字符串交给 `valid_topic_name`，它会返回 `false`。
2. 把主题字段为空、携带别名 1 的 MQTT 5 PUBLISH 报文交给解析器，它可以返回 `Packet::Publish`。

两句都成立。关键在于 **调用方什么时候才调用校验函数**。如果你刚做完 [AI-001](https://github.com/MCAI-Labs/ai-coding/tree/main/03-context-engineering/ai-001-agents-md)，这次请把阅读范围从一个函数扩大到它的调用方。

## 02 · 沿着源码找分支

所有引用固定到 [MoteMQ 提交 76953bc](https://github.com/byx-darwin/motemq/commit/76953bc4342d74faf73415010164ef3747ddb71d) 的 `crates/mqtt-protocol/src/lib.rs`。

| 顺序 | 读哪里 | 记录什么 |
| --- | --- | --- |
| 1 | [主题名校验，第 24–27 行](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-protocol/src/lib.rs#L24-L27) | 先看非空、字节数和禁用字符。 |
| 2 | [PUBLISH 分支，第 700–712 行](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-protocol/src/lib.rs#L700-L712) | 只有非空主题才调用上面的函数。校验失败时返回 `0x90`。 |
| 3 | [属性解析，第 392–403 行](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-protocol/src/lib.rs#L392-L403) | 读到属性标识 `0x23` 时，取两个字节作为主题别名。 |
| 4 | [空主题分支，第 713–728 行](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-protocol/src/lib.rs#L713-L728) | 主题为空且没有别名时返回 [PROTOCOL_ERROR](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-protocol/src/lib.rs#L5-L8)，值为 `0x82`。 |

已有包含该提交的 MoteMQ 仓库时，可以在其根目录运行下面的只读命令。先找定义，再找第 709 行的调用。其他模块的命中项也值得继续追踪。

```sh
git grep -n 'valid_topic_name(' 76953bc4342d74faf73415010164ef3747ddb71d -- '*.rs'
```

## 03 · 亲手读一帧，再跑测试

下面是两个无载荷的 QoS 0 报文，数字均为十六进制。

```text
30 03 00 00 00
30 06 00 00 03 23 00 01
```

开头的 `30` 表示本例的 PUBLISH，第二个字节给出剩余长度。两帧的主题长度都是 `00 00`。第一帧属性长度为零。第二帧的 `03` 表示后面还有 3 个属性字节，`23 00 01` 表示主题别名 1。

**运行条件**　macOS、Linux 或 WSL，准备 Git、Rust 1.100.1、Cargo、curl 和 `sha256sum` 或 `shasum`。首次构建需要下载依赖。无需账号、设备或 Broker。在没有同名子目录的位置运行。

```sh
git clone --depth 1 https://github.com/MCAI-Labs/open-source-lab.git
cd open-source-lab/projects/motemq/os-001-topic-name
sh verify.sh
```

[验证脚本](verify.sh)只下载固定版本的协议库源文件，核对 SHA-256 后，在临时目录用[最小清单](Cargo.toml.in)和[依赖锁文件](Cargo.lock.in)编译。[测试代码](os001.rs)直接调用上游的 `valid_topic_name`、`read` 和 `Frame::packet(Version::V5)`。退出时清理临时目录。

如果已有 MoteMQ 的完整历史，在同一课时目录把下方路径换成本地仓库根目录。脚本用 `git show` 读取指定版本，不切换分支。

```sh
sh verify.sh /path/to/motemq
```

## 04 · 分开核对函数和报文

**第一层 · 直接调用函数**　前两项测试覆盖 11 个输入。以下预期已逐项用断言核对。

| 输入 | 预期 | 实测 |
| --- | --- | --- |
| 171 个 a、512 个 a、513 个 a | 通过、通过、拒绝 | `true`、`true`、`false` |
| 170 个「屏」加 aa、171 个「屏」 | 512 字节通过、513 字节拒绝 | `true`、`false` |
| 空字符串、`room/+/temp`、`room/#`、含空字符的 `a\0b` | 全部拒绝 | 全部为 `false` |
| `room/温度`、`/` | 均通过 | 均为 `true` |

**第二层 · 解析完整的 MQTT 5 报文**　每个用例先从内存读取帧，再检查解析结果。

| 主题字段 | 预期 | 实测 | 测试名 |
| --- | --- | --- | --- |
| `/` | 保留斜杠 | `Publish`，主题为 `/` | `slash_is_a_name` |
| `+` | 非法主题名 | `Err(0x90)` | `wildcard_is_rejected` |
| 空，无别名 | 协议错误 | `Err(0x82)` | `empty_without_alias` |
| 空，别名 1 | 保留别名 | `Publish`，主题为空，别名为 `Some(1)` | `empty_with_alias` |

在 macOS、Rust 1.100.1 上，在线取源和本地读取两条路径都得到以下结果。相同 6 项测试也在上游固定版本的临时工作区中通过。

```text
test result: ok. 6 passed; 0 failed
```

没有建立网络会话，也没有登记别名、执行权限检查或投递消息。这些返回值是解析器的结果，无法据此断言客户端会收到某个响应码。

## FAQ · 常见问题

### 为什么 171 个字母能通过，171 个「屏」却失败？

Rust 字符串的 `len()` 计算 UTF-8 字节。171 个 a 只占 171 字节，171 个「屏」占 513 字节。512 是这版函数的上限，不能推广为 MQTT 的通用上限。

### 订阅 room/+/temp 也一定失败吗？

不能这样推断。本课只测具体主题名和发布报文。订阅过滤器有独立的校验规则。

### 空主题加一个别名就一定能发布吗？

还要看连接上是否存在有效映射。解析器保留了数字 1，下一步需要检查会话怎样处理这个数字。

### 为什么有的错误是 0x90，有的是 0x82？

本课的 `+` 进入了非空主题校验，空主题则跳过该校验，解析属性后才检查别名。两条路径在不同位置返回错误。

### 下载失败或摘要不匹配怎么办？

检查网络和 GitHub 访问额度，或改用带本地路径的命令。浅克隆可能缺少指定提交。遇到摘要不匹配先核对来源与版本，不要跳过校验。依赖下载失败时另查 Cargo 的网络和缓存。

## 练习与参考解法

只改 `30 04 00 01 2F 00` 中的一个字节，让一个能通过的主题变成非法主题。怎样保证仍然是完整的帧？

<details>
<summary>查看参考解法</summary>

把 `2F`（斜杠）替换为 `2B`（加号）。两者都是一个字节，剩余长度、主题长度和属性长度都无需改变。对照 [os001.rs](os001.rs) 里的 `slash_is_a_name` 和 `wildcard_is_rejected`，解析结果从成功变成 `Err(0x90)`。

</details>

## 下一步

用[拆解模板](../../../templates/analysis.md)继续跟踪别名从解析到使用的路径。把源码推断和实际运行结果分别记下。

[回到 MoteMQ](../README.md) · [开源工坊](../../../README.md) · [学习导航](https://github.com/MCAI-Labs/roadmap) · [通用课程模板](https://github.com/MCAI-Labs/roadmap/blob/main/templates/lesson.md)

沐宸AI · 皮哥及贡献者。原创教程采用 CC BY 4.0，原创代码采用 MIT，第三方源码沿用上游许可。详见[许可说明](../../../LICENSE)。
