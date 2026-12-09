use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // `fl!` lee el catálogo de respaldo al compilar: un cambio en los
    // catálogos vuelve a compilar el complemento y a revisar sus mensajes.
    println!("cargo:rerun-if-changed=i18n.toml");
    println!("cargo:rerun-if-changed=locales");
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(rustc)
        .arg("--version")
        .output()
        .expect("leer la versión de rustc");
    let actual = String::from_utf8(output.stdout).expect("versión de rustc en UTF-8");
    // Desde la API 14 el complemento corre su propio ejecutor (`ocs_plugin_run`) y OCS lo
    // valida por el esquema de transporte, no por el diseño en memoria de Rust. El
    // compilador sigue fijado para que todas las compilaciones den el mismo binario y las
    // pruebas de los cálculos numéricos se ejecuten siempre con el mismo código generado.
    assert!(output.status.success(), "rustc --version falló");
    assert_eq!(
        actual.trim(),
        "rustc 1.99.1 (58cf8f9c3 2026-10-13)",
        "Compile con el compilador fijado (rustc 1.99.1)"
    );
}
