# OS-007 · 从界面变化到总线写入，MoteFrame 把责任分在哪几层？

皮哥 · 沐宸AI · 开源工坊

**摘要**　把一个 6×2 红块缩成 2×2。用真实脏区比较、刷新和面板驱动连到记录器，追踪旧区域如何被 16 字节的黑色像素覆盖。

**English summary**　A host integration test connects MoteFrame scene comparison, repaint, DCS and a recording display bus. Shrinking a red rectangle produces an exact 4×2 damage region and two 8-byte black RGB565 payloads.

前置课 · [OS-006](https://www.mcai-labs.com/open-source-lab/os-006/)、[ER-008](https://www.mcai-labs.com/embedded-rust/er-008/)

**发布日期**　2026-12-22

## 为什么缩小元素也会产生写入？

初始场景在 `(1, 2)` 绘制一个宽 6、高 2 的红块。新场景只画宽 2、高 2 的红块。若只更新红块的新范围，原来右边的四列还会留着红色。逐像素比较找出变成背景色的 4×2 区块，再从新场景绘制该区块。

| 层 | 输入 | 输出 | 代码 |
| --- | --- | --- | --- |
| 场景 | 坐标、大小和颜色 | 旧、新两个可绘制场景 | [缩小回归用例](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-ui/tests/damage.rs#L95-L122) |
| 脏区 | 同一尺寸里的两个场景 | 变化像素的包围盒 | [damage_cooperative](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-ui/src/refresh.rs#L328-L379) |
| 像素 | 脏区与新场景 | 分行的 RGB565 像素 | [repaint_cooperative](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-ui/src/refresh.rs#L267-L314) |
| 传输 | 每行矩形和像素 | DCS 地址、写命令和数据字节 | [DCS 发送方法](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-display/src/lib.rs#L181-L246) |

## 复跑实验

从本仓库根目录运行。命令将[验证代码](../../../experiments/front40/moteframe-layers.rs)追加到临时源码，首次构建需要获取 Cargo 依赖。本轮使用 macOS 与 Rust 1.100.1。

```sh
lab_root="$(pwd)"
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/moteframe.git "$sandbox/moteframe"
cd "$sandbox/moteframe"
git checkout --detach 492b937d2210599caca4ff0671f00da1b052484f
cat "$lab_root/experiments/front40/moteframe-layers.rs" >> crates/moteframe-ui/tests/damage.rs
cargo test --locked -p moteframe-ui --test damage \
  os007_repaint_erased_pixels_reaches_display_bus -- --nocapture
```

每次复跑使用新的临时目录。验证结束后退出该目录，再清理你创建的临时副本。

## 按同一次改动核对结果

记录器接在 `DcsDisplay` 的 `DisplayBus` 接口。两行的列地址都是 3 到 6，行地址依次为 2 和 3。局部刷新使用的缓冲区足够盛放一行 4 个像素，因此每行各发送一次。列范围没有变化，第二行沿用缓存。

| 检查项 | 主机实测 |
| --- | --- |
| 脏区 | `Rect { x: 3, y: 2, width: 4, height: 2 }` |
| 第一行面板命令 | `0x2a [0,3,0,6]`，`0x2b [0,2,0,2]`，`0x2c []` |
| 第二行面板命令 | `0x2b [0,3,0,3]`，`0x2c []` |
| 像素载荷 | 两个全零载荷，各 8 字节，共 16 字节 |
| 刷新后待处理区域 | 空 |

贯通测试通过 1 项。另跑过上游脏区回归和上游 33 像素 DCS 写入回归，均通过。这里记录到的是发给虚拟总线的命令和数据，真实屏幕是否显示正确需要上板确认。

## FAQ

**为什么脏区没覆盖仍为红色的两列？**　这两个场景共享那两列像素，没有可见变化。

**16 字节是本次总线传输总量吗？**　这是 RGB565 像素载荷。面板命令、地址参数及板级事务开销另外计算。

<details>
<summary>练习 · 新红块改为宽 4</summary>

新场景占 `x=1..=4`，原场景占 `x=1..=6`。预测变黑的脏区为 `(5, 2, 2, 2)`，把列地址和每行载荷断言一起调整。两行都应发送 4 字节黑色像素。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
