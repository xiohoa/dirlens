<div align="center">

<img src="assets/logo.png" width="128" alt="dirlens logo">

# dirlens

**一眼看清哪个文件夹最占空间的目录大小分析工具**

Rust · 零依赖 · 跨平台 · 彩色终端输出

[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Dependencies](https://img.shields.io/badge/dependencies-0-green)]()

</div>

---

## 简介

磁盘满了，却不知道空间被谁吃了？**dirlens** 递归统计一个目录下每个子文件夹和文件的大小，按占用从大到小排好，配上占比条形图，一眼定位大头。

无需安装任何依赖、无需配置文件、无需联网，单个二进制文件拷到哪都能跑。

![dirlens 运行截图](assets/screenshot.png)

## 核心功能

| 模块 | 能力说明 |
|---|---|
| 大小统计 | 递归汇总每个子目录/文件的字节数与文件数 |
| 占比可视化 | 条形图 + 百分比，谁占大头一目了然 |
| Top N | 只看最大的 N 个，其余合并成一行 |
| 多层展开 | `-d` 展开 1~5 层树形结构 |
| 排除目录 | `-e` 跳过 `target`、`node_modules` 等目录 |
| 人类可读 | 自动换算 B / KB / MB / GB / TB |
| 彩色输出 | 占比越热颜色越红（绿→黄→红），`--no-color` 可关 |
| 扩展名统计 | `--ext` 看哪种文件最占空间 |
| 最大文件 | `--largest N` 直接揪出最大的 N 个文件 |
| 灵活排序 | `--sort size/name/files`、`--reverse`、`--min-size 10MB` |
| JSON 输出 | `--json` 供脚本处理 |
| 隐藏文件 | `--no-hidden` 跳过 `.` 开头的文件/目录 |

## 与其他方案的差异

| 对比项 | dirlens | 系统 `du` |
|---|---|---|
| 输出 | 排序 + 条形图 + 百分比 | 一堆数字要自己比 |
| 依赖 | 零依赖单文件 | 系统自带 |
| 上手 | `dirlens 路径` 一条命令 | 记参数组合 |

## 环境要求

| 项目 | 要求 |
|---|---|
| Rust | 1.70 及以上（仅构建时需要） |
| 操作系统 | Windows / macOS / Linux |
| 网络 | 不需要 |

## 获取与使用方式

1. 克隆仓库：`git clone https://github.com/xiohoa/dirlens.git`
2. 进入目录：`cd dirlens`
3. 构建：`cargo build --release`
4. 运行：`./target/release/dirlens <路径>`（Windows 为 `target\release\dirlens.exe`）

也可以直接 `cargo run -- <路径>` 边编译边跑。

### 使用示例

```text
$ dirlens ~/Downloads
3.9 MB  /home/you/Downloads（3 个文件）
├──     3.8 MB  ████████████████████  98.8%  photos/
└──    48.8 KB  ░░░░░░░░░░░░░░░░░░░░   1.2%  docs/
```

```bash
dirlens                  # 分析当前目录
dirlens ~/Downloads      # 分析下载文件夹
dirlens . -n 5           # 只看最大的 5 个
dirlens . -d 2 -e target # 展开两层，排除 target
dirlens . -a             # 显示全部
dirlens ~/Downloads --ext        # 按扩展名统计
dirlens . --largest 10           # 最大的 10 个文件
dirlens . --min-size 10MB        # 只看 10MB 以上的
dirlens . --json                 # JSON 输出
```

### 参数说明

| 参数 | 说明 | 默认 |
|---|---|---|
| `[路径]` | 要分析的目录或文件 | 当前目录 |
| `-n, --top <N>` | 只显示最大的 N 个，0 表示全部 | 15 |
| `-d, --depth <N>` | 展开层级，1~5 | 1 |
| `-e, --exclude <名字>` | 排除指定名字，可多次使用 | 无 |
| `-a, --all` | 显示全部条目 | 关 |
| `--sort <方式>` | 排序 size / name / files | size |
| `--reverse` | 反转排序 | 关 |
| `--ext` | 按扩展名统计 | 关 |
| `--largest <N>` | 列出最大的 N 个文件 | 关 |
| `--min-size <大小>` | 只显示不小于该大小（如 10MB） | 0 |
| `--no-hidden` | 跳过隐藏文件/目录 | 关 |
| `--json` | JSON 输出 | 关 |
| `--no-color` | 关闭彩色（或设 `NO_COLOR`） | 自动 |
| `-h, --help` | 显示帮助 | — |
| `-v, --version` | 显示版本 | — |

退出码：成功 `0`；路径不存在或参数错误 `2`。

## 项目结构

```text
dirlens/
├── Cargo.toml        # 包定义，零外部依赖
├── src/
│   ├── lib.rs        # 核心：统计、格式化、条形图
│   └── main.rs       # 命令行入口与树形输出
├── assets/
│   ├── logo.svg / logo.png   # 软件图标
│   └── screenshot.png        # 运行截图
└── tests/
    └── scan.rs       # 集成测试
```

## 从源码构建与测试

```bash
cargo test            # 运行全部测试
cargo build --release # 构建发布版
```

## 常见问题

1. **统计结果和系统显示的不一样？** dirlens 统计的是文件实际字节数，不含文件系统块对齐与稀疏文件差异，与 `du --apparent-size` 口径一致。
2. **符号链接会重复计数吗？** 不会，符号链接按链接本身大小计，不跟随目标。
3. **没权限的目录怎么办？** 自动跳过，不中断整体统计。
4. **能分析单个文件吗？** 能，直接传文件路径即可。

## 参与贡献

欢迎提 Issue 和 PR。改动请先跑 `cargo test` 确保测试通过，并在 PR 里说明改了什么、为什么改。

## 免责声明与许可证

本项目按 [MIT 许可证](LICENSE) 开源。工具只读取文件元数据，不修改、不删除任何文件；使用结果仅供参考。
