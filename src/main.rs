use dirlens::{
    bar, extension_stats, human, json_escape, largest_files, measure_with, parse_size, percent,
    scan_children_with, Entry, ScanOptions, SortBy,
};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn usage() -> &'static str {
    "dirlens — 目录大小分析工具

用法:
    dirlens [路径] [选项]

选项:
    -n, --top <N>        只显示最大的 N 个条目（默认 15，0 表示全部）
    -d, --depth <N>      展开层级（默认 1，最大 5）
    -e, --exclude <名字>  排除指定名字的文件/目录，可多次使用
    -a, --all            显示全部条目（等同 --top 0）
        --sort <方式>    排序: size（默认）/ name / files
        --reverse        反转排序
        --ext            按扩展名统计占用
        --largest <N>    列出最大的 N 个文件
        --min-size <大小> 只显示不小于该大小的条目（如 10MB、512K）
        --no-hidden      跳过隐藏文件/目录（.开头）
        --json           以 JSON 输出（便于脚本处理）
        --no-color       关闭彩色输出（也可用 NO_COLOR 环境变量）
    -h, --help           显示帮助
    -v, --version        显示版本

示例:
    dirlens                       分析当前目录
    dirlens ~/Downloads --ext     看哪种文件最占空间
    dirlens . --largest 10        找最大的 10 个文件
    dirlens . -d 2 -e target      展开两层并排除 target
    dirlens . --json              JSON 输出"
}

struct Args {
    path: PathBuf,
    top: usize,
    depth: usize,
    opts: ScanOptions,
    sort: SortBy,
    reverse: bool,
    ext: bool,
    largest: Option<usize>,
    min_size: u64,
    json: bool,
    color: bool,
}

fn parse_args(argv: &[String]) -> Result<Option<Args>, String> {
    let mut args = Args {
        path: PathBuf::from("."), top: 15, depth: 1,
        opts: ScanOptions::default(), sort: SortBy::Size, reverse: false,
        ext: false, largest: None, min_size: 0, json: false,
        color: std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(),
    };
    let mut i = 0;
    while i < argv.len() {
        let need = |i: usize, what: &str| argv.get(i + 1).cloned().ok_or_else(|| format!("{what} 需要参数"));
        match argv[i].as_str() {
            "-h" | "--help" => { println!("{}", usage()); return Ok(None); }
            "-v" | "--version" => { println!("dirlens {VERSION}"); return Ok(None); }
            "-a" | "--all" => args.top = 0,
            "--reverse" => args.reverse = true,
            "--ext" => args.ext = true,
            "--json" => { args.json = true; args.color = false; }
            "--no-color" => args.color = false,
            "--no-hidden" => args.opts.no_hidden = true,
            "-n" | "--top" => { let v = need(i, "--top")?; i += 1;
                args.top = v.parse().map_err(|_| format!("--top 参数无效: {v}"))?; }
            "-d" | "--depth" => { let v = need(i, "--depth")?; i += 1;
                let d: usize = v.parse().map_err(|_| format!("--depth 参数无效: {v}"))?;
                args.depth = d.clamp(1, 5); }
            "-e" | "--exclude" => { let v = need(i, "--exclude")?; i += 1;
                args.opts.exclude.push(v); }
            "--sort" => { let v = need(i, "--sort")?; i += 1;
                args.sort = match v.as_str() {
                    "size" => SortBy::Size, "name" => SortBy::Name, "files" => SortBy::Files,
                    _ => return Err(format!("--sort 参数无效: {v}（可用 size/name/files）")),
                }; }
            "--largest" => { let v = need(i, "--largest")?; i += 1;
                args.largest = Some(v.parse().map_err(|_| format!("--largest 参数无效: {v}"))?); }
            "--min-size" => { let v = need(i, "--min-size")?; i += 1;
                args.min_size = parse_size(&v).ok_or_else(|| format!("--min-size 参数无效: {v}"))?; }
            other if other.starts_with('-') => {
                return Err(format!("未知选项: {other}\n\n{}", usage())); }
            other => args.path = PathBuf::from(other),
        }
        i += 1;
    }
    Ok(Some(args))
}

// ---------- 彩色 ----------
struct Palette { on: bool }
impl Palette {
    fn wrap(&self, code: &str, s: &str) -> String {
        if self.on { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
    }
    fn title(&self, s: &str) -> String { self.wrap("1;36", s) }
    fn dim(&self, s: &str) -> String { self.wrap("2", s) }
    fn dir(&self, s: &str) -> String { self.wrap("1;34", s) }
    fn size(&self, s: &str) -> String { self.wrap("1", s) }
    /// 占比越大颜色越热：绿 → 黄 → 红。
    fn bar_colored(&self, ratio: f64, width: usize) -> String {
        let b = bar(ratio, width);
        let code = if ratio >= 0.5 { "31" } else if ratio >= 0.2 { "33" } else { "32" };
        self.wrap(code, &b)
    }
}

fn entry_name(e: &Entry) -> String {
    e.path.file_name().map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| e.path.display().to_string())
}

