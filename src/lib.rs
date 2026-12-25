//! dirlens 核心逻辑：递归统计目录大小、格式化与条形图渲染。
//! 全部使用标准库，零外部依赖。

use std::collections::BTreeMap;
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

/// 排序方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Size,
    Name,
    Files,
}

/// 扫描选项。
#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    pub exclude: Vec<String>,
    pub no_hidden: bool,
}

pub fn is_hidden_name(name: &str) -> bool {
    name.starts_with('.') && name.len() > 1
}

fn skipped(name: &str, opts: &ScanOptions) -> bool {
    opts.exclude.iter().any(|e| e == name) || (opts.no_hidden && is_hidden_name(name))
}

/// 递归统计路径大小。符号链接不跟随，避免循环与重复计数。
pub fn measure(path: &Path) -> Entry {
    measure_with(path, &ScanOptions::default())
}

pub fn measure_with(path: &Path, opts: &ScanOptions) -> Entry {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return Entry { path: path.to_path_buf(), size: 0, is_dir: false, files: 0 },
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Entry { path: path.to_path_buf(), size: meta.len(), is_dir: false, files: 1 };
    }
    let (mut size, mut files) = (0u64, 0u64);
    if let Ok(read) = fs::read_dir(path) {
        for child in read.flatten() {
            if skipped(&child.file_name().to_string_lossy(), opts) { continue; }
            let sub = measure_with(&child.path(), opts);
            size = size.saturating_add(sub.size);
            files = files.saturating_add(sub.files);
        }
    }
    Entry { path: path.to_path_buf(), size, is_dir: true, files }
}

pub fn sort_entries(entries: &mut [Entry], by: SortBy, reverse: bool) {
    match by {
        SortBy::Size => entries.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path))),
        SortBy::Name => entries.sort_by(|a, b| a.path.cmp(&b.path)),
        SortBy::Files => entries.sort_by(|a, b| b.files.cmp(&a.files).then_with(|| b.size.cmp(&a.size))),
    }
    if reverse { entries.reverse(); }
}

/// 列出目录的直接子条目并逐个统计。
pub fn scan_children(dir: &Path, exclude: &[String]) -> Vec<Entry> {
    scan_children_with(dir, &ScanOptions { exclude: exclude.to_vec(), no_hidden: false }, SortBy::Size, false)
}

pub fn scan_children_with(dir: &Path, opts: &ScanOptions, by: SortBy, reverse: bool) -> Vec<Entry> {
    let mut out = Vec::new();
    if let Ok(read) = fs::read_dir(dir) {
        for child in read.flatten() {
            if skipped(&child.file_name().to_string_lossy(), opts) { continue; }
            out.push(measure_with(&child.path(), opts));
        }
    }
    sort_entries(&mut out, by, reverse);
    out
}

/// 递归收集全部文件（不跟随符号链接）。
pub fn collect_files(dir: &Path, opts: &ScanOptions) -> Vec<Entry> {
    let mut out = Vec::new();
    collect_into(dir, opts, &mut out);
    out
}

fn collect_into(path: &Path, opts: &ScanOptions, out: &mut Vec<Entry>) {
    let meta = match fs::symlink_metadata(path) { Ok(m) => m, Err(_) => return };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        out.push(Entry { path: path.to_path_buf(), size: meta.len(), is_dir: false, files: 1 });
        return;
    }
    if let Ok(read) = fs::read_dir(path) {
        for child in read.flatten() {
            if skipped(&child.file_name().to_string_lossy(), opts) { continue; }
            collect_into(&child.path(), opts, out);
        }
    }
}

/// 最大的 N 个文件。
pub fn largest_files(dir: &Path, opts: &ScanOptions, n: usize) -> Vec<Entry> {
    let mut files = collect_files(dir, opts);
    sort_entries(&mut files, SortBy::Size, false);
    files.truncate(n);
    files
}

