use std::ffi::OsStr;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

pub const BUNDLE_MAGIC: [u8; 8] = *b"V68BNDL\0";
pub const CART_MAX: usize = 0x0100_0000;

const ASSET_NAME_MAX: usize = 63;
const CC_ENV: &str = "V68_CC";
const FOLD_MEM_OFFSETS_SINCE: u32 = 14;

pub fn build_cart(cart_dir: &Path, out_dir: &Path) -> Result<PathBuf, String> {
    static LOCK: Mutex<()> = Mutex::new(());

    let _held = LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    let root = repo_root()?;
    let carts = root.join("carts");
    let name = cart_name(cart_dir)?;
    let sources = cart_sources(cart_dir)?;
    let devkit_sources = find_files(&root.join("devkit"), &["c", "s"])?;
    let elf = out_dir.join(format!("{name}.elf"));
    let v68 = out_dir.join(format!("{name}.v68"));
    let stamp = out_dir.join(format!("{name}.inputs"));
    let assets = asset_files(&cart_dir.join("assets"))?;
    let assets_s = out_dir.join(format!("{name}.assets.s"));
    let table = asset_table(&assets);
    let v68_tmp = tmp_path(&v68);

    let mut args = [
        "-m68040",
        "-O2",
        "-ffreestanding",
        "-nostdlib",
        "-std=c99",
        "-Wall",
        "-fno-auto-inc-dec",
        "-msoft-float",
    ]
    .map(String::from)
    .to_vec();

    if gcc_major()? >= FOLD_MEM_OFFSETS_SINCE {
        args.push("-fno-fold-mem-offsets".to_owned());
    }

    args.extend([
        format!("-I{}", s(&root.join("devkit"))),
        "-flto".to_owned(),
        "-fno-strict-aliasing".to_owned(),
        "-ffunction-sections".to_owned(),
        "-fdata-sections".to_owned(),
        "-Wl,--gc-sections".to_owned(),
        format!("-Wl,-T,{}", s(&carts.join("cart.ld"))),
        "-Wl,-z,noexecstack".to_owned(),
    ]);
    args.extend(sources.iter().map(|p| s(p)));
    args.extend(devkit_sources.iter().map(|p| s(p)));
    args.push(s(&assets_s));

    let mut inputs = find_files(cart_dir, &["c", "h", "ld"])?;

    inputs.extend(find_files(&root.join("devkit"), &["h"])?);
    inputs.extend(devkit_sources.clone());
    inputs.extend(assets.into_iter().map(|(_, path)| path));
    inputs.push(carts.join("cart.ld"));

    let cc = cc();
    let want = format!("{cc}\n{}\n{table}", args.join("\n"));

    args.extend(["-o".to_owned(), s(&elf)]);

    if !stale(&v68, &stamp, &want, &inputs) {
        return Ok(v68);
    }

    prepare_out(out_dir, &v68)?;
    write_atomic(&assets_s, table.as_bytes())?;
    status("Compiling", &name);
    run(&cc, &args)?;
    run(
        "m68k-elf-objcopy",
        &["-O", "binary", &s(&elf), &s(&v68_tmp)],
    )?;

    let image = std::fs::metadata(&v68_tmp).map_err(|e| format!("{}: {e}", v68_tmp.display()))?;

    check_cart_len(image.len() as usize).map_err(|e| format!("{}: {e}", v68.display()))?;
    publish(&v68_tmp, &v68)?;
    write_atomic(&stamp, want.as_bytes())?;

    Ok(v68)
}

pub fn bundle(cart_dir: &Path, release: bool) -> Result<PathBuf, String> {
    let root = repo_root()?;
    let name = cart_name(cart_dir)?;
    let v68 = build_cart(cart_dir, &root.join("target/carts"))?;
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut args = vec!["build", "-p", "vega68"];

    if release {
        args.push("--release");
    }

    run_live(&cargo, &args, &root)?;

    let profile = root.join(if release {
        "target/release"
    } else {
        "target/debug"
    });
    let suffix = std::env::consts::EXE_SUFFIX;
    let emu = profile.join(format!("vega68{suffix}"));
    let out = profile.join(format!("{name}{suffix}"));
    let cart = std::fs::read(&v68).map_err(|e| format!("{}: {e}", v68.display()))?;
    let tmp = tmp_path(&out);

    std::fs::copy(&emu, &tmp).map_err(|e| format!("{}: {e}", emu.display()))?;

    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .open(&tmp)
        .map_err(|e| format!("{}: {e}", tmp.display()))?;

    for part in [&cart[..], &(cart.len() as u64).to_be_bytes(), &BUNDLE_MAGIC] {
        f.write_all(part)
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
    }

    drop(f);
    publish(&tmp, &out)?;

    Ok(out)
}

pub fn cart_sources(cart_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let sources = find_files(cart_dir, &["c"])?;
    let has_main = sources
        .iter()
        .any(|p| p.parent() == Some(cart_dir) && p.file_name() == Some(OsStr::new("main.c")));

    if !has_main {
        return Err(format!(
            "{}: not a cart; it has no main.c",
            cart_dir.display()
        ));
    }

    Ok(sources)
}

