# ACGS Network 客户端功能说明

## 已实现功能

### 1. OOBE (首次开机体验)
- **自动检测**: 应用启动时自动检查是否已完成 OOBE
- **多步骤向导**: 
  - 步骤 1: 环境检测和目录创建
  - 步骤 2: Java 17+ 版本检测
  - 步骤 3: EULA 用户协议确认
  - 步骤 4: 设置完成

### 2. 环境检测
- **目录创建**: 在用户 Documents 目录下创建 `acgsnetwork` 文件夹
- **锁文件**: 完成 OOBE 后创建 `oobe.lock` 文件标记完成状态

### 3. Java 环境检测
- **版本检查**: 自动检测系统中是否安装 Java 17 或更高版本
- **下载链接**: 如果未检测到合适版本，提供下载链接
- **重新检测**: 支持用户安装后重新检测

### 4. 用户协议 (EULA)
- **外部链接**: 打开浏览器查看 EULA 协议
- **确认机制**: 用户必须勾选同意才能继续

### 5. 主界面
- **欢迎界面**: 显示 "Hello World" 和基本信息
- **现代 UI**: 使用 Naive UI 组件库
- **响应式设计**: 适配不同屏幕尺寸

## 技术栈

### 前端
- **Vue 3**: 使用 Composition API
- **Naive UI**: 现代化 UI 组件库
- **Vite**: 快速构建工具

### 后端
- **Tauri**: 跨平台桌面应用框架
- **Rust**: 系统级功能实现
- **文件系统**: 目录和文件操作
- **进程调用**: Java 版本检测

## 目录结构

```
src/
├── App.vue                 # 主应用组件（路由逻辑）
├── components/
│   ├── OOBEPage.vue       # OOBE 向导页面
│   └── MainInterface.vue  # 主界面组件
└── main.js                # 应用入口

src-tauri/
├── src/
│   ├── main.rs           # Tauri 主程序
│   └── lib.rs            # Rust 后端逻辑
└── Cargo.toml            # Rust 依赖配置
```

## 使用流程

1. **首次启动**: 
   - 显示加载界面
   - 检测 OOBE 状态
   - 如果未完成 OOBE，进入向导

2. **OOBE 流程**:
   - 环境检测和目录创建
   - Java 版本检测（必须 17+）
   - EULA 协议确认
   - 完成设置

3. **正常使用**:
   - 直接进入主界面
   - 显示欢迎信息

## 配置文件位置

- **OOBE 锁文件**: `%USERPROFILE%\Documents\acgsnetwork\oobe.lock`
- **应用目录**: `%USERPROFILE%\Documents\acgsnetwork\`

## 外部链接

- **Java 下载**: https://go.acgstation.com/acgsnjava.html
- **EULA 协议**: https://go.acgstation.com/eula.html

## 后续扩展

主界面已准备好用于后续功能添加：
- 网络功能
- 文件管理
- 设置页面
- 用户账户
- 等等...
