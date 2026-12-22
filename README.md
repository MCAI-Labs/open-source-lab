# 📦 开源工坊 · 沐宸AI

[沐宸AI 技术网站](https://www.mcai-labs.com/) · [开源工坊专栏](https://www.mcai-labs.com/open-source-lab/)

从一个具体问题读开源项目。先固定版本，找到关键函数，再用边界条件检查自己的理解。产品源码由原仓库维护。

## 从 OS-001 开始

**首篇已上线教程 · [OS-001　MoteMQ 怎样判断一个主题名能不能用？](projects/motemq/os-001-topic-name/)** · [在线阅读 OS-001](https://www.mcai-labs.com/open-source-lab/os-001/)

从一条边界条件读到实现、调用点和回归测试。

**创刊篇 · [OS-000　干了15年研发，我决定重新学写代码](essays/os-000-opening/)** · [网站阅读](https://www.mcai-labs.com/open-source-lab/os-000/)

## 项目阅读地图

`projects/` 按开源项目组织，`engineering/` 收录工程实践，`case-studies/` 收录综合案例。`OS-001`、`OS-002` 是开源工坊的连续课号。OS-001 拆解 MoteMQ 的主题名校验，归在 `projects/motemq/`。OS-002～OS-010 延续这一课号，依阅读主题归入不同目录。OS-000 是放在 `essays/` 的创刊篇。每篇的前置要求与实验依据见[开源工坊选题与路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。

| 项目或主题 | 从这个问题开始 | 已上线课时 | 计划课时 |
| --- | --- | --- | --- |
| [MoteMQ](projects/motemq/) | 主题名的长度按字符还是字节计算？ | [OS-001 · MoteMQ 怎样判断一个主题名能不能用？](projects/motemq/os-001-topic-name/)<br>[OS-002 · 为什么订阅时能写通配符，发布时却要写具体主题？](projects/motemq/os-002-topic-filter/)<br>[OS-003 · 一条消息的主题，怎样找到候选订阅者？](projects/motemq/os-003-route-candidates/)<br>[OS-004 · 删掉一条订阅，为什么另一条重叠的订阅还在？](projects/motemq/os-004-overlapping-subscriptions/)<br>[OS-005 · 设备断开再重连，哪些会话记录才需要重写？](projects/motemq/os-005-session-writeback/) | 消息路由与持久会话（OS-011～OS-030 阶段） |
| [MoteFrame](projects/moteframe/) | 小缓冲区如何影响显示写入次数？ | [OS-006 · MoteFrame 换一种总线接法，显示驱动需要跟着改吗？](projects/moteframe/os-006-display-transport/)<br>[OS-007 · 从界面变化到总线写入，MoteFrame 把责任分在哪几层？](projects/moteframe/os-007-display-layers/) | 渲染、显示与设备模块（OS-031～OS-050 阶段） |
| [WearBase](projects/wearbase/) | 一个请求从路由到业务逻辑经过哪些层？ | [OS-008 · WearBase 的一个健康检查，经过哪些路由和测试？](projects/wearbase/os-008-health-route/) | 请求、业务层与后台流程（OS-051～OS-070 阶段） |
| [gitflow-cli](projects/gitflow-cli/) | 怎样区分 CLI 命令与 AI 的任务说明？ | [OS-009 · gitflow-cli 如何把命令行输入解析成一个动作？](projects/gitflow-cli/os-009-cli-parsing/) | 命令与配置（OS-071～OS-080 阶段） |
| [工程实践](engineering/) | 如何把变更与验收证据对应起来？ | 暂无 | 工程协作与发布检查（OS-081～OS-090 阶段） |
| [跨项目案例](case-studies/) | 如何复查一条跨层调用链？ | [OS-010 · 怎样写一份别人能沿着引用查回源码的项目拆解？](case-studies/os-010-source-walkthrough/) | 跨项目综合拆解（OS-091～OS-100 阶段） |

## 配套资料

[工程实践](engineering/) · [案例](case-studies/) · [实验](experiments/) · [拆解模板](templates/analysis.md) · [阅读资料](resources/)

[学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/learning-paths/open-source.md) · [全部课程](https://github.com/MCAI-Labs/roadmap) · [参与贡献](CONTRIBUTING.md) · [许可](LICENSE) · [MCAI Labs](https://github.com/MCAI-Labs)

---

原创代码采用 MIT，原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。转载或改编请署名、链接原文与许可，并注明修改。详见 [LICENSE](LICENSE)。
