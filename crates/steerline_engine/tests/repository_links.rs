//! Guardia del repositorio: ningún archivo de texto del repositorio trae un
//! enlace (una de las marcas de `LINK_MARKS`, en `common/sources.rs`, sin
//! distinguir mayúsculas) fuera de la lista `PERMITIDOS`, y los que traen
//! fuentes (`trae_fuentes`) tampoco nombran un sitio sin su esquema
//! (`hosts_in`). Las fuentes nombran su documento, su tabla y su página, sin
//! enlaces (AGENTS.md, «Vehicle data»); los enlaces que quedan no son fuentes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

use common::sources::{hosts_in, link_marks_in, LINK_MARKS};

/// Un enlace permitido: en qué archivos y cómo empieza. El comienzo se
/// escribe sin el esquema ni el prefijo «www» con su punto, que se quitan
/// también del enlace hallado antes de compararlos: así este archivo no trae
/// enlaces.
struct Permitido {
    /// Rutas desde la raíz del repositorio; `*` vale para cualquier archivo.
    rutas: &'static [&'static str],
    /// Comienzo del enlace; vacío, cualquier enlace del archivo.
    enlace: &'static str,
}

/// Los README, uno por idioma.
const README: &[&str] = &[
    "README.md",
    "docs/readme/README.es.md",
    "docs/readme/README.fr.md",
    "docs/readme/README.de.md",
    "docs/readme/README.it.md",
    "docs/readme/README.zh-CN.md",
    "docs/readme/README.ja.md",
    "docs/readme/README.ko.md",
    "docs/readme/README.pt-BR.md",
    "docs/readme/README.pl.md",
    "docs/readme/README.fi.md",
];

/// Lista corta a propósito: un enlace nuevo se agrega aquí con su razón.
const PERMITIDOS: &[Permitido] = &[
    // El texto de la licencia GPL-3.0, tal como lo publica la FSF.
    Permitido {
        rutas: &["LICENSE"],
        enlace: "",
    },
    // Los README enlazan Open CAD Studio, el programa del que Steerline es
    // complemento.
    Permitido {
        rutas: README,
        enlace: "opencadstudio.com",
    },
    // ... y GitHub Sponsors, para apoyar el proyecto.
    Permitido {
        rutas: README,
        enlace: "github.com/sponsors/jespinolao",
    },
    // ... y el repositorio público, que se pega en el administrador de
    // complementos de OCS para instalar Steerline. La guía, en castellano y en
    // inglés, lo da también.
    Permitido {
        rutas: &[
            "README.md",
            "docs/readme/README.es.md",
            "docs/readme/README.fr.md",
            "docs/readme/README.de.md",
            "docs/readme/README.it.md",
            "docs/readme/README.zh-CN.md",
            "docs/readme/README.ja.md",
            "docs/readme/README.ko.md",
            "docs/readme/README.pt-BR.md",
            "docs/readme/README.pl.md",
            "docs/readme/README.fi.md",
            "docs/guia.md",
            "docs/guide.md",
        ],
        enlace: "github.com/jespinolao/steerline",
    },
    // Rust se instala con rustup: lo enlazan las instrucciones para compilar,
    // los instaladores y la prueba que revisa que los instaladores lo digan.
    Permitido {
        rutas: &[
            "README.md",
            "docs/readme/README.es.md",
            "docs/readme/README.fr.md",
            "docs/readme/README.de.md",
            "docs/readme/README.it.md",
            "docs/readme/README.zh-CN.md",
            "docs/readme/README.ja.md",
            "docs/readme/README.ko.md",
            "docs/readme/README.pt-BR.md",
            "docs/readme/README.pl.md",
            "docs/readme/README.fi.md",
            "docs/guia.md",
            "docs/guide.md",
            "CONTRIBUTING.md",
            "tools/instalar.ps1",
            "tools/instalar.sh",
            "crates/steerline_plugin/src/lib.rs",
        ],
        enlace: "rustup.rs",
    },
    // Cargo: las dependencias de OCS se fijan por su repositorio git, y
    // Cargo.lock anota de dónde sale cada paquete: esos repositorios, el de
    // la biblioteca de dibujo que traen y el índice de crates.io.
    Permitido {
        rutas: &["crates/steerline_plugin/Cargo.toml", "Cargo.lock"],
        enlace: "github.com/HakanSeven12/",
    },
    Permitido {
        rutas: &["Cargo.lock"],
        enlace: "github.com/hakanaktt/acadrust.git",
    },
    Permitido {
        rutas: &["Cargo.lock"],
        enlace: "github.com/rust-lang/crates.io-index",
    },
    // El espacio de nombres de SVG (xmlns), parte del formato de los íconos
    // y de las vistas previas, no un enlace.
    Permitido {
        rutas: &["*"],
        enlace: "w3.org/2000/svg",
    },
    // El generador de avisos de terceros cita el repositorio público como
    // fuente del complemento y la página de cada paquete en crates.io.
    Permitido {
        rutas: &["tools/avisos_terceros.py"],
        enlace: "github.com/jespinolao/steerline",
    },
    Permitido {
        rutas: &["tools/avisos_terceros.py"],
        enlace: "crates.io/crates/",
    },
];