fn print_level(dir: &Path, total: u64, args: &Args, pal: &Palette, level: usize, indent: &str) {
    let mut children = scan_children_with(dir, &args.opts, args.sort, args.reverse);
    children.retain(|e| e.size >= args.min_size);
    let hidden = if args.top > 0 && children.len() > args.top {
        Some(children.split_off(args.top))
    } else { None };
    let count = children.len();
    for (idx, entry) in children.iter().enumerate() {
        let last = idx + 1 == count && hidden.is_none();
        let branch = if last { "└──" } else { "├──" };
        let pct = percent(entry.size, total);
        let icon = if entry.is_dir { "📁" } else { "📄" };
        let name = entry_name(entry);
        let name_disp = if entry.is_dir { pal.dir(&format!("{name}/")) } else { name };
        let files_note = if entry.is_dir && entry.files > 0 {
            pal.dim(&format!(" ({} 个文件)", entry.files))
        } else { String::new() };
        println!("{indent}{} {} {} {:5.1}%  {icon} {name_disp}{files_note}",
            pal.dim(branch),
            pal.size(&format!("{:>10}", human(entry.size))),
            pal.bar_colored(pct / 100.0, 20),
            pct);
        if entry.is_dir && level < args.depth {
            let next = format!("{indent}{}", if last { "    " } else { "│   " });
            print_level(&entry.path, entry.size, args, pal, level + 1, &next);
        }
    }
    if let Some(rest) = hidden {
        let rest_size: u64 = rest.iter().map(|e| e.size).sum();
        let pct = percent(rest_size, total);
        println!("{indent}{} {} {} {:5.1}%  {}",
            pal.dim("└──"), pal.size(&format!("{:>10}", human(rest_size))),
            pal.bar_colored(pct / 100.0, 20), pct,
            pal.dim(&format!("…其余 {} 项", rest.len())));
    }
}

fn print_ext(args: &Args, pal: &Palette, total: u64) {
    println!("\n{}", pal.title("按扩展名统计"));
    let stats = extension_stats(&args.path, &args.opts);
    let show = if args.top > 0 { args.top } else { stats.len() };
    for (ext, size, count) in stats.iter().take(show) {
        let pct = percent(*size, total);
        println!("  {} {} {:5.1}%  .{ext} {}",
            pal.size(&format!("{:>10}", human(*size))),
            pal.bar_colored(pct / 100.0, 20), pct,
            pal.dim(&format!("({count} 个文件)")));
    }
}

fn print_largest(args: &Args, pal: &Palette, total: u64, n: usize) {
    println!("\n{}", pal.title(&format!("最大的 {n} 个文件")));
    for (i, f) in largest_files(&args.path, &args.opts, n).iter().enumerate() {
        let pct = percent(f.size, total);
        println!("  {:>2}. {} {:5.1}%  📄 {}",
            i + 1, pal.size(&format!("{:>10}", human(f.size))), pct, f.path.display());
    }
}

fn print_json(args: &Args, total: &Entry) {
    let children = scan_children_with(&args.path, &args.opts, args.sort, args.reverse);
    let mut items = String::new();
    for (i, e) in children.iter().enumerate() {
        if i > 0 { items.push(','); }
        items.push_str(&format!(
            "{{\"name\":\"{}\",\"path\":\"{}\",\"size\":{},\"is_dir\":{},\"files\":{},\"percent\":{:.1}}}",
            json_escape(&entry_name(e)), json_escape(&e.path.display().to_string()),
            e.size, e.is_dir, e.files, percent(e.size, total.size)));
    }
    let mut extra = String::new();
    if args.ext {
        let stats: Vec<String> = extension_stats(&args.path, &args.opts).iter()
            .map(|(ext, size, count)| format!(
                "{{\"ext\":\"{}\",\"size\":{},\"files\":{}}}", json_escape(ext), size, count))
            .collect();
        extra.push_str(&format!(",\"extensions\":[{}]", stats.join(",")));
    }
    if let Some(n) = args.largest {
        let files: Vec<String> = largest_files(&args.path, &args.opts, n).iter()
            .map(|f| format!("{{\"path\":\"{}\",\"size\":{}}}",
                json_escape(&f.path.display().to_string()), f.size))
            .collect();
        extra.push_str(&format!(",\"largest\":[{}]", files.join(",")));
    }
    println!("{{\"path\":\"{}\",\"total_size\":{},\"total_files\":{},\"entries\":[{}]{}}}",
        json_escape(&args.path.display().to_string()), total.size, total.files, items, extra);
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&argv) {
        Ok(Some(a)) => a,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => { eprintln!("错误: {e}"); return ExitCode::from(2); }
    };
    if !args.path.exists() {
        eprintln!("错误: 路径不存在: {}", args.path.display());
        return ExitCode::from(2);
    }
    let pal = Palette { on: args.color };
    if !args.path.is_dir() {
        let entry = measure_with(&args.path, &args.opts);
        if args.json {
            println!("{{\"path\":\"{}\",\"total_size\":{},\"total_files\":1,\"entries\":[]}}",
                json_escape(&args.path.display().to_string()), entry.size);
        } else {
            println!("{}  📄 {}", pal.size(&human(entry.size)), args.path.display());
        }
        return ExitCode::SUCCESS;
    }
    if std::io::stderr().is_terminal() && !args.json {
        eprint!("\r🔍 正在扫描 {} …", args.path.display());
    }
    let total = measure_with(&args.path, &args.opts);
    if std::io::stderr().is_terminal() && !args.json {
        eprint!("\r{}\r", " ".repeat(60));
    }
    if args.json {
        print_json(&args, &total);
        return ExitCode::SUCCESS;
    }
    println!("{}  {}  {}",
        pal.title("🔍 dirlens"),
        pal.size(&human(total.size)),
        pal.dim(&format!("{}（{} 个文件）", args.path.display(), total.files)));
    println!("{}", pal.dim(&"─".repeat(56)));
    print_level(&args.path, total.size, &args, &pal, 1, "");
    if args.ext { print_ext(&args, &pal, total.size); }
    if let Some(n) = args.largest { print_largest(&args, &pal, total.size, n); }
    ExitCode::SUCCESS
}
