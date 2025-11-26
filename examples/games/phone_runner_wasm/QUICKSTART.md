# 🚀 快速开始 - Phone Runner

## 最简单的方式 (3 步)

### 1. 安装依赖

```bash
# 安装 Rust (如果还没有)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 添加 WASM 目标
rustup target add wasm32-unknown-unknown

# 安装工具链
cargo install wasm-bindgen-cli
```

### 2. 构建游戏

```bash
cd examples/games/phone_runner_wasm
chmod +x build.sh
./build.sh
```

### 3. 运行游戏

```bash
cd pkg
python3 -m http.server 8080
```

访问: http://localhost:8080

---

## 📦 选择版本

我们提供了两个版本:

### 版本 1: 基础版 (推荐新手)
- 文件: `phone_runner.rs`
- 特点: 纯 Bevy，无外部物理引擎
- 大小: ~3MB WASM
- 编译快: ~30 秒

### 版本 2: 完整版
- 文件: `phone_runner_physics.rs`
- 特点: 集成 Rapier 物理引擎
- 大小: ~8MB WASM
- 编译慢: ~2 分钟

修改 `Cargo.toml` 中的 `[[bin]]` 部分选择版本:

```toml
# 基础版
[[bin]]
name = "phone_runner"
path = "../phone_runner.rs"

# 或完整版
[[bin]]
name = "phone_runner"
path = "../phone_runner_physics.rs"
```

---

## 🎮 游戏操作

| 键盘 | 动作 |
|------|------|
| ↑↓←→ | 移动手机 |
| 空格 | 切换型号 |

---

## 💡 提示

### 更快的构建

```bash
# 使用开发模式 (更快)
cargo build --target wasm32-unknown-unknown
wasm-bindgen --out-dir ./pkg --target web \
    ../../../target/wasm32-unknown-unknown/debug/phone_runner.wasm
```

### 更小的文件

```bash
# 安装优化工具
cargo install wasm-opt

# 自动优化 (在 build.sh 中已包含)
wasm-opt -Oz phone_runner_bg.wasm -o phone_runner_bg_opt.wasm
```

### 在线托管

免费部署到:
- [GitHub Pages](https://pages.github.com/)
- [Vercel](https://vercel.com/)
- [Netlify](https://www.netlify.com/)
- [Cloudflare Pages](https://pages.cloudflare.com/)

---

## ❓ 遇到问题?

### WASM 无法加载
- ✅ 确保使用 HTTP 服务器 (不是 `file://`)
- ✅ 检查浏览器控制台错误

### 编译错误
```bash
# 清理重建
cargo clean
rm -rf pkg
./build.sh
```

### 性能问题
- 使用 Chrome/Edge (WebGPU 支持更好)
- 降低分辨率 (在代码中修改 `Resolution::HD2K`)

---

**准备好了吗? 运行 `./build.sh` 开始吧! 🎉**
