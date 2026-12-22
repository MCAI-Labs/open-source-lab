# 边界实验

固定版本和输入编码，分别构造 511、512、513 字节的无通配符主题，再保持长度不变，把末尾一个 ASCII 字母替换为 `+`。比较两轮结果，分清长度规则与字符规则。记录模板见[项目拆解](../templates/analysis.md)。

## 配套实验

这些测试在固定上游版本的临时源码目录执行，入口、复跑命令和结果见对应教程。

- [MoteMQ 主题与路由探针](front40/motemq-probes.rs) · OS-002、OS-003、OS-004
- [MoteFrame SPI 传输对照](front40/moteframe-transport.rs) · OS-006
- [MoteFrame 脏区与重绘贯通](front40/moteframe-layers.rs) · OS-007
- [gitflow-cli 必填参数探针](front40/gitflow-cli-probe.rs) · OS-009
