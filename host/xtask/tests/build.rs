use std::fs::OpenOptions;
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

fn touch(path: &Path, at: SystemTime) {
    OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(at)
        .unwrap();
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

    touch(&dir.join("main.c"), built + Duration::from_secs(1));

    assert_ne!(
        mtime(&xtask::build_cart(&dir, &out).unwrap()),
        built,
        "a cart older than its source was not rebuilt"
    );
}

#[test]
fn assets_are_packed_and_any_change_to_them_rebuilds() {
    let dir = plant(
        "assets",
        &[(
            "main.c",
            b"#include \"v68.h\"\nint main(void) { u8 b[4]; \
              return v68_asset_load(\"a.bin\", b, 4); }\n",
        )],
    );
    let assets = dir.join("assets");
    let out = dir.join("out");
    let packed = |needle: &str| {
        std::fs::read(xtask::build_cart(&dir, &out).unwrap())
            .unwrap()
            .windows(needle.len())
            .any(|w| w == needle.as_bytes())
    };

    assert!(!packed("FIRST ASSET"));

    std::fs::create_dir_all(assets.join("folder")).unwrap();
    std::fs::write(assets.join("a.bin"), "FIRST ASSET").unwrap();
    std::fs::write(assets.join(".hidden"), "HIDDEN ASSET").unwrap();
    assert!(packed("FIRST ASSET"));
    assert!(!packed("HIDDEN ASSET"));

    let later = mtime(&out.join("assets.v68")) + Duration::from_secs(1);

    std::fs::write(assets.join("a.bin"), "OTHER ASSET").unwrap();
    touch(&assets.join("a.bin"), later);
    assert!(packed("OTHER ASSET"));
    assert!(!packed("FIRST ASSET"));

    std::fs::write(assets.join("b.bin"), "EXTRA ASSET").unwrap();
    assert!(packed("EXTRA ASSET"));

    std::fs::remove_file(assets.join("b.bin")).unwrap();
    assert!(!packed("EXTRA ASSET"));

    std::fs::write(assets.join("my ball.tile"), "").unwrap();
    assert!(
        xtask::build_cart(&dir, &out)
            .unwrap_err()
            .contains("my ball.tile")
    );
}