/// Carpetas que no son del proyecto, por nombre y en cualquier nivel: la
/// compilación, git y las herramientas locales. También `docs/superpowers`.
const FUERA: [&str; 4] = ["target", ".git", ".claude", ".superpowers"];

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `ruta` queda fuera: está en una de las carpetas de `FUERA` o en
/// `docs/superpowers`.
fn fuera(ruta: &str) -> bool {
    ruta.split('/').any(|parte| FUERA.contains(&parte)) || ruta.starts_with("docs/superpowers/")
}

/// Los archivos del repositorio, versionados o nuevos y no ignorados
/// (`git ls-files --cached --others --exclude-standard`); sin git, los del
/// árbol. Salvo los de `fuera`. Rutas desde `raiz`, con `/`. Sin AGENTS.md la
/// lista no es la del repositorio, y no pasa.
fn archivos(raiz: &Path) -> Vec<String> {
    let git = Command::new("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .current_dir(raiz)
        .output();
    let todos: Vec<String> = match git {
        Ok(salida) if salida.status.success() => String::from_utf8_lossy(&salida.stdout)
            .split('\0')
            .filter(|ruta| !ruta.is_empty() && !fuera(ruta))
            .map(str::to_string)
            .collect(),
        _ => {
            let mut todos = Vec::new();
            recorrer(raiz, "", &mut todos);
            todos.sort();
            todos
        }
    };
    assert!(
        todos.iter().any(|ruta| ruta == "AGENTS.md"),
        "la lista de archivos de {} no trae AGENTS.md",
        raiz.display()
    );
    todos
}

fn recorrer(raiz: &Path, carpeta: &str, todos: &mut Vec<String>) {
    let Ok(entradas) = fs::read_dir(raiz.join(carpeta)) else {
        return;
    };
    for entrada in entradas.flatten() {
        let nombre = entrada.file_name().to_string_lossy().into_owned();
        let ruta = if carpeta.is_empty() {
            nombre.clone()
        } else {
            format!("{carpeta}/{nombre}")
        };
        if FUERA.contains(&nombre.as_str()) || ruta == "docs/superpowers" {
            continue;
        }
        match entrada.file_type() {
            Ok(tipo) if tipo.is_dir() => recorrer(raiz, &ruta, todos),
            Ok(tipo) if tipo.is_file() => todos.push(ruta),
            _ => {}
        }
    }
}

/// Los enlaces de `linea`, con dónde empieza cada uno: desde su marca, sin
/// distinguir mayúsculas, hasta el primer espacio o signo que lo cierra, sin
/// el punto final de una oración.
fn enlaces(linea: &str) -> Vec<(usize, &str)> {
    let mut inicios: Vec<usize> = link_marks_in(linea).into_iter().map(|(i, _)| i).collect();
    inicios.dedup();
    inicios
        .into_iter()
        .map(|i| {
            let resto = &linea[i..];
            let fin = resto
                .find(|c: char| c.is_whitespace() || "\"'`<>()[]{}\\,;|«»".contains(c))
                .unwrap_or(resto.len());
            (i, resto[..fin].trim_end_matches(['.', ':']))
        })
        .collect()
}

/// Los archivos que traen fuentes o las piden: las hojas de vehículos y de
/// forma 3D, los documentos y las guías para aportar. En ellos tampoco se
/// nombra un sitio sin su esquema.
fn trae_fuentes(ruta: &str) -> bool {
    let hoja = |carpeta: &str| ruta.starts_with(carpeta) && ruta.ends_with(".toml");
    hoja("crates/steerline_engine/vehicles/")
        || hoja("crates/steerline_engine/models3d/")
        || (ruta.starts_with("docs/") && ruta.ends_with(".md"))
        || ruta.starts_with(".github/")
        || matches!(ruta, "AGENTS.md" | "CONTRIBUTING.md" | "README.md")
}

/// Los enlaces de `linea` y, si el archivo trae fuentes, los sitios que nombra
/// sin su esquema fuera de esos enlaces, en su orden.
fn hallados_en(ruta: &str, linea: &str) -> Vec<(usize, String)> {
    let enlaces = enlaces(linea);
    let mut hallados: Vec<(usize, String)> = enlaces
        .iter()
        .map(|&(i, enlace)| (i, enlace.to_string()))
        .collect();
    if trae_fuentes(ruta) {
        for (i, sitio) in hosts_in(linea) {
            let dentro = enlaces
                .iter()
                .any(|&(inicio, enlace)| i >= inicio && i < inicio + enlace.len());
            if !dentro {
                hallados.push((i, sitio.to_string()));
            }
        }
    }
    hallados.sort_unstable();
    hallados
}

/// `ruta` es `patron`, o `patron` es `*`.
fn coincide(patron: &str, ruta: &str) -> bool {
    patron == "*" || ruta == patron
}

/// `enlace` empieza como `permitido`, sin contar el esquema ni el prefijo
/// «www», y termina ahí o sigue con su ruta, su consulta, su ancla o su
/// puerto, no con más nombre de dominio. Un usuario antes del sitio
/// (`sitio@otro`) nunca pasa: el sitio es lo que sigue a la arroba.
fn empieza_como(enlace: &str, permitido: &str) -> bool {
    let mut resto = enlace;
    for marca in LINK_MARKS {
        if resto
            .get(..marca.len())
            .is_some_and(|inicio| inicio.eq_ignore_ascii_case(marca))
        {
            resto = &resto[marca.len()..];
        }
    }
    if resto.split('/').next().unwrap_or_default().contains('@') {
        return false;
    }
    let Some(sigue) = resto.strip_prefix(permitido) else {
        return false;
    };
    permitido.is_empty()
        || permitido.ends_with('/')
        || sigue.is_empty()
        || sigue.starts_with(['/', '?', '#', ':'])
}

fn permitido(ruta: &str, enlace: &str) -> bool {
    PERMITIDOS.iter().any(|p| {
        p.rutas.iter().any(|patron| coincide(patron, ruta)) && empieza_como(enlace, p.enlace)
    })
}

/// Las líneas de texto de `ruta`; ninguna en un archivo binario, el que trae
/// un byte nulo, como lo distingue git (una imagen).
fn lineas(raiz: &Path, ruta: &str) -> Vec<String> {
    let Ok(bytes) = fs::read(raiz.join(ruta)) else {
        return Vec::new();
    };
    if bytes.contains(&0) {
        return Vec::new();
    }
    String::from_utf8_lossy(&bytes)
        .lines()
        .map(str::to_string)
        .collect()
}

/// Cada enlace o sitio no permitido de `rutas`, como `ruta:línea: enlace`.
fn enlaces_no_permitidos(raiz: &Path, rutas: &[String]) -> Vec<String> {
    let mut hallados = Vec::new();
    for ruta in rutas {
        for (i, linea) in lineas(raiz, ruta).iter().enumerate() {
            for (_, enlace) in hallados_en(ruta, linea) {
                if !permitido(ruta, &enlace) {
                    hallados.push(format!("{ruta}:{}: {enlace}", i + 1));
                }
            }
        }
    }
    hallados
}

#[test]
fn no_repository_file_has_a_link_outside_the_allow_list() {
    let raiz = raiz();
    let hallados = enlaces_no_permitidos(&raiz, &archivos(&raiz));
    assert!(
        hallados.is_empty(),
        "{} enlaces fuera de la lista de permitidos; una fuente nombra su documento, su tabla y su página:\n{}",
        hallados.len(),
        hallados.join("\n")
    );
}

/// Enlaces de prueba, armados con `LINK_MARKS` para que este archivo no
/// traiga ninguno.
fn https(resto: &str) -> String {
    format!("{}{resto}", LINK_MARKS[1])
}

fn www(resto: &str) -> String {
    format!("{}{resto}", LINK_MARKS[2])
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "steerline-repository-links-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, ruta: &str, bytes: &[u8]) {
    let path = dir.join(ruta);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// En un árbol sintético, el enlace de una fuente se informa con su archivo
/// y su línea, también el de un dominio que solo empieza como uno permitido,
/// el de una hoja de forma 3D y el de un texto que no es UTF-8; el permitido
/// y los bytes de una imagen, no.
#[test]
fn a_link_outside_the_allow_list_is_reported_with_its_file_and_line() {
    let dir = scratch_dir("sintetico");
    let fuentes = format!(
        "# Fuentes\r\nFicha técnica, p. 3 ({}).\r\nOtra: {}.\n",
        https("ejemplo.org/a.pdf"),
        www("ejemplo.org/b")
    );
    write(&dir, "docs/fuentes.md", fuentes.as_bytes());
    let readme = format!(
        "Complemento de [Open CAD Studio]({}).\nMás en {}\n",
        https(&www("opencadstudio.com")),
        https(&www("opencadstudio.com.ejemplo.org/x"))
    );
    write(&dir, "README.md", readme.as_bytes());
    let hoja = format!("url = \"{}\"\n", https("ejemplo.org/fotos"));
    write(
        &dir,
        "crates/steerline_engine/models3d/x.toml",
        hoja.as_bytes(),
    );
    let mut imagen = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    imagen.extend_from_slice(https("ejemplo.org").as_bytes());
    write(&dir, "docs/img/x.png", &imagen);
    let mut latin1 = b"Ficha t\xe9cnica: ".to_vec();
    latin1.extend_from_slice(https("ejemplo.org/c.pdf").as_bytes());
    write(&dir, "docs/latin1.md", &latin1);
    let rutas = [
        "docs/fuentes.md",
        "README.md",
        "crates/steerline_engine/models3d/x.toml",
        "docs/img/x.png",
        "docs/latin1.md",
    ]
    .map(String::from);
    let hallados = enlaces_no_permitidos(&dir, &rutas);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        hallados,
        vec![
            format!("docs/fuentes.md:2: {}", https("ejemplo.org/a.pdf")),
            format!("docs/fuentes.md:3: {}", www("ejemplo.org/b")),
            format!(
                "README.md:2: {}",
                https(&www("opencadstudio.com.ejemplo.org/x"))
            ),
            format!(
                "crates/steerline_engine/models3d/x.toml:1: {}",
                https("ejemplo.org/fotos")
            ),
            format!("docs/latin1.md:1: {}", https("ejemplo.org/c.pdf")),
        ]
    );
}

/// Sin git, el recorrido del árbol salta la compilación, git y las
/// herramientas locales.
#[test]
fn the_tree_walk_skips_build_git_and_tool_folders() {
    let dir = scratch_dir("arbol");
    for ruta in [
        "README.md",
        "docs/guia.md",
        "docs/superpowers/plan.md",
        "target/release/x.txt",
        ".git",
        ".claude/worktrees/a/README.md",
        ".superpowers/notas.md",
        "crates/x/target/y.txt",
    ] {
        write(&dir, ruta, b"x");
    }
    let mut todos = Vec::new();
    recorrer(&dir, "", &mut todos);
    todos.sort();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(todos, vec!["README.md", "docs/guia.md"]);
}

/// Un nombre de host sin esquema, en un archivo que trae fuentes, cuenta como
/// enlace: el de un sitio que aloja copias, el de un archivo web y el de un
/// sitio nombrado sin dominio. Un esquema en mayúsculas cuenta en cualquier
/// archivo. Los nombres de archivo, cuyas extensiones son a veces dominios de
/// país, no cuentan.
#[test]
fn bare_hosts_and_capitals_are_reported() {
    let dir = scratch_dir("hosts");
    let mayusculas = concat!("HTTPS", "://EJEMPLO.ORG/FICHA.PDF");
    let fuentes = format!(
        "Copia en scribd.com/document/123/ficha.pdf.\n\
         Archivada en web.archive.org/web/2020/ficha.pdf\n\
         {mayusculas}\n\
         Ver README.md, lock_to_lock.rs, instalar.sh, plugin.toml y avisos_terceros.py.\n\
         La ficha estaba en Scribd.\n"
    );
    write(&dir, "docs/alturas.md", fuentes.as_bytes());
    let codigo = format!("// {mayusculas} y scribd.com/x\n");
    write(&dir, "crates/x/src/lib.rs", codigo.as_bytes());
    let rutas = ["docs/alturas.md", "crates/x/src/lib.rs"].map(String::from);
    let hallados = enlaces_no_permitidos(&dir, &rutas);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        hallados,
        vec![
            "docs/alturas.md:1: scribd.com/document/123/ficha.pdf".to_string(),
            "docs/alturas.md:2: web.archive.org/web/2020/ficha.pdf".to_string(),
            format!("docs/alturas.md:3: {mayusculas}"),
            "docs/alturas.md:5: Scribd".to_string(),
            format!("crates/x/src/lib.rs:1: {mayusculas}"),
        ]
    );
}

