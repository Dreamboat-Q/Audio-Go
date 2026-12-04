use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=../wix/assets/Product.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // Embed the Windows icon and common-controls/DPI manifest.
    let manifest = embed_manifest::new_manifest("Gemacast.PC").to_string();
    let mut resources = tauri_winres::WindowsResource::new();
    resources
        .set_icon("../wix/assets/Product.ico")
        .set_manifest(&manifest)
        .compile()
        .expect("unable to embed Windows application resources");

    // Only Windows PC builds bundle the Windows ADB runtime.
    let files = ["adb.exe", "AdbWinApi.dll", "AdbWinUsbApi.dll"];
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let adb_dir = Path::new(&manifest_dir);
    if files.iter().all(|file| adb_dir.join(file).exists()) {
        return;
    }

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let out_path = Path::new(&out_dir);
    let archive = out_path.join("platform-tools-latest-windows.zip");
    let url = "https://dl.google.com/android/repository/platform-tools-latest-windows.zip";
    let status = Command::new("curl")
        .args(["-L", "-o", archive.to_str().unwrap(), url])
        .status()
        .expect("failed to execute curl");
    assert!(
        status.success(),
        "failed to download Windows platform-tools"
    );

    let status = Command::new("tar")
        .args([
            "-xf",
            archive.to_str().unwrap(),
            "-C",
            out_path.to_str().unwrap(),
        ])
        .status()
        .expect("failed to extract Windows platform-tools");
    assert!(status.success(), "failed to extract Windows platform-tools");

    let extracted = out_path.join("platform-tools");
    for file in files {
        fs::copy(extracted.join(file), adb_dir.join(file))
            .unwrap_or_else(|_| panic!("failed to copy {file}"));
    }
}
