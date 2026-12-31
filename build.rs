use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() {
    println!("Running build.rs");
    // Intentionally NO `cargo:rerun-if-changed` lines here so Cargo
    // re-runs this script on every build and always syncs `models/`.

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let src_dir = manifest_dir.join(".config");
    println!("src_dir: {:?}", src_dir);

    if !src_dir.is_dir() {
        return;
    }

    // OUT_DIR is inside target/<profile>/build/<pkg>/out; walk up to target/<profile>/.
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("out_dir: {:?}", out_dir);
    let profile_dir = out_dir
        .ancestors()
        .nth(3)
        .expect("unexpected OUT_DIR layout");

    let dest_dir = profile_dir.join(".config");
    println!("dest_dir: {:?}", dest_dir);

    // Remove previous copy so deleted files in `models/` are not left behind.
    if dest_dir.exists() {
        fs::remove_dir_all(&dest_dir).expect("failed to clear existing .config directory");
    }

    copy_dir_all(&src_dir, &dest_dir).expect("failed to copy .config directory");
}

fn copy_dir_all(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if file_type.is_dir() {
            copy_dir_all(&src_path, &dst_path)?;
        } else if file_type.is_file() {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}
