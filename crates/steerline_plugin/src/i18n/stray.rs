//! Ningún texto para el usuario queda escrito en el código del complemento:
//! todos están en los catálogos. La prueba lee cada archivo de `src`, sin sus
//! pruebas, y busca literales que parezcan prosa en castellano, francés,
//! alemán, italiano, portugués, polaco, finlandés, chino, japonés o coreano.

use std::path::Path;

/// Lo que sí queda escrito: el nombre del complemento, los comandos con
/// tilde, el nombre de la tabla de tipos de línea, el mercado de
/// `Variant::Chile` (un dato que traduce `names::market`), y los nombres de
/// norma con aspecto de prosa que cierran el de sus vehículos de diseño, que
/// la lista quita (`select_dialog::base_name`): nombres propios, que no se
/// traducen.
const ALLOWED: &[&str] = &[
    "Steerline",
    "VEHÍCULO",
    "CONFIGURACIÓN",
    "ATRÁS",
    "Continuous",
    "Chile",
    " (Gujo Gyuchik)",
    " (Väylävirasto)",
    " (Veghönnunarreglur)",
    " (Red Book 2000)",
];

/// Las macros y métodos cuyo texto es para quien programa, no para el
/// usuario: el mensaje de un pánico o de una aserción.
const DEVELOPER: &[&str] = &[
    "expect(",
    "panic!(",
    "unreachable!(",
    "debug_assert!(",
    "assert!(",
];

/// `source` sin los elementos marcados `#[cfg(test)]` (módulos, funciones,
/// bloques): cada uno se cambia por líneas vacías.
fn without_tests(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(at) = rest.find("#[cfg(test)]") {
        // Una mención en un comentario no marca nada.
        let line_start = rest[..at].rfind('\n').map_or(0, |n| n + 1);
        if rest[line_start..at].contains("//") {
            out.push_str(&rest[..at + 1]);
            rest = &rest[at + 1..];
            continue;
        }
        out.push_str(&rest[..at]);
        let item = &rest[at..];
        let end = item_end(item);
        out.extend(item[..end].chars().filter(|&c| c == '\n'));
        rest = &item[end..];
    }
    out.push_str(rest);
    out
}

/// Dónde termina el elemento con que empieza `item`: en su `;` o en la llave
/// que cierra su cuerpo, sin contar las de los textos ni los comentarios.
fn item_end(item: &str) -> usize {
    let bytes = item.as_bytes();
    let mut i = "#[cfg(test)]".len();
    let mut depth = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b';' if depth == 0 => return i + 1,
            b'{' => depth += 1,
            // La llave que cierra el bloque donde está el elemento: termina.
            b'}' if depth == 0 => return i,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                i = item[i..].find('\n').map_or(bytes.len(), |n| i + n);
                continue;
            }
            b'"' => {
                i = literal_end(item, i);
                continue;
            }
            b'\'' => {
                i = char_end(item, i);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    bytes.len()
}

/// El final de un carácter (`'x'`, `'\n'`, `'\u{2212}'`) que empieza en
/// `start`, o de una vida (`'a`), que no cierra.
fn char_end(text: &str, start: usize) -> usize {
    let rest = &text[start + 1..];
    let mut chars = rest.char_indices();
    match chars.next() {
        Some((_, '\\')) => rest.find('\'').map_or(text.len(), |n| start + 1 + n + 1),
        Some((_, c)) => match chars.next() {
            Some((n, '\'')) => start + 1 + n + 1,
            _ => start + 1 + c.len_utf8(),
        },
        None => text.len(),
    }
}

/// El final del texto entre comillas (normal o crudo) que empieza en `start`.
fn literal_end(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    if bytes[start] == b'r' {
        let hashes = text[start + 1..].bytes().take_while(|&b| b == b'#').count();
        let open = start + 1 + hashes + 1;
        let close = format!("\"{}", "#".repeat(hashes));
        return text[open..]
            .find(&close)
            .map_or(text.len(), |n| open + n + close.len());
    }
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    text.len()
}

/// Los textos entre comillas de `source`, con la línea donde empiezan y lo
/// que los precede en esa línea; sin los comentarios.
fn literals(source: &str) -> Vec<(usize, String, String)> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                i = source[i..].find('\n').map_or(bytes.len(), |n| i + n);
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                i = source[i..].find("*/").map_or(bytes.len(), |n| i + n + 2);
            }
            b'\'' => i = char_end(source, i),
            b'r' if (bytes.get(i + 1) == Some(&b'"') || bytes.get(i + 1) == Some(&b'#'))
                && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_')) =>
            {
                let hashes = source[i + 1..].bytes().take_while(|&b| b == b'#').count();
                if bytes.get(i + 1 + hashes) != Some(&b'"') {
                    i += 1;
                    continue;
                }
                let end = literal_end(source, i);
                let body = &source[i + 2 + hashes..end - 1 - hashes];
                out.push(context(source, i, body));
                i = end;
            }
            b'"' => {
                let end = literal_end(source, i);
                out.push(context(source, i, &source[i + 1..end - 1]));
                i = end;
            }
            _ => i += 1,
        }
    }
    out
}

/// La línea del texto `body` que empieza en `at`, el texto y lo que lo
/// precede (desde el comienzo de la línea anterior: la llamada puede ir en
/// la línea de arriba).
fn context(source: &str, at: usize, body: &str) -> (usize, String, String) {
    let line = source[..at].matches('\n').count() + 1;
    let before = &source[..at];
    // Hasta doce líneas atrás: una aserción puede abrirse varias arriba.
    let start = before
        .match_indices('\n')
        .map(|(n, _)| n + 1)
        .rev()
        .nth(11)
        .unwrap_or(0);
    (line, body.to_string(), before[start..].to_string())
}

