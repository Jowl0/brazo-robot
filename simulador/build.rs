use std::{env::var, process::Command};
// MuJoCo 4.0.1: si MUJOCO_DIR apunta a la carpeta descargada (con include/ y lib/), se usa esa;
// si no, se busca instalada en el sistema.
fn main() {
    println!("cargo:rerun-if-changed=src/puente.c\ncargo:rerun-if-env-changed=MUJOCO_DIR");
    if var("CARGO_CFG_TARGET_ARCH").unwrap() == "wasm32" { return; }
    let o = var("OUT_DIR").unwrap();
    let cc = var("CC").unwrap_or("cc".into());
    let mut c = Command::new(&cc);
    c.args(["-O2", "-fPIC", "-c", "src/puente.c", "-o", &format!("{o}/puente.o")]);
    if let Ok(m) = var("MUJOCO_DIR") {
        c.arg(format!("-I{m}/include"));
        println!("cargo:rustc-link-search=native={m}/lib\ncargo:rustc-link-arg=-Wl,-rpath,{m}/lib");
    }
    assert!(c.status().unwrap().success(), "no se pudo compilar src/puente.c: ¿está MuJoCo? (ver README)");
    assert!(Command::new("ar").args(["rcs", &format!("{o}/libpuente.a"), &format!("{o}/puente.o")]).status().unwrap().success());
    println!("cargo:rustc-link-search=native={o}\ncargo:rustc-link-lib=static=puente\ncargo:rustc-link-lib=dylib=mujoco");
}