/// Un enlace que solo empieza como uno permitido no pasa: lo que va antes de
/// una arroba no es el sitio.
#[test]
fn a_link_with_a_user_before_the_host_is_reported() {
    let dir = scratch_dir("arroba");
    let enlace = format!("{}@ejemplo.org/x.pdf", https(&www("opencadstudio.com")));
    write(&dir, "README.md", format!("[OCS]({enlace})\n").as_bytes());
    let hallados = enlaces_no_permitidos(&dir, &["README.md".to_string()]);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(hallados, vec![format!("README.md:1: {enlace}")]);
}

/// Los archivos de Cargo traen solo los repositorios de sus dependencias: un
/// enlace en un comentario cuenta.
#[test]
fn a_link_in_a_cargo_comment_is_reported() {
    let dir = scratch_dir("cargo");
    let ficha = https("ejemplo.org/ficha.pdf");
    let manifiesto = format!(
        "# Ficha: {ficha}\nocs_plugin_api = {{ git = \"{}\" }}\n",
        https("github.com/HakanSeven12/OpenCADStudio")
    );
    let ruta = "crates/steerline_plugin/Cargo.toml";
    write(&dir, ruta, manifiesto.as_bytes());
    let hallados = enlaces_no_permitidos(&dir, &[ruta.to_string()]);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(hallados, vec![format!("{ruta}:1: {ficha}")]);
}

/// Un documento nuevo, que aún no se agrega al repositorio, también se revisa.
#[test]
fn an_untracked_file_is_listed() {
    let dir = scratch_dir("sin-agregar");
    write(&dir, "AGENTS.md", b"x");
    write(
        &dir,
        "docs/nuevo.md",
        https("ejemplo.org/ficha.pdf").as_bytes(),
    );
    let _ = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&dir)
        .status();
    let listados = archivos(&dir);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        listados.iter().any(|ruta| ruta == "docs/nuevo.md"),
        "{listados:?}"
    );
}

/// Una lista vacía no pasa: sin AGENTS.md no es la del repositorio.
#[test]
#[should_panic(expected = "AGENTS.md")]
fn an_empty_listing_does_not_pass() {
    let dir = std::env::temp_dir().join(format!(
        "steerline-repository-links-no-existe-{}",
        std::process::id()
    ));
    let _ = archivos(&dir);
}
