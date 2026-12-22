# MoteFrame · 微构

先读[低内存 UI 示例](https://github.com/byx-darwin/moteframe/tree/main/examples/ui-low-memory)，再看 `tests/render.rs` 如何分别断言像素内容与写入次数。试着解释：如果省掉像素内容比较，一张全黑的错误画面能否通过次数检查？

[从 ER-001 的计算模型开始](https://github.com/MCAI-Labs/embedded-rust/tree/main/09-graphics/er-001-screen-refresh)

## 教程

- [OS-006 · MoteFrame 换一种总线接法，显示驱动需要跟着改吗？](os-006-display-transport/)
- [OS-007 · 从界面变化到总线写入，MoteFrame 把责任分在哪几层？](os-007-display-layers/)
