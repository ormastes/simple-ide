use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rustc-check-cfg=cfg(simple_engine)");
    // scripts/build-engine.shs writes both archives here, one folder per target.
    let target = env::var("TARGET").unwrap();
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("engine").join(&target);
    println!("cargo:rerun-if-changed={}", dir.display());
    let archives = ["libsimple_office_engine.a", "libsimple_mobile_rt.a"];
    if archives.iter().all(|a| dir.join(a).is_file()) {
        println!("cargo:rustc-cfg=simple_engine");
        println!("cargo:rustc-link-search=native={}", dir.display());
        println!("cargo:rustc-link-lib=static=simple_office_engine");
        println!("cargo:rustc-link-lib=static=simple_mobile_rt");
        for a in archives {
            println!("cargo:rerun-if-changed={}", dir.join(a).display());
        }
    } else if matches!(env::var("CARGO_CFG_TARGET_OS").as_deref(), Ok("android" | "ios")) {
        panic!("{} lacks the Simple engine; run scripts/build-engine.shs {target}", dir.display());
    }
    if target.contains("android") {
        println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
    }
    tauri_build::build();
}
