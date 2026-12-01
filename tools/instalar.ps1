# Instala Steerline en Open CAD Studio (Windows).
# Uso: powershell -ExecutionPolicy Bypass -File tools\instalar.ps1
# Con OCS_PLUGINS_DIR definida, instala en esa carpeta en lugar de la de OCS.
$ErrorActionPreference = 'Stop'

$raiz = Split-Path -Parent $PSScriptRoot

# Carpeta de complementos de OCS (misma regla que usa OCS al iniciar).
if ($env:OCS_PLUGINS_DIR) {
    $complementos = $env:OCS_PLUGINS_DIR
} elseif ($env:APPDATA) {
    $complementos = Join-Path $env:APPDATA 'OpenCADStudio\plugins'
} else {
    throw 'No se pudo ubicar la carpeta de complementos: defina APPDATA u OCS_PLUGINS_DIR.'
}
# Ruta absoluta desde la carpeta actual de PowerShell: la instalación y la
# limpieza de abajo usan así la misma carpeta, aunque la ruta sea relativa.
$complementos = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($complementos)
$destino = Join-Path $complementos 'cl.steerline'

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'No se encontró cargo, el compilador de Rust. Instale Rust desde https://rustup.rs, abra una consola nueva y vuelva a ejecutar este instalador.'
}

Write-Host 'Compilando Steerline (release)...'
Push-Location $raiz
try {
    cargo build --locked --release -p steerline_plugin --lib
    if ($LASTEXITCODE -ne 0) { throw 'La compilación falló.' }
    # El nombre de la biblioteca en las versiones publicadas, el que busca el
    # administrador de complementos de OCS, con la arquitectura del
    # compilador: OCS llama aarch64 a la ARM de 64 bits y x86_64 a la otra.
    $anfitrion = rustc -vV | Where-Object { $_ -like 'host: *' }
    $arquitectura = if ($anfitrion -like 'host: aarch64-*') { 'aarch64' } else { 'x86_64' }
    $nombre = "cl.steerline-windows-$arquitectura.dll"
} finally {
    Pop-Location
}

$biblioteca = Join-Path $raiz 'target\release\steerline_plugin.dll'
if (-not (Test-Path -LiteralPath $biblioteca)) { throw "No se encontró $biblioteca" }

New-Item -ItemType Directory -Force -Path $destino | Out-Null
# OCS carga la primera biblioteca que encuentra en la carpeta del complemento:
# antes de copiar se quitan todas las de esta carpeta, y solo de ella, también
# la de una versión instalada desde el administrador de complementos. La que
# OCS tiene abierta no se puede borrar, pero sí renombrar al primer
# <nombre>.<n>.old libre, que OCS no carga. Las .old que ya nadie tiene
# abiertas se borran.
(Get-ChildItem -LiteralPath $destino -File) | Where-Object { $_.Name -like '*.old' } | ForEach-Object {
    Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue
}
(Get-ChildItem -LiteralPath $destino -File) | Where-Object { $_.Extension -eq '.dll' } | ForEach-Object {
    $otra = $_
    try {
        Remove-Item -LiteralPath $otra.FullName -Force -ErrorAction Stop
    } catch {
        $n = 1
        while (Test-Path -LiteralPath "$($otra.FullName).$n.old") { $n++ }
        Rename-Item -LiteralPath $otra.FullName -NewName "$($otra.Name).$n.old"
    }
}
Copy-Item -LiteralPath $biblioteca -Destination (Join-Path $destino $nombre) -Force
Copy-Item -LiteralPath (Join-Path $raiz 'plugin.toml') -Destination $destino -Force

# Una instalación anterior de Steerline en otra carpeta (las primeras
# versiones usaban otro id) se quita: con dos, OCS cargaría Steerline dos veces.
# Se reconoce por su plugin.toml, que declara los comandos STEERLINE, y por su
# biblioteca en la carpeta misma. Una carpeta con Cargo.toml o .git es código
# fuente y nunca se toca.
Get-ChildItem -LiteralPath $complementos -Directory | Where-Object { $_.Name -ne 'cl.steerline' } | ForEach-Object {
    # Dentro de catch, $_ es el error y no la carpeta.
    $carpeta = $_.FullName
    $manifiesto = Join-Path $carpeta 'plugin.toml'
    if (-not (Test-Path -LiteralPath $manifiesto -PathType Leaf)) { return }
    if (-not (Select-String -LiteralPath $manifiesto -Pattern '^\s*command_prefixes\s*=\s*\[\s*"STEERLINE"\s*\]' -Quiet)) { return }
    if ((Test-Path -LiteralPath (Join-Path $carpeta 'Cargo.toml')) -or (Test-Path -LiteralPath (Join-Path $carpeta '.git'))) { return }
    if (-not ((Get-ChildItem -LiteralPath $carpeta -File) | Where-Object { $_.Extension -eq '.dll' })) { return }
    try {
        Remove-Item -LiteralPath $carpeta -Recurse -Force -ErrorAction Stop
        Write-Host "Se quitó una instalación anterior: $carpeta"
    } catch {
        Write-Warning "No se pudo quitar la instalación anterior ($carpeta). Cierre Open CAD Studio y bórrela; si queda, OCS cargará Steerline dos veces."
    }
}

Write-Host "Steerline instalado en: $destino"
Write-Host 'Reinicie Open CAD Studio para que cargue el complemento.'
