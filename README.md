# Rust Argo-X

一个为 [Shuttle](https://www.shuttle.rs/) 平台原生设计的 Rust 应用。该项目通过管理 `xray` 和 `cloudflared` 两个二进制文件来提供代理订阅服务。

## 项目简介

本项目已完全使用 Rust 重写，其核心功能有两个：

1.  **代理服务部署**: 应用会自动下载并运行 `xray` (作为 `front`) 和 `cloudflared` (作为 `backend`)。它会启动一个本地的 `xray` 服务，然后使用 `cloudflared` 创建一个安全的 Argo 隧道，将本地的 `xray` 服务暴露到互联网。

2.  **订阅链接服务**: 应用运行一个高性能的 `axum` Web 服务器。该服务器通过一个安全的端点，为最终用户提供动态生成的代理订阅链接。

整个应用被设计为一个原生的 Shuttle 服务，利用 Rust 的异步特性以实现最高的性能和可靠性。

### 核心技术

- **后端**: Rust
- **Web 框架**: Axum
- **异步运行时**: Tokio
- **部署平台**: Shuttle

## 在 Shuttle 上部署

本项目为在 [Shuttle](https://www.shuttle.rs/) 上进行一键部署而优化。

### 环境准备

- 安装 `cargo-shuttle` 命令行工具: `cargo install cargo-shuttle`
- 登录您的 Shuttle 账户: `cargo shuttle login`

### 1. 创建项目

在项目根目录中，执行以下命令在 Shuttle 平台上启动项目：

```bash
cargo shuttle project start
```

### 2. 配置密钥 (环境变量)

使用 `cargo shuttle project secret` 命令来设置应用所需的环境变量。每添加一个密钥，应用都会自动重启以应用新的配置。

**必需的密钥:**

- `UID`: 用于代理客户端的用户 ID。
- `S_PATH`: 用于订阅链接的访问路径 (默认为 `UID` 的值)。

**用于固定隧道的密钥 (可选):**

- `A_DOMAIN`: 如果您想使用一个固定的 Cloudflare 隧道，请指定您的域名。
- `A_AUTH`: 与您的固定域名相对应的隧道 token。

*如果 `A_DOMAIN` 和 `A_AUTH` 未设置，应用将创建一个临时隧道，并自动生成订阅链接。*

**示例:**

```bash
cargo shuttle project secret add UID "your-custom-id"
cargo shuttle project secret add A_DOMAIN "your.domain.com"
cargo shuttle project secret add A_AUTH "your-argo-token"
```

### 3. 部署

使用一个简单的命令来部署您的应用：

```bash
cargo shuttle deploy
```

成功部署后，Shuttle 会为您提供一个公开的服务 URL。