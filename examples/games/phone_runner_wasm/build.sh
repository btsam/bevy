#!/bin/bash

# ============================================================================
# Phone Runner WASM 构建脚本
# ============================================================================

set -e

echo "🚀 开始构建 Phone Runner WASM 版本..."

# 颜色输出
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 检查依赖
echo -e "${BLUE}📦 检查构建依赖...${NC}"

if ! command -v rustup &> /dev/null; then
    echo "❌ 未找到 rustup，请先安装 Rust"
    exit 1
fi

if ! command -v wasm-pack &> /dev/null; then
    echo -e "${YELLOW}⚠️  未找到 wasm-pack，正在安装...${NC}"
    cargo install wasm-pack
fi

# 添加 WASM 目标
echo -e "${BLUE}🎯 添加 WASM 目标...${NC}"
rustup target add wasm32-unknown-unknown

# 清理旧构建
echo -e "${BLUE}🧹 清理旧构建文件...${NC}"
rm -rf pkg target

# 构建 WASM
echo -e "${BLUE}🔨 开始编译 WASM...${NC}"
cargo build --target wasm32-unknown-unknown --release --bin phone_runner

# 使用 wasm-bindgen 生成绑定
echo -e "${BLUE}🔗 生成 JavaScript 绑定...${NC}"
wasm-bindgen --out-dir ./pkg \
    --target web \
    --no-typescript \
    ../../../target/wasm32-unknown-unknown/release/phone_runner.wasm

# 优化 WASM 大小 (如果安装了 wasm-opt)
if command -v wasm-opt &> /dev/null; then
    echo -e "${BLUE}⚡ 优化 WASM 文件大小...${NC}"
    wasm-opt -Oz --enable-simd -o ./pkg/phone_runner_bg_opt.wasm ./pkg/phone_runner_bg.wasm
    mv ./pkg/phone_runner_bg_opt.wasm ./pkg/phone_runner_bg.wasm
else
    echo -e "${YELLOW}⚠️  未找到 wasm-opt，跳过优化步骤${NC}"
fi

# 复制静态文件
echo -e "${BLUE}📄 复制静态文件...${NC}"
cp index.html ./pkg/
cp -r assets ./pkg/ 2>/dev/null || echo "没有 assets 目录，跳过"

# 显示文件大小
echo -e "${GREEN}✅ 构建完成！${NC}"
echo ""
echo "📊 构建结果:"
ls -lh ./pkg/phone_runner_bg.wasm | awk '{print "   WASM 大小: " $5}'
echo ""
echo "🌐 启动本地服务器:"
echo "   cd pkg && python3 -m http.server 8080"
echo "   或使用: npx serve pkg"
echo ""
echo "🎮 然后访问: http://localhost:8080"
