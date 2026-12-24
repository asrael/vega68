use std::path::Path;
use std::time::{Duration, SystemTime};

const POLL: Duration = Duration::from_millis(150);

fn die(e: String) -> ! {
    eprintln!("{e}");
    std::process::exit(1);
}

fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn rebuild(cart_dir: &Path, out_dir: &Path, v68: &Path) {
    let before = mtime(v68);

    match xtask::build_cart(cart_dir, out_dir) {
        Ok(v68) if mtime(&v68) != before => report("Built", &v68),
        Ok(_) => {}
        Err(e) => eprintln!("{e}"),
    }
}

fn report(verb: &str, path: &Path) {
    let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let root = xtask::repo_root().unwrap_or_default();
    let shown = path.strip_prefix(&root).unwrap_or(path);

    xtask::status(verb, &format!("{} ({bytes} bytes)", shown.display()));
}

fn usage() -> ! {
    eprintln!(
        "usage: cargo xtask <bundle <name> [--release] [--run <args>] | \
         cart <name> [--watch] | palette <name> | \
         run <name> [--assets <cart>] [--watch]>"
    );
    std::process::exit(2);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| usage());

    match cmd.as_str() {
        "bundle" => {
            let name = args.next().unwrap_or_else(|| usage());
            let root = xtask::repo_root().unwrap_or_else(|e| die(e));
            let mut release = false;
            let mut run = false;

            for arg in args.by_ref() {
                match arg.as_str() {
                    "--release" => release = true,
                    "--run" => {
                        run = true;
                        break;
                    }
                    _ => usage(),
                }
            }

            let bin = match xtask::bundle(&root.join("carts").join(name), release) {
                Ok(bin) => bin,
                Err(e) => die(e),
            };

            report("Bundled", &bin);

            if run {
                let status = std::process::Command::new(&bin)
                    .args(args)
                    .status()
                    .unwrap_or_else(|e| die(format!("{}: {e}", bin.display())));

                std::process::exit(status.code().unwrap_or(1));
            }
        }

        "cart" => {
            let name = args.next().unwrap_or_else(|| usage());
            let watch = matches!(args.next().as_deref(), Some("--watch"));
            let root = xtask::repo_root().unwrap_or_else(|e| die(e));
            let out_dir = root.join("target/carts");
            let cart_dir = root.join("carts").join(&name);

            std::fs::create_dir_all(&out_dir).expect("failed to create target/carts");

            match xtask::build_cart(&cart_dir, &out_dir) {
                Ok(v68) => report("Built", &v68),
                Err(e) => die(e),
            }

            if watch {
                let v68 = out_dir.join(format!("{name}.v68"));

                loop {
                    std::thread::sleep(POLL);
                    rebuild(&cart_dir, &out_dir, &v68);
                }
            }
        }

        "palette" => {
            let name = args.next().unwrap_or_else(|| usage());
            let root = xtask::repo_root().unwrap_or_else(|e| die(e));
            let path = root.join("carts").join(name).join("assets/palette.pal");
            let data =
                std::fs::read(&path).unwrap_or_else(|e| die(format!("{}: {e}", path.display())));

            for [_, r, g, b] in data.as_chunks().0 {
                println!("\x1b[48;2;{r};{g};{b}m  \x1b[0m 0x{r:02X}{g:02X}{b:02X}");
            }
        }

        "run" => {
            let name = args.next().unwrap_or_else(|| usage());
            let root = xtask::repo_root().unwrap_or_else(|e| die(e));
            let out_dir = root.join("target/carts");
            let cart_dir = root.join("carts").join(&name);
            let mut assets_dir = cart_dir.clone();
            let mut watch = false;

            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--assets" => {
                        assets_dir = root
                            .join("carts")
                            .join(args.next().unwrap_or_else(|| usage()));
                    }
                    "--watch" => watch = true,
                    _ => usage(),
                }
            }

            if !assets_dir.is_dir() {
                die(format!("{}: no such cart", assets_dir.display()));
            }

            let v68 = xtask::build_cart(&cart_dir, &out_dir).unwrap_or_else(|e| die(e));

            report("Built", &v68);

            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
            let mut emu = std::process::Command::new(cargo);

            emu.args(["run", "--quiet", "-p", "vega68", "--"])
                .arg(&v68)
                .arg("--disk")
                .arg(assets_dir.join("assets"));

            if watch {
                emu.arg("--watch");
            }

            let mut emu = emu
                .current_dir(&root)
                .spawn()
                .unwrap_or_else(|e| die(format!("failed to start the emulator: {e}")));

            let status = loop {
                match emu.try_wait() {
                    Ok(Some(status)) => break status,
                    Ok(None) if watch => rebuild(&cart_dir, &out_dir, &v68),
                    Ok(None) => {}
                    Err(e) => die(format!("lost the emulator: {e}")),
                }

                std::thread::sleep(POLL);
            };

            std::process::exit(status.code().unwrap_or(1));
        }

        _ => usage(),
    }
}
