#!/usr/bin/env sh
# Instala Steerline en Open CAD Studio (Linux y macOS).
# Uso: sh tools/instalar.sh
# Con OCS_PLUGINS_DIR definida, instala en esa carpeta en lugar de la de OCS.
set -eu

raiz=$(cd "$(dirname "$0")/.." && pwd)

# Biblioteca según la plataforma y carpeta de complementos de OCS
# (misma regla que usa OCS al iniciar).
case "$(uname -s)" in
    Darwin)
        biblioteca=libsteerline_plugin.dylib
        sistema=macos
        extension=dylib
        base="${HOME:?defina HOME}/Library/Application Support"
        ;;
    *)
        biblioteca=libsteerline_plugin.so
        sistema=linux
        extension=so
        base="${XDG_CONFIG_HOME:-${HOME:?defina HOME}/.config}"
        ;;
esac
# OCS llama aarch64 a la arquitectura ARM de 64 bits y x86_64 a cualquier otra.
case "$(uname -m)" in
    aarch64 | arm64) arquitectura=aarch64 ;;
    *) arquitectura=x86_64 ;;
esac
# El nombre de la biblioteca en las versiones publicadas, el que busca el
# administrador de complementos de OCS.
nombre="cl.steerline-$sistema-$arquitectura.$extension"
if [ -n "${OCS_PLUGINS_DIR:-}" ]; then
    complementos=$OCS_PLUGINS_DIR
else
    complementos="$base/OpenCADStudio/plugins"
fi
destino="$complementos/cl.steerline"

command -v cargo >/dev/null 2>&1 || {
    echo "No se encontró cargo, el compilador de Rust. Instale Rust desde https://rustup.rs, abra una consola nueva y vuelva a ejecutar este instalador." >&2
    exit 1
}

echo "Compilando Steerline (release)..."
(cd "$raiz" && cargo build --locked --release -p steerline_plugin --lib)

[ -f "$raiz/target/release/$biblioteca" ] || {
    echo "No se encontró $raiz/target/release/$biblioteca" >&2
    exit 1
}

mkdir -p "$destino"
# OCS carga la primera biblioteca que encuentra en la carpeta del complemento:
# antes de copiar se quitan todas las de esta carpeta, y solo de ella, también
# la de una versión instalada desde el administrador de complementos.
for otra in "$destino"/*."$extension"; do
    [ -f "$otra" ] || continue
    rm -f "$otra"
done
cp -f "$raiz/target/release/$biblioteca" "$destino/$nombre"
cp -f "$raiz/plugin.toml" "$destino/"

# Una instalación anterior de Steerline en otra carpeta (las primeras
# versiones usaban otro id) se quita: con dos, OCS cargaría Steerline dos veces.
# Se reconoce por su plugin.toml, que declara los comandos STEERLINE, y por su
# biblioteca en la carpeta misma. Una carpeta con Cargo.toml o .git es código
# fuente y nunca se toca.
for carpeta in "$complementos"/*/; do
    carpeta=${carpeta%/}
    [ "${carpeta##*/}" = cl.steerline ] && continue
    [ -f "$carpeta/plugin.toml" ] || continue
    grep -Eq '^[[:space:]]*command_prefixes[[:space:]]*=[[:space:]]*\[[[:space:]]*"STEERLINE"[[:space:]]*\]' "$carpeta/plugin.toml" || continue
    { [ -e "$carpeta/Cargo.toml" ] || [ -e "$carpeta/.git" ]; } && continue
    con_biblioteca=false
    for b in "$carpeta"/*."$extension"; do
        [ -f "$b" ] && con_biblioteca=true && break
    done
    $con_biblioteca || continue
    if rm -rf "$carpeta"; then
        echo "Se quitó una instalación anterior: $carpeta"
    else
        echo "No se pudo quitar la instalación anterior ($carpeta). Cierre Open CAD Studio y bórrela; si queda, OCS cargará Steerline dos veces." >&2
    fi
done

echo "Steerline instalado en: $destino"
echo "Reinicie Open CAD Studio para que cargue el complemento."
