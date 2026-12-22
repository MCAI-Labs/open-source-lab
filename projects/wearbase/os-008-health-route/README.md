# OS-008 · WearBase 的一个健康检查，经过哪些路由和测试？

皮哥 · 沐宸AI · 开源工坊

**摘要**　从 WearBase 的应用构建追到 GET /health，运行同一个路由入口的进程内测试，并区分能回答健康探针和业务依赖可用两件事。

**English summary**　WearBase is built with its real application route registration in a host test. The health endpoint returns HTTP 200 and plain ok; the fixture uses in-memory sessions and a mock identity provider.

前置课 · [OS-001](https://www.mcai-labs.com/open-source-lab/os-001/)、[RS-005](https://www.mcai-labs.com/rust-course/rs-005/)

**发布日期**　2026-12-22

## 从响应字符串反向追到挂载位置

看到 `health()` 返回 `"ok"`，我们只知道这个函数的结果。还要确认 `GET /health` 真的被挂到了应用路由里。WearBase 的入口先通过 `app::configure` 创建应用构建器，应用把路由登记交给 `routes::register`。后者将这个请求直接交给 `operations::health`。

| 层 | 源码 | 核查问题 |
| --- | --- | --- |
| 应用构建 | [configure 与路由挂载](https://github.com/byx-darwin/wearbase/blob/32050f56cafd3a98df4f99107452fab170206bc5/apps/server/src/app.rs#L157-L187) | 真实服务与测试是否复用应用构建 |
| 路由 | [register](https://github.com/byx-darwin/wearbase/blob/32050f56cafd3a98df4f99107452fab170206bc5/apps/server/src/routes/mod.rs#L10-L24) | `/health` 是否走通用路由 |
| 处理器 | [health](https://github.com/byx-darwin/wearbase/blob/32050f56cafd3a98df4f99107452fab170206bc5/apps/server/src/http/handlers/operations.rs#L5-L7) | 返回值如何形成 |
| 集成测试 | [进程内请求断言](https://github.com/byx-darwin/wearbase/blob/32050f56cafd3a98df4f99107452fab170206bc5/apps/server/tests/application_routes.rs#L15-L48) | 测试是否走应用入口 |

## 复跑实验

从任意目录运行。命令使用上游原有测试，首次构建需要获取 Cargo 依赖。本轮使用 macOS 与 Rust 1.100.1。

```sh
sandbox="$(mktemp -d)"
git clone --no-checkout https://github.com/byx-darwin/wearbase.git "$sandbox/wearbase"
cd "$sandbox/wearbase"
git checkout --detach 32050f56cafd3a98df4f99107452fab170206bc5
cargo test --locked -p wearbase-server --test application_routes \
  test_should_mount_operations_and_both_admin_transports -- --exact
```

每次复跑使用新的临时目录。验证结束后退出该目录，再清理你创建的临时副本。

## 请求确实经过了应用

测试使用临时应用目录、内存会话和模拟身份提供者，在同一进程发出请求。测试通过 1 项，覆盖下面这些断言。

| 请求 | 测试预期与核对的结果 |
| --- | --- |
| `GET /health` | HTTP 200，响应包含 `ok` |
| `GET /api/version` | HTTP 200，响应包含本次版本夹具 `route-test-version` |
| `GET /api/admin/v1/session` | 未登录得到 HTTP 401 |
| `POST /pb/admin/v1/AuthService/GetSession` | 未登录得到 HTTP 401，响应类型为 `application/x-protobuf` |

其中 `/health` 的处理器本身直接返回 `ok`。因此可用它检查应用是否能处理这一路请求。数据库探活、真实登录和队列供给能力各有需要验证的入口。

## FAQ

**测试会访问已部署的 WearBase 吗？**　进程内运行的测试创建自己的应用，不需要公网服务或用户账号。

**怎么知道 `/health` 的内容是 `ok`？**　源码显示处理器返回静态字符串。现有测试用 `assert_see` 检查包含关系。如果需要把格式固定为完整响应体，可单独补全等断言。

<details>
<summary>练习 · 为什么 /api/version 要带 /api？</summary>

回到路由注册，找版本处理器放在哪个路由组里。核对 `routing.api` 与通用 `routing.routes` 的区别，再用上游测试中两个请求的路径相互印证。

</details>

---

原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，配套验证代码采用 MIT。转载或改编请署名沐宸AI、链接原文和许可并注明修改。上游源码遵循各自仓库的许可。详见[本仓库许可](../../../LICENSE)和[开源工坊学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/series/content-roadmap.md#开源工坊)。
