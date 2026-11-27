# AGENTS.md — Argus-Frontend 仓库宪法

Rust + Leptos 0.6 CSR → WASM 医保智能审计与行政处罚前端（`Trunk` 构建，本地端口 `8888`，代理 `/api/` 与 `/agent/` 至 `http://localhost:18883`）。**最高风险区 = 行政处罚 7 阶段状态机流转（`Stage Descriptor`）与 SSE 流式事件解析（`Agent Event` / `ReadableStream`）**。

本文件为唯一权威宪法，冲突时以本文件为准；指针所指详情不在此复读。

## 一、死门禁（违反即缺陷）

1. **领域词汇一致**：严格遵守 `CONTEXT.md` 术语契约（使用 `Punishment Stage`、`Inspection Task`、`Stage Descriptor`、`Agent Session`、`Agent Event` 等标准概念），严禁与后端/旧版散落别名混用。
2. **状态机单源映射**：修改 `100`–`180` 阶段流转或 `/insp/tasks/*` 接口调用前，必须核对 `.agents/skills/audit_context/SKILL.md`，禁止越级跃迁或私自重命名接口契约。
3. **端口防呆与零盲试**：`8888` 或代理后端 `18883` 白屏/连接失败时，先用 `netstat -ano | findstr ":8888 :18883"` 排查占用 PID，严禁循环重开空白浏览器。
4. **UI 审美与视口底线**：修改或新增页面组件后，必须走 `frontend-ui-guard` 核查（消除容器套娃与机械字段标签，遵循 `1920×1080` 黄金视口与 `375×812` 响应式验收）。

## 二、验证命令（验收只认退出码）

| 门禁项 | 命令 | 说明 |
| :--- | :--- | :--- |
| 类型与编译检查 | `cargo check` | Rust / WASM 静态编译检查 |
| 单测回归 | `cargo test` | Rust 领域逻辑与契约单测 |
| 生产包构建 | `trunk build` | 验证 `index.html` 与 WASM `dist/` 打包 |
| 本地联调服务 | `trunk serve --port 8888 --address 127.0.0.1 --disable-address-lookup --skip-version-check` | 禁用地址探测防挂起 |

## 三、按需指针目录（Single Source of Truth）

| 文档 / Skill | 何时查阅 |
| :--- | :--- |
| `CONTEXT.md` | 命名、领域概念、事件模型与接口边界存疑时 |
| `.agents/skills/audit_context/SKILL.md` | 修改行政处罚 7 阶段状态机、按钮权限或 `/insp/tasks/*` 端点时 |
| 全局 `frontend-ui-guard` | 设计/重构 UI、消除 AI 感、排查浏览器白屏或执行截图验收时 |
| 全局 `project-harness` | 维护仓库护栏、补充 Runbook 或收敛临时诊断脚本时 |
