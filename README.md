<div align="center">

<img src="assets/logo.png" width="128" alt="dirlens logo">

# dirlens

**一眼看清哪个文件夹最占空间**

Rust · 零依赖 · Windows / macOS / Linux 全平台 · 中文彩色输出

[![Release](https://img.shields.io/github/v/release/xiohoa/dirlens)](https://github.com/xiohoa/dirlens/releases)
[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Dependencies](https://img.shields.io/badge/dependencies-0-green)]()

</div>

---

## 为什么做它

磁盘满了，却不知道空间被谁吃了。系统自带的 `du` 只吐一堆数字，还要自己 `sort`、自己比大小。dirlens 一条命令把每个文件夹占多少、占几成、里面多少文件，排好序画成条形图摆在你面前——大头在哪，一眼就看到。

无需安装任何依赖、无需配置文件、无需联网，单个二进制文件拷到哪都能跑。

## 演示

![dirlens 运行截图](assets/screenshot.png)

读图方法很简单：

- 第一行是总大小和文件总数，先知道一共多大；
- 每行一个子文件夹（或文件），从大到小排，条形图越长、颜色越红，占得越多；
- 百分比告诉你它占总量的几成，括号里是里面有多少个文件；
- 想往下钻一层加 `-d 2`，只想看前几个加 `-n 5`，想知道哪种文件最占地方加 `--ext`。

## 安装

### 一键安装（Linux / macOS）

```bash
curl -sSfL https://raw.githubusercontent.com/xiohoa/dirlens/main/install.sh | sh
```

脚本会自动识别系统和架构，下载对应发行包并装到 `/usr/local/bin`（可用 `DIRLENS_INSTALL_DIR` 改目录）。

### 下载发行包（全平台）

到 [Releases](https://github.com/xiohoa/dirlens/releases) 按你的系统下载，解压即用：

| 系统 | 架构 | 文件 |
|---|---|---|
| Windows | x86_64（绝大多数电脑） | `dirlens-<版本>-windows-x86_64.zip` |
| Windows | ARM64 | `dirlens-<版本>-windows-aarch64.zip` |
| macOS | Apple Silicon（M 系列） | `dirlens-<版本>-macos-aarch64.tar.gz` |
| macOS | Intel | `dirlens-<版本>-macos-x86_64.tar.gz` |
| Linux | x86_64 | `dirlens-<版本>-linux-x86_64.tar.gz` |
| Linux | ARM64 | `dirlens-<版本>-linux-aarch64.tar.gz` |

解压后把 `dirlens`（Windows 为 `dirlens.exe`）放到任意目录，在终端里运行即可；想随处调用就把它所在的目录加进 `PATH`。每个发行包附带 `SHA256SUMS.txt` 可校验完整性。

> macOS 首次运行若被拦截：右键点文件选「打开」，或执行 `xattr -d com.apple.quarantine ./dirlens`。

### Cargo

```bash
cargo install --git https://github.com/xiohoa/dirlens
```

### 从源码构建

```bash
git clone https://github.com/xiohoa/dirlens.git
cd dirlens
cargo build --release
./target/release/dirlens <路径>   # Windows 为 target\release\dirlens.exe
```

## 概览

dirlens 递归统计一个目录下每个子文件夹和文件的大小与文件数，默认只显示最大的 15 个、其余合并成一行，不刷屏。占比条按热力配色（绿→黄→红），越占空间越醒目；没权限的目录自动跳过，不会中途报错停下。

除了「哪个文件夹大」，它还能回答另外两个常见问题：`--ext` 看哪种扩展名的文件最占地方，`--largest 10` 直接揪出最大的 10 个文件。结果还能用 `--json` 输出给脚本处理。

## 用法

```bash
dirlens                       # 分析当前目录
dirlens ~/Downloads           # 分析指定目录
dirlens . -n 5                # 只看最大的 5 个
dirlens . -a                  # 显示全部，不合并
dirlens . -d 2                # 展开两层树形结构
dirlens . -e target -e .git   # 排除指定目录（可多次）
dirlens . --ext               # 按扩展名统计占用
dirlens . --largest 10        # 列出最大的 10 个文件
dirlens . --min-size 10MB     # 只看 10MB 以上的
dirlens . --sort files        # 按文件数排序（size / name / files）
dirlens . --reverse           # 反转排序
dirlens . --no-hidden         # 跳过隐藏文件/目录
dirlens . --json              # JSON 输出，供脚本处理
dirlens . --no-color          # 关闭彩色（或设 NO_COLOR 环境变量）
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

## 核心功能

| 模块 | 能力说明 |
|---|---|
| 大小统计 | 递归汇总每个子目录/文件的字节数与文件数 |
| 占比可视化 | 热力条形图 + 百分比，谁占大头一目了然 |
| Top N | 只看最大的 N 个，其余合并成一行 |
| 多层展开 | `-d` 展开 1~5 层树形结构 |
| 排除目录 | `-e` 跳过 `target`、`node_modules` 等目录 |
| 人类可读 | 自动换算 B / KB / MB / GB / TB |
| 扩展名统计 | `--ext` 看哪种文件最占空间 |
| 最大文件 | `--largest N` 直接揪出最大的 N 个文件 |
| 灵活排序 | `--sort size/name/files`、`--reverse`、`--min-size` |
| JSON 输出 | `--json` 供脚本处理 |
| 中文界面 | 输出、帮助、文档全中文 |
| 零依赖 | 单个二进制文件，无运行时、无配置文件 |

## 与其他方案的差异

| 对比项 | dirlens | 系统 `du` | 交互式工具（如 ncdu） |
|---|---|---|---|
| 输出 | 排序 + 热力条形图 + 百分比，一条命令看完 | 一堆数字，要自己排序比较 | 全屏交互界面，要按键操作 |
| 最大文件 | `--largest` 直接列 | 要自己 `find` + `sort` 拼 | 逐层点进去找 |
| 扩展名统计 | `--ext` 一键 | 无 | 无 |
| 脚本集成 | `--json` + 明确退出码 | 解析文本 | 不适合脚本 |
| 安装 | 单文件，全平台发行包 / 一键脚本 | 系统自带 | 需包管理器安装 |
| 语言 | 中文输出与文档 | 英文 | 英文 |

## 环境要求

| 项目 | 要求 |
|---|---|
| 操作系统 | Windows / macOS / Linux（x86_64 与 ARM64 均有发行包） |
| Rust | 1.70 及以上（仅从源码构建时需要） |
| 网络 | 不需要（安装时下载除外） |

## 项目结构

```text
dirlens/
├── Cargo.toml            # 包定义，零外部依赖
├── install.sh            # Linux/macOS 一键安装脚本
├── src/
│   ├── lib.rs            # 核心：统计、格式化、条形图
│   └── main.rs           # 命令行入口与树形输出
├── assets/
│   ├── logo.svg / logo.png   # 软件图标
│   └── screenshot.png        # 运行截图
└── tests/
    └── scan.rs           # 集成测试
```

## 构建与测试

```bash
cargo test            # 运行全部测试
cargo build --release # 构建发布版
```

每个版本标签（`v*`）会触发 GitHub Actions 在 Windows / macOS / Linux 多平台构建并测试，产物自动上传到对应 Release。

## 常见问题

1. **统计结果和系统显示的不一样？** dirlens 统计的是文件实际字节数，不含文件系统块对齐与稀疏文件差异，与 `du --apparent-size` 口径一致。
2. **符号链接会重复计数吗？** 不会，符号链接按链接本身大小计，不跟随目标。
3. **没权限的目录怎么办？** 自动跳过，不中断整体统计。
4. **能分析单个文件吗？** 能，直接传文件路径即可。
5. **Windows 上怎么运行？** 解压 zip 后在终端（PowerShell / CMD）里运行 `.\dirlens.exe <路径>`；把目录加进 `PATH` 后可直接敲 `dirlens`。

## 参与贡献

欢迎提 Issue 和 PR。改动请先跑 `cargo test` 确保测试通过，并在 PR 里说明改了什么、为什么改。

## 免责声明与许可证

本项目按 [MIT 许可证](LICENSE) 开源。工具只读取文件元数据，不修改、不删除任何文件；使用结果仅供参考。
