# 📱 Phone Runner - 横向滚屏手机碰撞游戏

一款使用 **Bevy Engine** + **WebAssembly** 开发的高性能 3D 横向滚屏游戏。

## ✨ 特性

### 🎮 核心功能
- ✅ **2K/4K 分辨率支持** - 2560×1440 / 3840×2160
- ✅ **120Hz 高刷新率** - 流畅的视觉体验
- ✅ **300+ 手机型号** - 实时切换不同造型
- ✅ **真实物理引擎** - Rapier 3D 物理系统
- ✅ **粒子碎片效果** - 碰撞时的动态粒子系统
- ✅ **多镜头系统** - 动态相机切换和震动效果
- ✅ **动态滤镜** - 实时后处理效果
- ✅ **动态音乐系统** - 基于游戏状态的音乐变化

### 🚀 技术栈
```
Bevy (主引擎)
  ├─ wgpu (WebGPU 渲染)
  ├─ Rapier (3D 物理)
  ├─ Web Audio API (音频)
  └─ WebAssembly (WASM)
```

## 🎯 操作说明

| 按键 | 功能 |
|------|------|
| `↑ ↓ ← →` | 移动手机 |
| `空格` | 切换手机型号 (300种) |
| `1-5` | 切换滤镜效果 |
| `C` | 切换相机视角 |

## 🛠️ 构建指南

### 前置要求

1. **安装 Rust**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. **添加 WASM 目标**
```bash
rustup target add wasm32-unknown-unknown
```

3. **安装 wasm-bindgen-cli**
```bash
cargo install wasm-bindgen-cli
```

4. **安装 wasm-pack (可选，用于优化)**
```bash
cargo install wasm-pack
```

5. **安装 wasm-opt (可选，用于体积优化)**
```bash
# macOS
brew install binaryen

# Ubuntu/Debian
sudo apt install binaryen

# Windows
# 从 https://github.com/WebAssembly/binaryen/releases 下载
```

### 📦 构建步骤

#### 方法 1: 使用构建脚本 (推荐)

```bash
cd examples/games/phone_runner_wasm
chmod +x build.sh
./build.sh
```

#### 方法 2: 手动构建

```bash
# 1. 构建 WASM
cargo build --target wasm32-unknown-unknown --release --bin phone_runner

# 2. 生成 JavaScript 绑定
wasm-bindgen --out-dir ./pkg \
    --target web \
    --no-typescript \
    ../../../target/wasm32-unknown-unknown/release/phone_runner.wasm

# 3. (可选) 优化 WASM 文件大小
wasm-opt -Oz --enable-simd \
    -o ./pkg/phone_runner_bg_opt.wasm \
    ./pkg/phone_runner_bg.wasm

# 4. 复制静态文件
cp index.html ./pkg/
```

### 🌐 运行游戏

```bash
# 启动本地服务器
cd pkg

# 方法 1: Python
python3 -m http.server 8080

# 方法 2: Node.js
npx serve

# 方法 3: Rust
cargo install simple-http-server
simple-http-server
```

访问: `http://localhost:8080`

## 📁 项目结构

```
phone_runner_wasm/
├── Cargo.toml              # 项目配置
├── build.sh                # 构建脚本
├── index.html              # WASM 加载器
├── README.md               # 本文档
└── pkg/                    # 构建输出目录
    ├── phone_runner_bg.wasm
    ├── phone_runner.js
    └── index.html
```

## 🎨 代码架构

### 声明式组件系统

```rust
// 组件定义
#[derive(Component)]
struct Phone {
    model_id: u32,
}

#[derive(Component)]
struct Particle {
    lifetime: Timer,
}

// 系统定义 - 纯函数
fn update_particles(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Particle)>,
    time: Res<Time>,
) {
    // 函数式处理
    query.iter_mut().for_each(|(entity, mut particle)| {
        if particle.lifetime.tick(time.delta()).finished() {
            commands.entity(entity).despawn();
        }
    });
}
```

### 物理引擎集成

```rust
// Rapier 物理组件
commands.spawn((
    // 视觉
    Mesh3d(mesh),
    MeshMaterial3d(material),
    Transform::default(),

    // 物理
    RigidBody::Dynamic,
    Collider::cuboid(0.5, 0.5, 0.5),
    Velocity::default(),
    ActiveEvents::COLLISION_EVENTS,
));
```

### JavaScript 互操作

```rust
// Rust 调用 JavaScript
#[cfg(target_arch = "wasm32")]
{
    if let Some(window) = web_sys::window() {
        let audio = js_sys::Reflect::get(&window, &"audioEngine".into())?;
        // 调用 JavaScript 音频 API
    }
}
```

## 📊 性能优化

### WASM 优化配置

```toml
[profile.wasm-release]
opt-level = "z"     # 体积优化
lto = true          # 链接时优化
codegen-units = 1   # 单一代码生成单元
```

### 预期性能

| 分辨率 | 目标帧率 | 实际帧率 (Chrome) |
|--------|---------|------------------|
| 1920×1080 | 60 FPS | 60 FPS |
| 2560×1440 | 120 FPS | 90-120 FPS |
| 3840×2160 | 120 FPS | 60-90 FPS |

*测试环境: Apple M1, Chrome 120+*

## 🎵 音频系统

### Web Audio API 集成

```javascript
class DynamicAudioEngine {
    constructor() {
        this.context = new AudioContext();
    }

    // 碰撞音效
    playCollisionSound() {
        const osc = this.context.createOscillator();
        // 动态音频生成
    }

    // 音乐强度调整
    updateIntensity(intensity) {
        // 根据游戏状态调整音乐
    }
}
```

## 🐛 故障排除

### 常见问题

1. **WASM 加载失败**
   - 确保使用本地服务器 (HTTP/HTTPS)
   - 检查浏览器是否支持 WebAssembly

2. **帧率低**
   - 降低分辨率设置
   - 检查是否启用硬件加速
   - 使用 Chrome/Edge (更好的 WebGPU 支持)

3. **物理不工作**
   - 确保 `bevy_rapier3d` 版本兼容
   - 检查控制台错误信息

### 调试模式

启用物理调试可视化:
```rust
.add_plugins(RapierDebugRenderPlugin::default())
```

## 📝 开发路线

- [x] 基础游戏框架
- [x] 物理引擎集成
- [x] 粒子系统
- [x] 动态音乐
- [ ] 更多手机模型 (glTF)
- [ ] 关卡系统
- [ ] 分数和排行榜
- [ ] 多人模式 (WebRTC)

## 📄 许可证

本项目基于 MIT/Apache-2.0 双许可证 (与 Bevy 相同)

## 🙏 致谢

- [Bevy Engine](https://bevyengine.org/) - 游戏引擎
- [Rapier](https://rapier.rs/) - 物理引擎
- [wgpu](https://wgpu.rs/) - WebGPU 渲染

## 🔗 相关资源

- [Bevy 官方文档](https://bevyengine.org/learn/)
- [Rapier 用户指南](https://rapier.rs/docs/)
- [WebAssembly 书籍](https://rustwasm.github.io/book/)

---

**Made with ❤️ using Bevy + Rust + WebAssembly**
