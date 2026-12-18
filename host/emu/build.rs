use std::env;
use std::path::PathBuf;
use std::process::Command;

use rpkg_config::{Link, PkgConfig};

fn main() {
    let musashi = PathBuf::from("../musashi");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    println!("cargo:rerun-if-changed=../musashi");

    let compiler = cc::Build::new().get_compiler();
    let m68kmake = out.join(format!("m68kmake{}", env::consts::EXE_SUFFIX));
    let mut build_generator = compiler.to_command();

    if compiler.is_like_msvc() {
        build_generator
            .arg(musashi.join("m68kmake.c"))
            .arg(format!("/Fe{}", m68kmake.display()))
            .arg(format!("/Fo{}\\", out.display()));
    } else {
        build_generator
            .arg(musashi.join("m68kmake.c"))
            .arg("-o")
            .arg(&m68kmake);
    }

    run(&mut build_generator);
    run(Command::new(&m68kmake)
        .arg(&out)
        .arg(musashi.join("m68k_in.c")));

    cc::Build::new()
        .include(&musashi)
        .include(&out)
        .file(musashi.join("m68kcpu.c"))
        .file(musashi.join("softfloat/softfloat.c"))
        .file(out.join("m68kops.c"))
        .opt_level(2)
        .warnings(false)
        .flag_if_supported("-fno-common")
        .compile("musashi");

    if env::var_os("CARGO_CFG_UNIX").is_some() {
        println!("cargo:rustc-link-lib=m");
    }

    link_sdl();
}

fn link_sdl() {
    println!("cargo:rerun-if-env-changed=V68_SDL");

    let from_source = env::var("V68_SDL").is_ok_and(|v| v == "source");

    if !from_source
        && pkg_config::Config::new()
            .atleast_version("3.4")
            .probe("sdl3")
            .is_ok()
    {
        return;
    }

    let built = cmake::Config::new(sdl3_src::SOURCE_DIR)
        .define("SDL_STATIC", "ON")
        .define("SDL_SHARED", "OFF")
        .define("SDL_TESTS", "OFF")
        .define("SDL_EXAMPLES", "OFF")
        .define("CMAKE_POLICY_DEFAULT_CMP0091", "NEW")
        .define("CMAKE_MSVC_RUNTIME_LIBRARY", "")
        .build();
    let pc = ["lib", "lib64"]
        .map(|dir| built.join(dir).join("pkgconfig/sdl3.pc"))
        .into_iter()
        .find(|pc| pc.exists())
        .unwrap_or_else(|| panic!("no sdl3.pc under {}", built.display()));
    let msvc = env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|v| v == "msvc");

    for link in PkgConfig::open(&pc)
        .unwrap()
        .libs_with_private(true)
        .unwrap()
    {
        match link {
            Link::SearchLib(dir) => println!("cargo:rustc-link-search=native={}", dir.display()),
            Link::SearchFramework(dir) => {
                println!("cargo:rustc-link-search=framework={}", dir.display())
            }
            Link::Lib(lib) if lib.as_os_str() == "SDL3" => {
                println!(
                    "cargo:rustc-link-lib=static={}",
                    if msvc { "SDL3-static" } else { "SDL3" }
                )
            }
            Link::Lib(lib) => println!("cargo:rustc-link-lib={}", lib.display()),
            Link::Framework(name) | Link::WeakFramework(name) => {
                println!("cargo:rustc-link-lib=framework={}", name.display())
            }
            _ => {}
        }
    }
}

fn run(cmd: &mut Command) {
    let status = cmd.status().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));

    assert!(status.success(), "{cmd:?}: {status}");
}
