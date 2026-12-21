use vega68::System;

const FRAMES: usize = 300;

#[test]
fn every_cart_builds_and_runs_without_faulting() {
    let root = xtask::repo_root().unwrap();
    let out_dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("carts");
    let mut dirs: Vec<_> = std::fs::read_dir(root.join("carts"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();

    dirs.sort();
    assert!(!dirs.is_empty(), "no carts found");
    std::fs::create_dir_all(&out_dir).unwrap();

    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let v68 = xtask::build_cart(&dir, &out_dir).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut sys = System::new(&std::fs::read(v68).unwrap()).unwrap();

        for _ in 0..FRAMES {
            sys.run_frame();
        }

        assert!(
            matches!(sys.bus.exit, None | Some(0)),
            "{name} exited with {:?}; output:\n{}",
            sys.bus.exit,
            String::from_utf8_lossy(&sys.bus.debug_out)
        );
    }
}
