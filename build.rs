use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    let jpeg_include = env::var("JPEG_INCLUDE_DIR")
        .unwrap_or_else(|_| r"C:\Users\drclab\.conda\envs\jpegrepair-build\Library\include".to_string());
    let jpeg_lib = env::var("JPEG_LIB_DIR")
        .unwrap_or_else(|_| r"C:\Users\drclab\.conda\envs\jpegrepair-build\Library\bin".to_string());
    let mingw_bin = env::var("MINGW_BIN")
        .unwrap_or_else(|_| r"C:\Users\drclab\.conda\envs\jpegrepair-build\Library\mingw-w64\bin".to_string());

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Compile shim + transupp into a static library using gcc
    let obj1 = out_dir.join("shim.o");
    let obj2 = out_dir.join("transupp.o");
    let lib = out_dir.join("libshim.a");

    let gcc = format!(r"{}\gcc.exe", mingw_bin);

    for (src, obj) in [(manifest_dir.join("shim.c"), &obj1), (manifest_dir.join("transupp.c"), &obj2)] {
        let status = Command::new(&gcc)
            .arg("-c")
            .arg(&src)
            .arg("-o")
            .arg(obj)
            .arg(format!("-I{}", jpeg_include))
            .arg(format!("-I{}", manifest_dir.display()))
            .arg("-O2")
            .status()
            .expect("failed to run gcc");
        if !status.success() {
            panic!("gcc failed for {:?}", src);
        }
    }

    // ar
    let ar = format!(r"{}\ar.exe", mingw_bin);
    let status = Command::new(&ar)
        .arg("rcs")
        .arg(&lib)
        .arg(&obj1)
        .arg(&obj2)
        .status()
        .expect("failed to run ar");
    if !status.success() {
        panic!("ar failed");
    }

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=shim");
    println!("cargo:rustc-link-search=native={}", jpeg_lib);
    println!("cargo:rustc-link-lib=dylib=jpeg8");
    // also provide import lib path
    println!("cargo:rustc-link-search=native=C:/Users/drclab/AppData/Local/Temp/kilo");
}
