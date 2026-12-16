use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(out) = Command::new("where").arg("rc.exe").output() {
        if out.status.success() {
            let line = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if !line.is_empty() {
                let p = PathBuf::from(line);
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }

    let roots = [
        PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin"),
        PathBuf::from(r"C:\Program Files\Windows Kits\10\bin"),
    ];

    for root in roots {
        if let Ok(entries) = fs::read_dir(&root) {
            let mut dirs: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            dirs.sort();
            dirs.reverse();
            for d in dirs {
                let candidate = d.join("x64").join("rc.exe");
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn find_first_existing(base: &PathBuf, names: &[&str]) -> Option<PathBuf> {
    for n in names {
        let p = base.join(n);
        println!("cargo:rerun-if-changed={}", p.display());
        if p.exists() && p.is_file() {
            return Some(p);
        }
    }
    None
}

fn embed_required(manifest_dir: &PathBuf, out_file: &PathBuf, names: &[&str]) {
    let search_dirs = [
        manifest_dir.join("assets"),
        manifest_dir.clone(),
        manifest_dir.join("target/release"),
        manifest_dir.join("target/debug"),
    ];
    for dir in &search_dirs {
        if let Some(src) = find_first_existing(dir, names) {
            let bytes = fs::read(&src)
                .unwrap_or_else(|e| panic!("No se pudo leer asset {}: {}", src.display(), e));
            if bytes.is_empty() {
                panic!("Asset vacío: {}", src.display());
            }
            fs::write(out_file, bytes).unwrap_or_else(|e| {
                panic!("No se pudo escribir {}: {}", out_file.display(), e)
            });
            return;
        }
    }
    panic!(
        "No se encontró el asset requerido {:?} en assets/, raíz ni target/",
        names
    );
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    embed_required(
        &manifest_dir,
        &out_dir.join("pawnio_setup.bin"),
        &["PawnIO_setup.exe", "PawnIO_setup"],
    );
    embed_required(
        &manifest_dir,
        &out_dir.join("logo.png.bin"),
        &["logo.png", "logo"],
    );
    embed_required(
        &manifest_dir,
        &out_dir.join("fondo_negro_morado.png.bin"),
        &["fondo_negro_morado.png", "fondo_negro_morado"],
    );
    embed_required(
        &manifest_dir,
        &out_dir.join("fondo_blanco_morado.png.bin"),
        &["fondo_blanco_morado.png", "fondo_blanco_morado"],
    );
    embed_required(
        &manifest_dir,
        &out_dir.join("icono.ico.bin"),
        &["Icono.ico", "Icono"],
    );
    embed_required(
        &manifest_dir,
        &out_dir.join("presentmon.exe.bin"),
        &["PresentMon.exe", "PresentMon"],
    );
    embed_required(
        &manifest_dir,
        &out_dir.join("cpu_temp_reader.exe.bin"),
        &["CpuTempReader.exe"],
    );

    let icon_candidates = [
        manifest_dir.join("assets/Icono.ico"),
        manifest_dir.join("Icono.ico"),
        manifest_dir.join("Icono"),
        manifest_dir.join("target/release/Icono.ico"),
        manifest_dir.join("target/debug/Icono.ico"),
    ];

    let mut icon_linked = false;
    for icon_path in icon_candidates {
        println!("cargo:rerun-if-changed={}", icon_path.display());
        if icon_path.exists() && icon_path.is_file() {
            if let Some(rc_path) = find_rc_exe() {
                let rc_file = out_dir.join("app_icon.rc");
                let res_file = out_dir.join("app_icon.res");
                let escaped_ico = icon_path.display().to_string().replace('\\', "\\\\");
                let rc_content = format!("1 ICON \"{}\"\n", escaped_ico);
                if fs::write(&rc_file, rc_content).is_ok() {
                    let status = Command::new(&rc_path)
                        .args([
                            "/nologo",
                            "/fo",
                            res_file.to_str().unwrap(),
                            rc_file.to_str().unwrap(),
                        ])
                        .status();
                    if let Ok(st) = status {
                        if st.success() && res_file.exists() {
                            println!("cargo:rustc-link-arg={}", res_file.display());
                            icon_linked = true;
                        }
                    }
                }
            }
            break;
        }
    }
    if !icon_linked {
        println!("cargo:warning=No se pudo enlazar Icono.ico como recurso Win32");
    }

    let app_manifest = manifest_dir.join("app.manifest");
    println!("cargo:rerun-if-changed={}", app_manifest.display());
    if app_manifest.exists() {
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTUAC:NO");
        println!(
            "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
            app_manifest.display()
        );
    }
}
