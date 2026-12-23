use omatreesize_core::*;
use std::path::PathBuf;

fn temp_base(tag: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("omatreesize-test-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    base
}

#[test]
fn deep_folder_size_and_child_sum() {
    // Original Explorer test: deep folders keep their real size.
    let base = temp_base("deep");
    let deep = base.join("a/b/c/d/e");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("big.bin"), vec![0u8; 700]).unwrap();
    std::fs::write(base.join("small.bin"), vec![0u8; 300]).unwrap();
    let ctx = ScanCtx::default();
    let root = scan_path(&base.to_string_lossy(), &ctx).unwrap();
    assert_eq!(root.size, 1000);
    assert_eq!(root.files, 2);
    let child_sum: u64 = root.children.iter().map(|c| c.size).sum();
    assert_eq!(child_sum, 1000);
    // Biggest child first.
    assert_eq!(root.children[0].name, "a");
    assert_eq!(root.children[0].size, 700);
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn cancelled_scan_stops() {
    let base = temp_base("cancel");
    std::fs::write(base.join("a.bin"), vec![0u8; 10]).unwrap();
    let ctx = ScanCtx::default();
    ctx.cancel();
    let root = scan_path(&base.to_string_lossy(), &ctx).unwrap();
    assert_eq!(root.size, 0);
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn largest_files_capped_and_sorted() {
    let base = temp_base("large");
    for (name, n) in [
        ("a.bin", 100usize),
        ("b.bin", 900),
        ("c.bin", 500),
        ("d.bin", 50),
    ] {
        std::fs::write(base.join(name), vec![0u8; n]).unwrap();
    }
    let limits = ScanLimits {
        large_cap: 2,
        ..ScanLimits::default()
    };
    let ctx = ScanCtx::new(limits);
    scan_path(&base.to_string_lossy(), &ctx).unwrap();
    let large = ctx.largest_files();
    assert_eq!(large.len(), 2);
    assert_eq!(large[0].name, "b.bin");
    assert_eq!(large[0].size, 900);
    assert_eq!(large[1].name, "c.bin");
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn children_cap_keeps_real_total() {
    let base = temp_base("cap");
    for i in 0..20 {
        std::fs::write(base.join(format!("f{i:02}.bin")), vec![0u8; 10]).unwrap();
    }
    let limits = ScanLimits {
        children_cap: 5,
        ..ScanLimits::default()
    };
    let ctx = ScanCtx::new(limits);
    let root = scan_path(&base.to_string_lossy(), &ctx).unwrap();
    assert_eq!(root.size, 200);
    assert_eq!(root.files, 20);
    assert_eq!(root.children.len(), 5);
    assert!(root.truncated);
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn depth_cap_keeps_real_total() {
    let base = temp_base("depth");
    let deep = base.join("a/b/c");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("x.bin"), vec![0u8; 123]).unwrap();
    let limits = ScanLimits {
        max_depth: 1,
        ..ScanLimits::default()
    };
    let ctx = ScanCtx::new(limits);
    let root = scan_path(&base.to_string_lossy(), &ctx).unwrap();
    assert_eq!(root.size, 123);
    assert_eq!(root.children[0].size, 123);
    assert!(root.children[0].truncated);
    assert!(root.children[0].children.is_empty());
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn node_budget_keeps_real_total() {
    let base = temp_base("budget");
    for d in 0..10 {
        let dir = base.join(format!("d{d}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("x.bin"), vec![0u8; 10]).unwrap();
    }
    let limits = ScanLimits {
        max_nodes: 3,
        ..ScanLimits::default()
    };
    let ctx = ScanCtx::new(limits);
    let root = scan_path(&base.to_string_lossy(), &ctx).unwrap();
    assert_eq!(root.size, 100);
    assert_eq!(root.files, 10);
    assert!(ctx.truncated.load(std::sync::atomic::Ordering::Relaxed));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn partials_grow_to_final() {
    let base = temp_base("partial");
    std::fs::write(base.join("a.bin"), vec![0u8; 40]).unwrap();
    std::fs::write(base.join("b.bin"), vec![0u8; 60]).unwrap();
    let ctx = ScanCtx::default();
    let mut partials = 0;
    let root = scan_with_partials(&base.to_string_lossy(), &ctx, |_p| partials += 1).unwrap();
    assert_eq!(root.size, 100);
    assert_eq!(partials, 2);
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn sort_modes() {
    let base = temp_base("sort");
    std::fs::write(base.join("zeta.bin"), vec![0u8; 10]).unwrap();
    std::fs::write(base.join("alpha.bin"), vec![0u8; 99]).unwrap();
    let ctx = ScanCtx::default();
    let mut root = scan_path(&base.to_string_lossy(), &ctx).unwrap();
    assert_eq!(root.children[0].name, "alpha.bin"); // size-desc default
    sort_tree(&mut root, "name-desc");
    assert_eq!(root.children[0].name, "zeta.bin");
    sort_tree(&mut root, "size-asc");
    assert_eq!(root.children[0].name, "zeta.bin");
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn percent_and_format() {
    assert_eq!(percent(50, 200), 25.0);
    assert_eq!(percent(10, 0), 0.0);
    assert_eq!(percent(300, 200), 100.0);
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(1536), "1.50 KB");
    assert_eq!(format_bytes(5 * 1024 * 1024), "5.00 MB");
    assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.00 GB");
}

#[test]
fn cache_key_stable_and_path_specific() {
    assert_eq!(cache_key("/home/z"), cache_key("/home/z"));
    assert_ne!(cache_key("/home/z"), cache_key("/home/z/a"));
}

#[test]
fn settings_normalize_clamps() {
    let mut s = Settings {
        theme: " ".into(),
        lang: "fr".into(),
        last_path: "/tmp".into(),
        max_depth: 99,
        children_cap: 1,
        large_cap: 99999,
    };
    s.normalize();
    assert_eq!(s.theme, "caramel");
    assert_eq!(s.lang, "en");
    assert_eq!(s.max_depth, 12);
    assert_eq!(s.children_cap, 10);
    assert_eq!(s.large_cap, 1000);
    let d = Settings::default();
    assert_eq!(d.theme, "caramel");
    assert_eq!(d.lang, "en");
}

#[test]
fn trash_guard_refuses_root_home_and_missing() {
    assert!(trash_guard("/").is_err());
    assert!(trash_guard("").is_err());
    assert!(trash_guard("/definitely/not/here-omatreesize").is_err());
    let home = home_dir().to_string_lossy().into_owned();
    assert!(trash_guard(&home).is_err());
}

#[test]
fn scan_missing_path_errors() {
    let ctx = ScanCtx::default();
    assert!(scan_path("/definitely/not/here-omatreesize", &ctx).is_err());
}

#[test]
fn expand_home_forms() {
    assert_eq!(expand_home("~"), home_dir());
    assert_eq!(expand_home("~/x"), home_dir().join("x"));
    assert_eq!(expand_home("/tmp/x"), PathBuf::from("/tmp/x"));
}
