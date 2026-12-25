//! dirlens 核心逻辑：递归统计目录大小、格式化与条形图渲染。
//! 全部使用标准库，零外部依赖。

use std::fs;
use std::path::{Path, PathBuf};

/// 一个条目（文件或目录）的统计结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub size: u64,
    pub is_dir: bool,
    pub files: u64,
}

/// 递归统计路径大小。符号链接不跟随，避免循环与重复计数。
/// 无法读取的条目静默跳过（权限不足等），不中断整体统计。
pub fn measure(path: &Path) -> Entry {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => {
            return Entry {
                path: path.to_path_buf(),
                size: 0,
                is_dir: false,
                files: 0,
            }
        }
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Entry {
            path: path.to_path_buf(),
            size: meta.len(),
            is_dir: false,
            files: 1,
        };
    }
    let mut size = 0u64;
    let mut files = 0u64;
    if let Ok(read) = fs::read_dir(path) {
        for child in read.flatten() {
            let sub = measure(&child.path());
            size = size.saturating_add(sub.size);
            files = files.saturating_add(sub.files);
        }
    }
    Entry {
        path: path.to_path_buf(),
        size,
        is_dir: true,
        files,
    }
}

/// 列出目录的直接子条目并逐个统计，按大小降序排列。
/// `exclude` 中的名字（精确匹配文件名）会被跳过。
pub fn scan_children(dir: &Path, exclude: &[String]) -> Vec<Entry> {
    let mut out = Vec::new();
    if let Ok(read) = fs::read_dir(dir) {
        for child in read.flatten() {
            let name = child.file_name().to_string_lossy().into_owned();
            if exclude.iter().any(|e| e == &name) {
                continue;
            }
            out.push(measure(&child.path()));
        }
    }
    out.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));
    out
}

/// 把字节数格式化成人类可读形式（1024 进制）。
pub fn human(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

/// 生成占比条形图，`width` 为总格数。
pub fn bar(ratio: f64, width: usize) -> String {
    let ratio = ratio.clamp(0.0, 1.0);
    let filled = (ratio * width as f64).round() as usize;
    let filled = filled.min(width);
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

/// 占比百分比，保留一位小数；总数为 0 时返回 0.0。
pub fn percent(part: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        part as f64 * 100.0 / total as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_formats_units() {
        assert_eq!(human(0), "0 B");
        assert_eq!(human(512), "512 B");
        assert_eq!(human(1024), "1.0 KB");
        assert_eq!(human(1536), "1.5 KB");
        assert_eq!(human(1024 * 1024), "1.0 MB");
        assert_eq!(human(3 * 1024 * 1024 * 1024), "3.0 GB");
    }

    #[test]
    fn bar_renders_ratio() {
        assert_eq!(bar(0.0, 10), "░░░░░░░░░░");
        assert_eq!(bar(1.0, 10), "██████████");
        assert_eq!(bar(0.5, 10), "█████░░░░░");
        assert_eq!(bar(2.0, 4), "████");
    }

    #[test]
    fn percent_handles_zero_total() {
        assert_eq!(percent(5, 0), 0.0);
        assert_eq!(percent(1, 4), 25.0);
    }
}
