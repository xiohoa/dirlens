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
