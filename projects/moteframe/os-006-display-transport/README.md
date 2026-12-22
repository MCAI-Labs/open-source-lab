# OS-006 · MoteFrame 换一种总线接法，显示驱动需要跟着改吗？

皮哥 · 沐宸AI · 开源工坊

**摘要**　把同一条 DCS 命令交给 MoteFrame 的独占与共享 SPI 适配器，测出命令和参数相同、片选与刷新时序不同的位置。

**English summary**　The same panel command goes through dedicated and shared SPI adapters at a pinned MoteFrame revision. Host-side recorders check the command bytes and control-line ordering.

前置课 · [ER-007](https://www.mcai-labs.com/embedded-rust/er-007/)

**发布日期**　2026-12-22

## 固定面板协议，再替换接法

一块智慧屏原先独占 SPI 控制器，下一块板把它和其他外设接到同一总线。屏幕仍接收同样的显示协议命令，不过写总线的责任变了。独占接法的板级代码持有 SPI、CS、DC。共享接法要从一个共享所有者取得设备，并把命令阶段和参数阶段放在同一次片选事务里。

`DcsDisplay<B>` 通过 `DisplayBus` 发送命令或像素。板级代码提供具体的 `B`，依旧需要按板子配置接线和时序。只要面板仍遵循这一套协议，屏幕命令本身可以由同一个驱动发出。

| 层级 | 固定版本中的入口 | 责任 |
| --- | --- | --- |
| 面板驱动 | [DcsDisplay](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-display/src/lib.rs#L44-L63) | 组织面板协议动作 |
| 传输契约 | [DisplayBus](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-core/src/lib.rs#L69-L86) | 同步发送命令和像素 |
| 独占 SPI | [SpiPanelBus](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-display/src/spi.rs#L28-L91) | 使用独占 SPI 和控制引脚 |
| 共享 SPI | [SharedPanelBus](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-display/src/shared.rs#L32-L55) | 用设备事务保持片选，写阶段之间显式等待 |

## 复跑实验

从本仓库根目录运行。命令将[验证代码](../../../experiments/front40/moteframe-transport.rs)追加到临时源码，首次构建需要获取 Cargo 依赖。本轮使用 macOS 与 Rust 1.100.1。

```sh
lab_root="$(pwd)"
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/moteframe.git "$sandbox/moteframe"
cd "$sandbox/moteframe"
git checkout --detach 492b937d2210599caca4ff0671f00da1b052484f
cat "$lab_root/experiments/front40/moteframe-transport.rs" >> crates/moteframe-display/tests/shared.rs
cargo test --locked -p moteframe-display --test shared -- --nocapture
```

每次复跑使用新的临时目录。验证结束后退出该目录，再清理你创建的临时副本。

## 核对命令和事务

两边都调用 `command(0x3a, &[0x05])`。十进制字节 58 和 5 分别对应 `0x3a` 与 `0x05`。CS 低表示本设备被选中，DC 低发命令，DC 高发数据。

| 路径 | 实测调用顺序 |
| --- | --- |
| 独占 | DC 低 → CS 低 → 命令 58 → DC 高 → 参数 5 → CS 高 |
| 共享 | CS 低 → DC 低 → 命令 58 → flush → DC 高 → 参数 5 → flush → CS 高 |

测试通过 2 项，包括上游共享事务回归和对照实验。共享记录器在写未完成时拒绝切换控制引脚，检查事务里的等待顺序。独占记录器代表同步写完。所有信号都是主机上的调用记录，确认物理时序还需要实机测量。下一课 [OS-007](https://www.mcai-labs.com/open-source-lab/os-007/) 把 UI 脏区接到这个边界。

## FAQ

**为什么共享路径会多两个 flush？**　底层 HAL 写入可能先进入队列。切 DC 前要等命令送完，事务结束拉高 CS 前要等数据送完。

**接好共享总线后，能给屏幕跟另一个设备用不同的 SPI 模式吗？**　这里的共享适配器契约要求遵守共享所有者已配置的模式，具体接法要回到板级约束核对。

<details>
<summary>练习 · 去掉参数会如何？</summary>

对共享适配器传入空参数，新预期只发送命令，不切到数据阶段。总线事务结束仍等待命令完成，再释放 CS。更新记录断言后就能用同一个测试检验。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
