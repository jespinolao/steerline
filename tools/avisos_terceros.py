#!/usr/bin/env python3
"""Genera los avisos de licencias de terceros de las bibliotecas compiladas de Steerline.

Toma las dependencias normales (no de desarrollo ni de compilación, y sin las
macros procedimentales, que no se enlazan) de `steerline_plugin`, tal como las
resuelve `cargo metadata`, en Windows, Linux y macOS y en cualquier
arquitectura: una sola lista cubre la biblioteca de cada plataforma de la
versión, aunque algunos crates se enlacen solo en algunas. Comprueba con
`cargo metadata --filter-platform` que no falte ninguno de los que enlaza la
biblioteca de cada plataforma de OCS (`TARGETS`). Lee los archivos de licencia
de cada crate en la caché local de cargo y escribe un único archivo Markdown
(por defecto `target/THIRD-PARTY-NOTICES.md`). Junto a él copia el aviso de
derechos de la biblioteca estándar de Rust, que cada biblioteca dinámica enlaza
estáticamente.

Solo usa la biblioteca estándar de Python (3.10 o posterior).
Uso: python tools/avisos_terceros.py [--out RUTA] [--source-tag ETIQUETA]
Código de salida: 0 si todo crate tiene texto de licencia; 1 si alguno queda
sin texto, falta un aviso obligatorio o falta un crate que enlaza alguna
plataforma; 2 si falla `cargo metadata`.
"""

