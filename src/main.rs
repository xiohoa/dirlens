use dirlens::{bar, human, measure, percent, scan_children};
use std::path::PathBuf;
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
    -h, --help           显示帮助
    -v, --version        显示版本

示例:
    dirlens                  分析当前目录
    dirlens ~/Downloads      分析下载文件夹
    dirlens . -n 5           只看最大的 5 个
    dirlens . -d 2 -e target 展开两层并排除 target"
}

struct Args {
    path: PathBuf,
    top: usize,
    depth: usize,
    exclude: Vec<String>,
}

fn parse_args(argv: &[String]) -> Result<Option<Args>, String> {
    let mut args = Args {
        path: PathBuf::from("."),
        top: 15,
        depth: 1,
        exclude: Vec::new(),
    };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "-h" | "--help" => {
                println!("{}", usage());
                return Ok(None);
            }
            "-v" | "--version" => {
                println!("dirlens {VERSION}");
                return Ok(None);
            }
            "-a" | "--all" => args.top = 0,
            "-n" | "--top" => {
                i += 1;
                let v = argv.get(i).ok_or("--top 需要一个数字")?;
                args.top = v.parse().map_err(|_| format!("--top 参数无效: {v}"))?;
            }
            "-d" | "--depth" => {
                i += 1;
                let v = argv.get(i).ok_or("--depth 需要一个数字")?;
                let d: usize = v.parse().map_err(|_| format!("--depth 参数无效: {v}"))?;
                args.depth = d.clamp(1, 5);
            }
            "-e" | "--exclude" => {
                i += 1;
                let v = argv.get(i).ok_or("--exclude 需要一个名字")?;
                args.exclude.push(v.clone());
            }
            other if other.starts_with('-') => {
                return Err(format!("未知选项: {other}\n\n{}", usage()));
            }
            other => args.path = PathBuf::from(other),
        }
        i += 1;
    }
    Ok(Some(args))
}

fn print_level(dir: &std::path::Path, total: u64, args: &Args, level: usize, indent: &str) {
    let mut children = scan_children(dir, &args.exclude);
    let hidden = if args.top > 0 && children.len() > args.top {
        let rest: Vec<_> = children.split_off(args.top);
        Some(rest)
    } else {
        None
    };
    let count = children.len();
    for (idx, entry) in children.iter().enumerate() {
        let last = idx + 1 == count && hidden.is_none();
        let branch = if last { "└──" } else { "├──" };
        let name = entry
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| entry.path.display().to_string());
        let suffix = if entry.is_dir { "/" } else { "" };
        println!(
            "{indent}{branch} {:>10}  {} {:5.1}%  {name}{suffix}",
            human(entry.size),
            bar(percent(entry.size, total) / 100.0, 20),
            percent(entry.size, total),
        );
        if entry.is_dir && level < args.depth {
            let next_indent = format!("{indent}{}", if last { "    " } else { "│   " });
            print_level(&entry.path, entry.size, args, level + 1, &next_indent);
        }
    }
    if let Some(rest) = hidden {
        let rest_size: u64 = rest.iter().map(|e| e.size).sum();
        println!(
            "{indent}└── {:>10}  {} {:5.1}%  …其余 {} 项",
            human(rest_size),
            bar(percent(rest_size, total) / 100.0, 20),
            percent(rest_size, total),
            rest.len(),
        );
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&argv) {
        Ok(Some(a)) => a,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("错误: {e}");
            return ExitCode::from(2);
        }
    };
    if !args.path.exists() {
        eprintln!("错误: 路径不存在: {}", args.path.display());
        return ExitCode::from(2);
    }
    if !args.path.is_dir() {
        let entry = measure(&args.path);
        println!("{}  {}", human(entry.size), args.path.display());
        return ExitCode::SUCCESS;
    }
    let total = measure(&args.path);
    println!(
        "{}  {}（{} 个文件）",
        human(total.size),
        args.path.display(),
        total.files
    );
    print_level(&args.path, total.size, &args, 1, "");
    ExitCode::SUCCESS
}