pub fn repo_root() -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = root.canonicalize().map_err(|e| {
        format!(
            "{}: {e} (this binary was built from a checkout that has since moved or been deleted)",
            root.display()
        )
    })?;

    #[cfg(windows)]
    let root = match root.to_str() {
        Some(s) => PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(s)),
        None => root,
    };

    Ok(root)
}

pub fn status(verb: &str, msg: &str) {
    if std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none() {
        eprintln!("\x1b[1m\x1b[92m{verb:>12}\x1b[0m {msg}");
    } else {
        eprintln!("{verb:>12} {msg}");
    }
}

fn asset_files(dir: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    let mut files = Vec::new();

    for entry in entries {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        if name.starts_with('.') || path.is_dir() {
            continue;
        }

        if name.len() > ASSET_NAME_MAX
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(format!(
                "{}: asset names are limited to {ASSET_NAME_MAX} letters, digits, '.', '_' and '-'",
                path.display()
            ));
        }

        files.push((name, path));
    }

    files.sort();

    Ok(files)
}

fn asset_table(files: &[(String, PathBuf)]) -> String {
    let mut index = String::new();
    let mut data = String::new();

    for (i, (name, path)) in files.iter().enumerate() {
        index += &format!(".long name{i}, data{i}, end{i} - data{i}\n");
        data += &format!(
            "name{i}: .asciz \"{name}\"\n.balign 4\ndata{i}: .incbin {:?}\nend{i}:\n",
            s(path)
        );
    }

    format!(
        ".section .rodata.v68_assets,\"a\"\n.balign 4\n.global v68_assets\n\
         v68_assets:\n{index}.long 0, 0, 0\n{data}"
    )
}

fn cart_name(cart_dir: &Path) -> Result<String, String> {
    cart_dir
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.to_owned())
        .ok_or_else(|| format!("{}: not a cart directory", cart_dir.display()))
}

fn check_cart_len(len: usize) -> Result<(), String> {
    if len > CART_MAX {
        return Err(format!("{len} bytes, over the {CART_MAX}-byte cart window"));
    }

    Ok(())
}

fn find_files(dir: &Path, exts: &[&str]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();

    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();

        if path.is_dir() {
            files.extend(find_files(&path, exts)?);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str())
            && exts.contains(&ext)
        {
            files.push(path);
        }
    }

    files.sort();

    Ok(files)
}

fn prepare_out(out_dir: &Path, v68: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;

    if let Err(e) = std::fs::remove_file(v68)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        return Err(format!("{}: {e}", v68.display()));
    }

    Ok(())
}

fn cc() -> String {
    std::env::var(CC_ENV).unwrap_or_else(|_| "m68k-elf-gcc".to_owned())
}

fn gcc_major() -> Result<u32, String> {
    static MAJOR: OnceLock<Result<u32, String>> = OnceLock::new();

    MAJOR
        .get_or_init(|| {
            let cc = cc();
            let out = Command::new(&cc)
                .arg("-dumpversion")
                .output()
                .map_err(|e| format!("failed to spawn {cc}: {e}"))?;
            let version = String::from_utf8_lossy(&out.stdout);

            version
                .trim()
                .split('.')
                .next()
                .and_then(|major| major.parse().ok())
                .ok_or_else(|| format!("{cc} reported an unreadable version: {version:?}"))
        })
        .clone()
}

fn publish(tmp: &Path, dst: &Path) -> Result<(), String> {
    std::fs::rename(tmp, dst).map_err(|e| format!("{}: {e}", dst.display()))
}

fn run<S: AsRef<OsStr>>(name: &str, args: &[S]) -> Result<(), String> {
    let out = Command::new(name)
        .args(args)
        .output()
        .map_err(|e| format!("failed to spawn {name}: {e}"))?;

    if out.status.success() {
        eprint!("{}", String::from_utf8_lossy(&out.stderr));

        Ok(())
    } else {
        Err(format!(
            "{name} failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

fn run_live<S: AsRef<OsStr>>(name: &str, args: &[S], cwd: &Path) -> Result<(), String> {
    let status = Command::new(name)
        .args(args)
        .current_dir(cwd)
        .status()
        .map_err(|e| format!("failed to spawn {name}: {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("{name} failed"))
    }
}

fn s(p: &Path) -> String {
    p.to_str().unwrap().to_owned()
}

fn stale(target: &Path, stamp: &Path, want: &str, inputs: &[PathBuf]) -> bool {
    let Ok(built) = std::fs::metadata(target).and_then(|m| m.modified()) else {
        return true;
    };

    if !std::fs::read_to_string(stamp).is_ok_and(|prev| prev == want) {
        return true;
    }

    inputs.iter().any(|p| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .is_ok_and(|t| t > built)
    })
}

fn tmp_path(p: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);

    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
    let n = NEXT.fetch_add(1, Ordering::Relaxed);

    p.with_extension(format!("{ext}.{}.{n}.tmp", std::process::id()))
}

fn write_atomic(dst: &Path, body: &[u8]) -> Result<(), String> {
    if std::fs::read(dst).is_ok_and(|prev| prev == body) {
        return Ok(());
    }

    let tmp = tmp_path(dst);

    std::fs::write(&tmp, body).map_err(|e| format!("{}: {e}", tmp.display()))?;

    publish(&tmp, dst)
}