import argparse
import fnmatch
import hashlib
import itertools
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PACKAGE = "steerline_plugin"
PATTERNS = ("LICENSE*", "LICENCE*", "COPYING*", "NOTICE*", "COPYRIGHT*")
# Avisos de terceros dentro del propio crate (código de otro proyecto que el crate incluye).
THIRD_PARTY = ("THIRD*PARTY*",)
RUST_STD_NOTICE = "THIRD-PARTY-NOTICES-rust-std.html"
SOURCE_REPO = "https://github.com/jespinolao/steerline"
# Crates sin archivo de licencia: (texto que se aplica, procedencia del aviso de derechos).
# "apache" remite al texto Apache-2.0 ya incluido; "mit" lleva el texto MIT con el aviso
# de derechos tomado de los autores del Cargo.toml del crate en la caché de cargo.
FALLBACK = {
    "fluent-langneg": ("apache", None),
    "i_overlay": ("apache", None),
    "intl_pluralrules": ("apache", None),
    "i_key_sort": ("mit", "authors field of the crate's Cargo.toml"),
    "seahash": ("mit", "authors field of the crate's Cargo.toml"),
}
MIT_TEXT = """MIT License

Copyright (c) {holders}

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""
# Crates con alternativas de licencia: la que se aplica.
NOTES = {"self_cell": "Dual-licensed Apache-2.0 OR GPL-2.0-only; the Apache-2.0 licence applies."}
OSES = {
    "windows": {"windows": True, "unix": False, "target_os": "windows", "target_family": "windows"},
    "linux": {"windows": False, "unix": True, "target_os": "linux", "target_family": "unix"},
    "macos": {"windows": False, "unix": True, "target_os": "macos", "target_family": "unix"},
}
# Las plataformas de las versiones publicadas, las que conoce el administrador de
# complementos de OCS: Windows, Linux y macOS, en x86_64 y en aarch64.
TARGETS = (
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
)


# ---------------------------------------------------------------- cfg / target

def _tokens(expr):
    return re.findall(r'"[^"]*"|[A-Za-z_][A-Za-z0-9_]*|[(),=]', expr)


def _parse(toks, i):
    """Devuelve (arbol, siguiente indice). Hojas: ('p', clave, valor|None)."""
    name = toks[i]
    if i + 1 < len(toks) and toks[i + 1] == "(":
        i += 2
        args = []
        while toks[i] != ")":
            node, i = _parse(toks, i)
            args.append(node)
            if toks[i] == ",":
                i += 1
        return (name, args), i + 1
    if i + 1 < len(toks) and toks[i + 1] == "=":
        return ("p", name, toks[i + 2].strip('"')), i + 3
    return ("p", name, None), i + 1


def _eval(node, env, unknown):
    if node[0] == "all":
        return all(_eval(a, env, unknown) for a in node[1])
    if node[0] == "any":
        return any(_eval(a, env, unknown) for a in node[1])
    if node[0] == "not":
        return not _eval(node[1][0], env, unknown)
    _, key, val = node
    if val is None and key in env:
        return env[key]
    if val is not None and key in env:
        return env[key] == val
    return unknown[(key, val)]


def _leaves(node, acc):
    if node[0] in ("all", "any", "not"):
        for a in node[1]:
            _leaves(a, acc)
    else:
        _, key, val = node
        if key not in ("windows", "unix", "target_os", "target_family"):
            acc.add((key, val))


def target_applies(target):
    """True si la dependencia se enlaza en Windows, Linux o macOS."""
    if target is None:
        return True
    if not target.startswith("cfg("):
        t = target.lower()
        return any(s in t for s in ("windows", "linux", "apple", "darwin"))
    tree, _ = _parse(_tokens(target[4:-1]), 0)
    other = set()
    _leaves(tree, other)
    other = sorted(other, key=str)
    # Los predicados que no son de sistema (arquitectura, features...) se prueban
    # con todos los valores posibles: ante la duda, la dependencia se incluye.
    for env in OSES.values():
        for vals in itertools.product((False, True), repeat=len(other)):
            if _eval(tree, env, dict(zip(other, vals))):
                return True
    return False


# ------------------------------------------------------------------- metadata

def load_metadata(*extra):
    res = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", *extra],
        cwd=ROOT, capture_output=True, text=True, encoding="utf-8",
    )
    if res.returncode != 0:
        sys.stderr.write(res.stderr)
        sys.exit(2)
    return json.loads(res.stdout)


def linked_packages(meta, applies=target_applies):
    """Los crates que enlaza `steerline_plugin`: los que alcanzan sus dependencias
    normales cuyo objetivo cumple `applies`."""
    pkgs = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    start = next(p["id"] for p in meta["packages"] if p["name"] == PACKAGE)
    members = set(meta["workspace_members"])

    def is_macro(pkg_id):
        return any("proc-macro" in t["kind"] for t in pkgs[pkg_id]["targets"])

    seen, stack = set(), [start]
    while stack:
        cur = stack.pop()
        if cur in seen or (cur != start and is_macro(cur)):
            continue  # las macros procedimentales y lo que solo ellas usan no se enlazan
        seen.add(cur)
        for dep in nodes[cur]["deps"]:
            if any(k["kind"] is None and applies(k["target"]) for k in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    chosen = [pkgs[i] for i in seen if i not in members]
    return sorted(chosen, key=lambda p: (p["name"].lower(), p["version"]))


def missing_on_targets(packages):
    """Los crates que enlaza la biblioteca de alguna plataforma de `TARGETS`, según
    `cargo metadata --filter-platform`, y que faltan en `packages`."""
    listed = {p["id"] for p in packages}
    missing = {}
    for target in TARGETS:
        # Esa resolución trae solo las dependencias que se enlazan en `target`.
        for pkg in linked_packages(load_metadata("--filter-platform", target), lambda _: True):
            if pkg["id"] not in listed:
                missing.setdefault(f"{pkg['name']} {pkg['version']}", []).append(target)
    return [f"{label}: linked on {', '.join(targets)}, but not in the notices"
            for label, targets in sorted(missing.items())]


# -------------------------------------------------------------------- ficheros

def read_text(path):
    return path.read_bytes().decode("utf-8", errors="replace").replace("\r\n", "\n").strip("\n")


def find_files(directory, patterns):
    found = []
    for f in sorted(directory.iterdir(), key=lambda p: p.name.lower()):
        if f.is_file() and any(fnmatch.fnmatch(f.name.upper(), p) for p in patterns):
            found.append(f)
    return found


def licence_files(pkg):
    crate_dir = Path(pkg["manifest_path"]).parent
    files = find_files(crate_dir, PATTERNS)
    if not files and "git+" in (pkg["source"] or ""):
        # Crate dentro de un repositorio git: la licencia suele estar en la raíz del checkout.
        parent = crate_dir.parent
        while parent != parent.parent and not files and parent.parent.name != "checkouts":
            files = find_files(parent, PATTERNS)
            parent = parent.parent
    return files + find_files(crate_dir, THIRD_PARTY)


# ---------------------------------------------------------------------- salida

def fence_for(text):
    longest = max((len(m) for m in re.findall(r"`+", text)), default=0)
    return "`" * max(3, longest + 1)


def anchor(text):
    return re.sub(r"[^a-z0-9 _-]", "", text.lower()).replace(" ", "-")


def repo_url(pkg):
    src = pkg.get("source") or ""
    if src.startswith("git+"):
        repo = src[4:].split("?")[0].split("#")[0]
        rev = src.rsplit("#", 1)[-1]
        return f"{repo.removesuffix('.git')}/tree/{rev}"
    return f"https://crates.io/crates/{pkg['name']}/{pkg['version']}"


def holders(pkg):
    names = [re.sub(r"\s*<[^>]*>", "", a).strip() for a in pkg.get("authors") or []]
    return ", ".join(n for n in names if n)


def build(packages, source_tag):
    """Devuelve (markdown, número de textos, crates sin archivo, problemas)."""
    texts = {}    # hash -> (id, texto)
    names = {}    # hash -> nombres de archivo
    users = {}    # hash -> "crate versión"
    entries = []  # (pkg, [(nombre, hash)], nota)
    problems = []

    def add(pkg, name, text):
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        if h not in texts:
            texts[h] = (len(texts) + 1, text)
            names[h], users[h] = set(), []
        names[h].add(name)
        label = f"{pkg['name']} {pkg['version']}"
        if label not in users[h]:
            users[h].append(label)
        return h

    no_files = []
    for pkg in packages:
        files = []
        for f in licence_files(pkg):
            text = read_text(f)
            if text:
                files.append((f.name, add(pkg, f.name, text)))
        if not files:
            no_files.append(pkg)
        entries.append([pkg, files, None])

    apache = next((h for h, (_, t) in sorted(texts.items(), key=lambda kv: kv[1][0])
                   if t.lstrip().startswith("Apache License") and "Version 2.0" in t), None)
    for entry in entries:
        pkg, files, _ = entry
        if files:
            continue
        kind, source = FALLBACK.get(pkg["name"], (None, None))
        if kind == "apache" and apache:
            files.append(("(fallback)", apache))
            entry[2] = ("No licence file was shipped with the crate. It is dual-licensed "
                        f"({pkg.get('license')}) and the Apache-2.0 text applies.")
        elif kind == "mit" and holders(pkg):
            files.append(("(fallback)", add(pkg, "(fallback)", MIT_TEXT.format(holders=holders(pkg)))))
            entry[2] = ("No licence file was shipped with the crate. The MIT text applies; the "
                        f"copyright holders ({holders(pkg)}) come from the {source}.")
        else:
            problems.append(f"{pkg['name']} {pkg['version']}: no licence text")
    for pkg, files, _ in entries:
        if pkg["name"] == "acadrust" and not any(
                "Albert Domenech" in texts[h][1] for _, h in files):
            problems.append("acadrust: its bundled MIT notice (ACadSharp) was not found")

    tag = source_tag or "<RELEASE-TAG>"
    out = [
        "# Third-party notices",
        "",
        "Steerline is distributed under GPL-3.0-only. This release has one compiled plugin "
        "library for each system (Windows, Linux, macOS) and architecture (x86_64, aarch64). "
        "Together they link the third-party crates listed below, each under the licence "
        "stated here; a few crates are linked only on some systems or architectures. Each "
        "library also statically links the Rust standard library (MIT OR Apache-2.0), whose "
        f"notices are in [{RUST_STD_NOTICE}](./{RUST_STD_NOTICE}). The full licence and "
        "notice texts follow the table.",
        "",
        f"Corresponding source code: {SOURCE_REPO}, release tag `{tag}`.",
        "",
        "## Contents",
        "",
        "| Crate | Version | Licence |",
        "| --- | --- | --- |",
    ]
    for pkg, _, _ in entries:
        spdx = (pkg.get("license") or "(none stated)").replace("|", "\\|")
        out.append(f"| [{pkg['name']}](#{anchor(pkg['name'] + ' ' + pkg['version'])}) "
                   f"| {pkg['version']} | {spdx} |")
    out += ["", "## Crates", ""]
    for pkg, files, note in entries:
        spdx = pkg.get("license") or pkg.get("license_file") or "(none stated)"
        out += [f"### {pkg['name']} {pkg['version']}", "",
                f"- Licence: {spdx}",
                f"- Source: {repo_url(pkg)}"]
        if pkg["name"] in NOTES:
            out.append(f"- {NOTES[pkg['name']]}")
        if note:
            out.append(f"- {note}")
        for fname, h in files:
            out.append(f"- `{fname}`: text [T{texts[h][0]}](#text-t{texts[h][0]})")
        out.append("")
    out += ["## Licence texts", ""]
    for h, (n, text) in sorted(texts.items(), key=lambda kv: kv[1][0]):
        fence = fence_for(text)
        out += [f"### Text T{n}", "",
                "Files: " + ", ".join(f"`{x}`" for x in sorted(names[h])),
                "", "Applies to: " + ", ".join(users[h]), "",
                fence, text, fence, ""]
    return "\n".join(out), len(texts), no_files, problems


def copy_rust_std_notice(dest_dir):
    res = subprocess.run(["rustc", "--print", "sysroot"], cwd=ROOT,
                         capture_output=True, text=True, encoding="utf-8")
    src = Path(res.stdout.strip()) / "share" / "doc" / "rust" / "COPYRIGHT-library.html"
    if res.returncode != 0 or not src.is_file():
        return f"Rust standard library notice not found: {src}"
    shutil.copyfile(src, dest_dir / RUST_STD_NOTICE)
    return None


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", default=str(ROOT / "target" / "THIRD-PARTY-NOTICES.md"))
    ap.add_argument("--source-tag", default=None,
                    help="etiqueta de la versión donde está el código fuente correspondiente")
    args = ap.parse_args()

    packages = linked_packages(load_metadata())
    body, n_texts, no_files, problems = build(packages, args.source_tag)
    problems += missing_on_targets(packages)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(body + "\n", encoding="utf-8", newline="\n")
    missing = copy_rust_std_notice(out.parent)
    if missing:
        problems.append(missing)

    print(f"{len(packages)} crates, {n_texts} licence texts, "
          f"{len(no_files)} crates without files -> {out}")
    if no_files:
        print("Crates without a licence file (fallback text used):", file=sys.stderr)
        for p in no_files:
            print(f"  {p['name']} {p['version']}: {p.get('license') or '(none)'}", file=sys.stderr)
    for problem in problems:
        print(f"ERROR: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