/// 按扩展名统计：(扩展名, 总字节, 文件数)，按大小降序。无扩展名记为 "(无)"。
pub fn extension_stats(dir: &Path, opts: &ScanOptions) -> Vec<(String, u64, u64)> {
    let mut map: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for f in collect_files(dir, opts) {
        let ext = f.path.extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .filter(|e| !e.is_empty())
            .unwrap_or_else(|| "(无)".to_string());
        let slot = map.entry(ext).or_default();
        slot.0 = slot.0.saturating_add(f.size);
        slot.1 += 1;
    }
    let mut out: Vec<_> = map.into_iter().map(|(k, (s, c))| (k, s, c)).collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// 解析 "10MB" / "512K" / "1024" 这类大小。
pub fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim().to_uppercase();
    let (num, mult) = if let Some(p) = s.strip_suffix("TB") { (p, 1u64 << 40) }
        else if let Some(p) = s.strip_suffix("GB") { (p, 1u64 << 30) }
        else if let Some(p) = s.strip_suffix("MB") { (p, 1u64 << 20) }
        else if let Some(p) = s.strip_suffix("KB") { (p, 1u64 << 10) }
        else if let Some(p) = s.strip_suffix('T') { (p, 1u64 << 40) }
        else if let Some(p) = s.strip_suffix('G') { (p, 1u64 << 30) }
        else if let Some(p) = s.strip_suffix('M') { (p, 1u64 << 20) }
        else if let Some(p) = s.strip_suffix('K') { (p, 1u64 << 10) }
        else if let Some(p) = s.strip_suffix('B') { (p, 1) }
        else { (s.as_str(), 1) };
    let v: f64 = num.trim().parse().ok()?;
    if v < 0.0 { return None; }
    Some((v * mult as f64) as u64)
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// 把字节数格式化成人类可读形式（1024 进制）。
pub fn human(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if bytes < 1024 { return format!("{bytes} B"); }
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 { value /= 1024.0; unit += 1; }
    format!("{value:.1} {}", UNITS[unit])
}

/// 生成占比条形图，`width` 为总格数（带八分之几的细粒度填充）。
pub fn bar(ratio: f64, width: usize) -> String {
    const PARTS: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];
    let ratio = ratio.clamp(0.0, 1.0);
    let total_eighths = (ratio * width as f64 * 8.0).round() as usize;
    let full = (total_eighths / 8).min(width);
    let mut s = "█".repeat(full);
    if full < width {
        let rem = total_eighths % 8;
        if rem > 0 { s.push(PARTS[rem]); }
        let used = s.chars().count();
        if used < width { s.push_str(&"░".repeat(width - used)); }
    }
    s
}

pub fn percent(part: u64, total: u64) -> f64 {
    if total == 0 { 0.0 } else { part as f64 * 100.0 / total as f64 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn human_formats_units() {
        assert_eq!(human(0), "0 B"); assert_eq!(human(1536), "1.5 KB");
        assert_eq!(human(3 * 1024 * 1024 * 1024), "3.0 GB");
    }
    #[test] fn bar_renders_ratio() {
        assert_eq!(bar(0.0, 10), "░░░░░░░░░░");
        assert_eq!(bar(1.0, 10), "██████████");
        assert_eq!(bar(0.5, 10), "█████░░░░░");
        assert_eq!(bar(2.0, 4), "████");
        assert_eq!(bar(0.06, 10).chars().count(), 10);
    }
    #[test] fn percent_handles_zero_total() {
        assert_eq!(percent(5, 0), 0.0); assert_eq!(percent(1, 4), 25.0);
    }
    #[test] fn parse_size_units() {
        assert_eq!(parse_size("1024"), Some(1024));
        assert_eq!(parse_size("10MB"), Some(10 << 20));
        assert_eq!(parse_size("1.5G"), Some(3 << 29));
        assert_eq!(parse_size("abc"), None);
    }
    #[test] fn json_escapes() {
        assert_eq!(json_escape("a\"b\\c"), "a\\\"b\\\\c");
    }
    #[test] fn hidden_detection() {
        assert!(is_hidden_name(".git")); assert!(!is_hidden_name("src"));
    }
}
