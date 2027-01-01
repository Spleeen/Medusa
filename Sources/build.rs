// Date : 01/01/2027
// Regard de la Gorgone entre les quatre angles du viseur Windows.
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=windows.rc");
    println!("cargo:rerun-if-changed=build.rs");
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut ico = vec![0u8, 0, 1, 0, 8, 0];
    let mut payload = vec![];
    for n in [16usize, 20, 24, 32, 40, 48, 64, 256] {
        let mut dib = vec![];
        for value in [40, n as u32, 2 * n as u32, 0x200001, 0, 0, 0, 0, 0, 0] {
            dib.extend(value.to_le_bytes());
        }
        for j in (0..n).rev() {
            for i in 0..n {
                let mut acc = [0u32; 4];
                for k in 0..16 {
                    let x = (i as f64 + ((k % 4) as f64 + 0.5) / 4.) / n as f64 - 0.5;
                    let y = (j as f64 + ((k / 4) as f64 + 0.5) / 4.) / n as f64 - 0.5;
                    let a = x.abs();
                    let small = n <= 24;
                    // Quatre angles de capture et regard à pupille verticale, sans fond.
                    let b = y.abs();
                    let thick = if small { 0.052 } else { 0.039 };
                    let corner = (a - 0.418)
                        .hypot(b - b.clamp(0.218, 0.325))
                        .min((b - 0.393).hypot(a - a.clamp(0.224, 0.350)))
                        .min(if a >= 0.350 && b >= 0.325 {
                            ((a - 0.350).hypot(b - 0.325) - 0.068).abs()
                        } else {
                            1.
                        });
                    let iris = x.hypot(y);
                    let eye = 0.246 * (1. - (a / 0.414).powf(1.75));
                    let dark = [85, 31, 20];
                    let mut color = if corner < thick {
                        [
                            (201. + 74. * y) as u32,
                            (151. - 100. * y - 58. * x) as u32,
                            (32. + 82. * (y + 0.5)) as u32,
                        ]
                    } else if b <= eye {
                        dark
                    } else {
                        continue;
                    };
                    if b < eye - 0.045 {
                        color = [254, 250, 231];
                    }
                    if iris < 0.205 {
                        color = dark;
                    }
                    if iris < 0.177 {
                        color = [(174. - 143. * y) as u32, (195. - 234. * y) as u32, 20];
                    }
                    if (a / 0.065).powf(1.35) + (b / 0.156).powf(1.35) < 1. {
                        color = [51, 17, 12];
                    }
                    if (x + 0.060).hypot(y + 0.072) < if small { 0.041 } else { 0.035 } {
                        color = [255; 3];
                    }
                    for b in 0..3 {
                        assert!(color[b] <= 255);
                        acc[b] += color[b];
                    }
                    acc[3] += 1;
                }
                for b in 0..3 {
                    dib.push((acc[b] / acc[3].max(1)) as u8);
                }
                dib.push((acc[3] * 255 / 16) as u8);
            }
        }
        dib.resize(dib.len() + n.div_ceil(32) * 4 * n, 0);
        ico.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((dib.len() as u32).to_le_bytes());
        ico.extend(((6 + 8 * 16 + payload.len()) as u32).to_le_bytes());
        payload.extend(dib);
    }
    ico.extend(payload);
    fs::write(dir.join("app.ico"), ico).unwrap();
    fs::write(dir.join("medusa.manifest"),r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<assemblyIdentity type="win32" name="Medusa.Capture" version="1.0.0.0" processorArchitecture="*"/>
<dependency><dependentAssembly>
<assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
</dependentAssembly></dependency>
</assembly>"#).unwrap();
    let rc = fs::read_to_string("windows.rc")
        .unwrap()
        .replace("@VERSION@", env!("CARGO_PKG_VERSION"))
        .replace("@NUM@", &env!("CARGO_PKG_VERSION").replace('.', ","));
    fs::write(dir.join("app.rc"), rc).unwrap();
    assert!(
        Command::new("windres")
            .current_dir(&dir)
            .args(["--codepage=65001", "app.rc", "-O", "coff", "-o", "app.o"])
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-arg={}", dir.join("app.o").display());
}
