use std::path::Path;

fn tool_available(name: &str) -> bool {
    std::process::Command::new(name)
        .arg("--version")
        .output()
        .is_ok()
}

#[test]
fn a_cart_leaves_out_the_devkit_code_it_never_calls() {
    if !tool_available("m68k-elf-gcc") {
        eprintln!("skipping: m68k-elf-gcc not on PATH");
        return;
    }

    let cart_dir = xtask::repo_root().unwrap().join("carts/hello");
    let out_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cart_unused_hello");

    xtask::build_cart(&cart_dir, &out_dir).unwrap();

    let elf = std::fs::read(out_dir.join("hello.elf")).unwrap();
    let has = |symbol: &str| {
        let name = format!("\0{symbol}\0");

        elf.windows(name.len()).any(|w| w == name.as_bytes())
    };

    assert!(has("main"), "hello.elf has no symbol names to search");
    assert!(
        !has("v68_song_start"),
        "hello carries the sound engine, which it never calls"
    );
}
