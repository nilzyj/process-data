# 动漫/电视剧进度追踪器

一个使用 Rust + egui 开发的桌面应用，用于追踪动漫和电视剧的观看进度。

## 功能特性

- ✅ 添加动漫或电视剧项目
- ✅ 记录当前观看进度（集数）
- ✅ 点击 +1 按钮增加进度
- ✅ 自动标记已完成状态
- ✅ 按状态筛选（全部/进行中/已完成）
- ✅ 可视化进度条
- ✅ 数据持久化保存（JSON 格式）
- ✅ 删除项目功能

## 前置要求

需要安装 Rust 开发环境：

### Windows

访问 https://rustup.rs/ 下载 rustup-init.exe

或使用 winget:
```bash
winget install Rustlang.Rustup
```

### Linux/macOS

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## 安装和运行

1. 克隆或进入项目目录:
```bash
cd D:\Code\github\process\anime-tracker
```

2. 编译并运行:
```bash
cargo run
```

首次运行会下载依赖并编译，需要几分钟时间。

3. 发布版本（优化编译）:
```bash
cargo build --release
```

编译后的可执行文件位于 `target/release/anime-tracker.exe`

## 使用说明

### 添加项目
1. 在顶部输入项目名称
2. 输入总集数
3. 选择类型（动漫/电视剧）
4. 点击"添加"按钮

### 更新进度
- 点击每个项目右侧的"➕ 1"按钮，当前集数会加 1
- 当进度达到总集数时，自动标记为"已完成"

### 筛选项目
- 点击顶部的筛选按钮：全部/进行中/已完成

### 删除项目
- 点击项目右侧的垃圾桶图标🗑

## 数据存储

数据保存在运行目录下的 `anime_tracker_data.json` 文件中，格式如下：

```json
[
  {
    "name": "进击的巨人",
    "media_type": "Anime",
    "current_episode": 15,
    "total_episodes": 75,
    "status": "InProgress"
  }
]
```

## 技术栈

- **Rust** - 系统编程语言
- **egui** - 即时模式 GUI 框架
- **eframe** - egui 的应用框架
- **serde** - 序列化/反序列化
- **serde_json** - JSON 支持

## 项目结构

```
anime-tracker/
├── Cargo.toml          # 项目配置和依赖
├── src/
│   └── main.rs         # 主程序代码
└── README.md           # 说明文档
```

## 许可证

MIT
