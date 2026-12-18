use std::fs::{FileTimes, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

fn mtime(path: &Path) -> SystemTime {
    std::fs::metadata(path).unwrap().modified().unwrap()
}

fn plant(case: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);

    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    for (name, body) in files {
        std::fs::write(dir.join(name), body).unwrap();
    }

    dir
}

#[test]
fn burned_rom_matches_the_bios_sources() {
    let sum = xtask::repo_root().unwrap().join("bios/vega68.rom.sum");
    let burned = std::fs::read_to_string(&sum)
        .unwrap_or_else(|e| panic!("{}: {e}; run `cargo xtask bios`", sum.display()));

    assert!(
        xtask::bios_checksum().unwrap() == burned.trim(),
        "bios/vega68.rom is stale; run `cargo xtask bios`"
    );
}

#[test]
fn a_cart_is_rebuilt_only_when_an_input_is_newer() {
    let hello = xtask::repo_root().unwrap().join("carts/hello/main.c");
    let dir = plant("rebuild", &[("main.c", &std::fs::read(hello).unwrap())]);
    let out = dir.join("out");
    let v68 = xtask::build_cart(&dir, &out).unwrap();
    let built = mtime(&v68);

    assert_eq!(
        mtime(&xtask::build_cart(&dir, &out).unwrap()),
        built,
        "a cart whose inputs had not changed was rebuilt"
    );

    OpenOptions::new()
        .write(true)
        .open(dir.join("main.c"))
        .unwrap()
        .set_times(FileTimes::new().set_modified(built + Duration::from_secs(1)))
        .unwrap();

    assert_ne!(
        mtime(&xtask::build_cart(&dir, &out).unwrap()),
        built,
        "a cart older than its source was not rebuilt"
    );
}
