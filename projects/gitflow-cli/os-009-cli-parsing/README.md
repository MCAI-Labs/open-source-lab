# OS-009 · gitflow-cli 如何把命令行输入解析成一个动作？

皮哥 · 沐宸AI · 开源工坊

**摘要**　用本地 workflow recommend 命令对照完整参数、缺少必填参数和选项冲突，跟踪文本参数到类型化命令再到处理器。

**English summary**　The pinned gitflow-cli parser maps workflow recommend to typed command fields. Offline host tests distinguish a valid input path, a missing required flag and incompatible optional flags before execution.

前置课 · [RS-005](https://www.mcai-labs.com/rust-course/rs-005/)、[RS-008](https://www.mcai-labs.com/rust-course/rs-008/)

**发布日期**　2026-12-22

## 先让一串参数变成一个动作

在终端输入 `rgf workflow recommend --input task.json` 后，`clap` 先解释参数。外层命令是 `Commands::Workflow`，内层是 `WorkflowCommand::Recommend`。输入路径是必填的 `String`，离线对照结果路径可以省略，`--live` 仅当显式提供才启用。解析成功后，分派层将字段原样交给 `recommend::handle`。

| 顺序 | 固定版本 | 可验证的结果 |
| --- | --- | --- |
| 1 | [参数定义](https://github.com/byx-darwin/gitflow-cli/blob/acf59089a172cc048e9143c4ee5689897b237d4c/apps/cli/src/commands/workflow/mod.rs#L349-L359) | 必填路径、可选响应文件、参数互斥 |
| 2 | [解析回归测试](https://github.com/byx-darwin/gitflow-cli/blob/acf59089a172cc048e9143c4ee5689897b237d4c/apps/cli/src/main.rs#L574-L598) | 解析结果属于哪个枚举分支 |
| 3 | [命令分派](https://github.com/byx-darwin/gitflow-cli/blob/acf59089a172cc048e9143c4ee5689897b237d4c/apps/cli/src/commands/workflow/mod.rs#L403-L418) | 参数如何交给执行函数 |

## 复跑实验

从本仓库根目录运行。命令将[验证代码](../../../experiments/front40/gitflow-cli-probe.rs)追加到临时源码，首次构建需要获取 Cargo 依赖。本轮使用 macOS 与 Rust 1.100.1。

```sh
lab_root="$(pwd)"
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/gitflow-cli.git "$sandbox/gitflow-cli"
cd "$sandbox/gitflow-cli"
git checkout --detach acf59089a172cc048e9143c4ee5689897b237d4c
cat "$lab_root/experiments/front40/gitflow-cli-probe.rs" >> apps/cli/src/main.rs
cargo test --locked -p gitflow-cli --bin rgf \
  test_should_parse_workflow_recommendation_without_live_provider
cargo test --locked -p gitflow-cli --bin rgf \
  os009_recommend_requires_input -- --nocapture
```

每次复跑使用新的临时目录。验证结束后退出该目录，再清理你创建的临时副本。

## 有效、遗漏、冲突

测试调用 `Cli::try_parse_from`，整个过程不会打开 `task.json`，也不会请求模型。

| 输入 | 预期 | 实测 |
| --- | --- | --- |
| `rgf workflow recommend --input task.json` | 识别为推荐动作，默认离线 | `Recommend { live: false, response: None, .. }` |
| `rgf workflow recommend` | 必填项缺失 | `MissingRequiredArgument` |
| `rgf workflow recommend --input task.json --response saved.json --live` | 选项互斥，解析失败 | 返回错误 |

两个测试分别通过。测试关注参数和命令选择。文件读取是否成功、内容是否满足输入格式、建议本身是否合适，要到处理器阶段验证。

## FAQ

**文件路径写错也能通过解析吗？**　解析只需要得到一个字符串路径，文件是否存在通常由执行阶段判定。

**命令跑到什么地方才会请求在线服务？**　这里的测试停在解析函数。即使真实运行，是否使用配置的提供者还取决于显式 `--live` 和执行阶段的实现。

<details>
<summary>练习 · 只传 --response</summary>

把合法样例加上 `--response saved.json`，保留 `--input task.json` 且不传 `--live`。预测 `response` 变为 `Some("saved.json")`，`live` 保持 `false`。在解析断言里核对这两个字段。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