/// Las letras y los signos que solo usa la prosa de los idiomas de
/// Steerline: los del castellano, del francés, del alemán, del italiano, del
/// portugués, del polaco y del finlandés.
const PROSE_CHARS: &str = "áéíóúüñÁÉÍÓÚÜÑ¿¡«»àâæçèêëîïôœùûÿäößÀÂÆÇÈÊËÎÏÔŒÙÛŸÄÖ„“”ìòÌÒãõÃÕ\
                           ąćęłńśźżĄĆĘŁŃŚŹŻåÅ";

/// Si `text` parece prosa para el usuario: letras con tilde, eñe o signos
/// del castellano, el francés, el alemán, el italiano, el portugués, el
/// polaco o el finlandés, cualquier letra o signo del chino, el japonés o el
/// coreano, dos palabras seguidas con minúsculas, o una sola palabra con
/// mayúscula inicial. Las marcas `{…}` de `format!` no cuentan, ni un texto
/// que es marcado SVG.
fn is_prose(text: &str) -> bool {
    let mut plain = String::new();
    let mut depth = 0;
    for c in text.chars() {
        match c {
            '{' => depth += 1,
            '}' if depth > 0 => depth -= 1,
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    let plain = plain.trim();
    if plain.starts_with('<') {
        return false;
    }
    if plain
        .chars()
        .any(|c| PROSE_CHARS.contains(c) || super::is_cjk(c))
    {
        return true;
    }
    let words: Vec<&str> = plain.split_whitespace().collect();
    let lowercase_word = |w: &str| {
        w.chars().filter(|c| c.is_alphabetic()).count() >= 2 && w.chars().any(char::is_lowercase)
    };
    if words.windows(2).any(|pair| {
        pair.iter()
            .all(|w| w.chars().all(|c| c.is_alphabetic() || ".,:;()".contains(c)))
            && pair.iter().all(|w| lowercase_word(w))
    }) {
        return true;
    }
    let word = plain.trim_end_matches([':', '.']);
    let mut chars = word.chars();
    word.chars().count() >= 3
        && chars.next().is_some_and(char::is_uppercase)
        && chars.all(char::is_lowercase)
}

/// Los textos para el usuario que quedan escritos en los archivos de `dir`.
fn stray_in(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .expect("la carpeta del código")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    files.sort();
    for path in files {
        if path.is_dir() {
            found.extend(stray_in(&path));
            continue;
        }
        // Esta prueba misma solo se compila para las pruebas.
        if path.extension().is_none_or(|x| x != "rs") || path.ends_with("i18n/stray.rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path)
            .expect("un archivo del código")
            .replace("\r\n", "\n");
        for (line, text, before) in literals(&without_tests(&source)) {
            let developer = DEVELOPER.iter().any(|call| {
                before
                    .rfind(call)
                    .is_some_and(|at| !before[at..].contains(';'))
            });
            if !developer && is_prose(&text) && !ALLOWED.contains(&text.as_str()) {
                found.push(format!("{}:{line}: {text}", path.display()));
            }
        }
    }
    found
}

#[test]
fn the_detector_tells_prose_from_keys() {
    for prose in [
        "Elija la trayectoria:",
        "Aceptar",
        "No se pudo leer {path}.",
        "Sobra «{extra}».",
        "Vehículo",
        "radio mínimo",
        // También en francés, en alemán y en italiano, aunque sea una
        // palabra suelta.
        "fenêtre",
        "œuvre",
        "größe",
        "„Pfad“",
        "così",
        "però",
        "COSÌ",
        // Y en portugués, también con solo una «ã» o una «õ».
        "não",
        "põe",
        "NÃO",
        // Y en polaco y en finlandés, con una sola letra de su alfabeto.
        "są",
        "być",
        "tę",
        "łuk",
        "koń",
        "oś",
        "źle",
        "że",
        "ŻE",
        "ålandi",
        "Å",
        // Y en chino, en japonés y en coreano, con o sin la marca de un
        // valor.
        "车辆",
        "{name}：",
        "車両",
        "「{path}」",
        "ブロック",
        "차량",
        "{name}을(를)",
    ] {
        assert!(is_prose(prose), "{prose}");
    }
    for key in [
        "STLN LIBRARY",
        "STEERLINE-FICHA",
        "u1.length",
        "counterphase",
        "{name} ({command})",
        "{} m",
        "km/h",
        "Vec::is_empty",
        "<g id=\"silueta\" fill=\"none\">",
        "ByLayer",
        "unit {n}: ",
    ] {
        assert!(!is_prose(key), "{key}");
    }
}

#[test]
fn the_detector_skips_tests_comments_and_characters() {
    let source = "fn a() -> &str { 'x'; '\\''; \"Aceptar\" }\n\
                  // \"Cancelar\"\n\
                  #[cfg(test)]\nmod tests { fn b() { \"Volver\"; } }\n\
                  fn c() { x.expect(\"no se serializa\"); \"Guardar\" }\n";
    let texts: Vec<String> = literals(&without_tests(source))
        .into_iter()
        .map(|(_, text, _)| text)
        .collect();
    assert_eq!(texts, ["Aceptar", "no se serializa", "Guardar"]);
}

/// Los textos para el usuario están en los catálogos, no en el código.
#[test]
fn no_user_text_is_left_in_the_code() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let found = stray_in(&src);
    assert!(
        found.is_empty(),
        "{} textos fuera de los catálogos:\n{}",
        found.len(),
        found.join("\n")
    );
}
