use dirlens::{measure, scan_children};
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dirlens-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("big/sub")).unwrap();
    fs::create_dir_all(dir.join("small")).unwrap();
    fs::write(dir.join("big/a.bin"), vec![0u8; 4096]).unwrap();
    fs::write(dir.join("big/sub/b.bin"), vec![0u8; 1024]).unwrap();
    fs::write(dir.join("small/c.txt"), b"hello").unwrap();
    fs::write(dir.join("top.txt"), vec![0u8; 100]).unwrap();
    dir
}

#[test]
fn measure_sums_recursively() {
    let dir = fixture("measure");
    let total = measure(&dir);
    assert_eq!(total.size, 4096 + 1024 + 5 + 100);
    assert_eq!(total.files, 4);
    assert!(total.is_dir);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn scan_children_sorts_desc_and_excludes() {
    let dir = fixture("scan");
    let children = scan_children(&dir, &[]);
    assert_eq!(children.len(), 3);
    assert_eq!(children[0].path.file_name().unwrap(), "big");
    assert_eq!(children[0].size, 5120);

    let filtered = scan_children(&dir, &["big".to_string()]);
    assert_eq!(filtered.len(), 2);
    assert!(filtered.iter().all(|e| e.path.file_name().unwrap() != "big"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn measure_missing_path_is_zero() {
    let entry = measure(&PathBuf::from("/definitely/not/here-dirlens"));
    assert_eq!(entry.size, 0);
    assert_eq!(entry.files, 0);
}

#[test]
fn extension_stats_and_largest() {
    use dirlens::{extension_stats, largest_files, ScanOptions};
    let dir = fixture("ext");
    let stats = extension_stats(&dir, &ScanOptions::default());
    assert_eq!(stats[0].0, "bin");
    assert_eq!(stats[0].1, 5120);
    assert_eq!(stats[0].2, 2);
    let top = largest_files(&dir, &ScanOptions::default(), 1);
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].size, 4096);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_hidden_skips_dotfiles() {
    use dirlens::{measure_with, ScanOptions};
    let dir = fixture("hidden");
    fs::write(dir.join(".secret"), vec![0u8; 1000]).unwrap();
    let all = measure_with(&dir, &ScanOptions::default());
    let visible = measure_with(&dir, &ScanOptions { exclude: vec![], no_hidden: true });
    assert_eq!(all.size - visible.size, 1000);
    fs::remove_dir_all(&dir).unwrap();
}
