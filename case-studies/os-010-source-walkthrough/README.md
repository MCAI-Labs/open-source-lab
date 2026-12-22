# OS-010 · 怎样写一份别人能沿着引用查回源码的项目拆解？

皮哥 · 沐宸AI · 开源工坊

**摘要**　把前九课的阅读方法收束到一份可核对的拆解，记录固定版本、入口、最小输入、实测结果和边界，并对 MoteFrame 的脏区断言做一次独立复跑。

**English summary**　This capstone connects four pinned projects to reproducible claims. It shows how to record a source path, fixture, observed outcome and scope, with an independent reproduction of the MoteFrame damage test.

前置课 · [OS-007](https://www.mcai-labs.com/open-source-lab/os-007/)、[OS-008](https://www.mcai-labs.com/open-source-lab/os-008/)、[OS-009](https://www.mcai-labs.com/open-source-lab/os-009/)

**发布日期**　2026-12-22

## 从一句可以被推翻的判断开始

「MoteFrame 支持局部刷新」范围太大，读者很难复核。可以从已跑过的案例提炼成一句具体判断。「在 8×6 测试画布中，把坐标 `(1, 2)` 的 6×2 红块缩成 2×2，`damage_cooperative` 返回 `Rect::new(3, 2, 4, 2)`。」边界、输入和输出写在同一句里，知道源码版本之后，读者就能直接检查。

写拆解时先确定问题，再沿调用方向记录节点。每条引用写到函数或用例，附固定提交的行号。若证据只能证明第一段调用链，把下一段所需的额外实验写出来。仓库里有可填写的[源码拆解模板](../../templates/analysis.md)。

## 四个项目共用一张核对表

| 项目与固定版本 | 入口 | 最小输入 | 怎样复跑 | 结论范围 |
| --- | --- | --- | --- | --- |
| MoteMQ `76953bc` | [候选查询](https://github.com/byx-darwin/motemq/blob/76953bc4342d74faf73415010164ef3747ddb71d/crates/mqtt-router/src/routes.rs#L138-L162) | 三个过滤器，分别查三条主题 | [OS-003 路由测试](../../projects/motemq/os-003-route-candidates/) | 只观察普通候选集合 |
| MoteFrame `492b937` | [场景差异](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-ui/src/refresh.rs#L328-L379) | 红块从 6×2 缩到 2×2 | [OS-007 脏区与像素测试](../../projects/moteframe/os-007-display-layers/) | 主机比较与总线记录 |
| WearBase `32050f5` | [应用挂载](https://github.com/byx-darwin/wearbase/blob/32050f56cafd3a98df4f99107452fab170206bc5/apps/server/src/routes/mod.rs#L10-L24) | 进程内 `GET /health` | [OS-008 应用请求测试](../../projects/wearbase/os-008-health-route/) | 路由、响应及夹具范围 |
| gitflow-cli `acf5908` | [Recommend 参数声明](https://github.com/byx-darwin/gitflow-cli/blob/acf59089a172cc048e9143c4ee5689897b237d4c/apps/cli/src/commands/workflow/mod.rs#L349-L359) | 带与不带 `--input` 的参数数组 | [OS-009 解析测试](../../projects/gitflow-cli/os-009-cli-parsing/) | 命令枚举和参数错误 |

## 复查一段跨层调用链

把 OS-007 的结论拆为两个可分别检查的判断。上游[缩小场景回归](https://github.com/byx-darwin/moteframe/blob/492b937d2210599caca4ff0671f00da1b052484f/crates/moteframe-ui/tests/damage.rs#L95-L122)覆盖「场景输入到脏区」。本仓库的[贯通实验](../../experiments/front40/moteframe-layers.rs)覆盖「脏区到驱动与模拟总线」。用同一份固定源码，另一位复核者独立执行了第一条用例，结果为 1 项通过，4 项过滤。

```sh
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/moteframe.git "$sandbox/moteframe"
cd "$sandbox/moteframe"
git checkout --detach 492b937d2210599caca4ff0671f00da1b052484f
cargo test --locked -p moteframe-ui --test damage \
  test_should_include_erased_pixels_when_content_shrinks -- --exact
```

复核者使用了 `--offline`，因为依赖已经缓存。首次复跑请允许 Cargo 获取依赖。离开临时目录后可清理其源码副本。如果看到 `0 passed`，先检查测试名和是否启用了默认的 `damage` 特性。接受标准是选中该用例并通过。

## FAQ

**引用整份 README 行不行？**　README 能帮助定位主题。确认行为时，读者还需要找到代码入口和断言，以便比较你写的结论与源码的实际范围。

**如何复核主机测试里没有观察到的硬件结果？**　记录未覆盖项，给它另一个验收步骤。例如把面板命令的记录与逻辑分析仪测得的 SPI 波形对照，两份证据各自标明环境。

<details>
<summary>练习 · 把一句宽泛结论改成可复跑记录</summary>

把「健康检查代表 WearBase 全部正常」改写为「在固定版本的进程内测试里，向挂载后的应用请求 GET /health，得到 HTTP 200，响应含 ok」。引用 OS-008 的路由和测试，并记录真实业务依赖不在该用例范围内。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
