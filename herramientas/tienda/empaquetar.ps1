[CmdletBinding()]
param(
    [string]$HerramientasDeWindows = "$env:USERPROFILE\tools\win-sdk-buildtools\bin\10.0.28000.0\x64"
)

$ErrorActionPreference = "Stop"
$NotaDeLaMusica = @(
    "La musica del juego (recursos/musica) se creo con Google Flow Music y solo se distribuye como parte del juego.",
    "No esta cubierta por la licencia CC BY 4.0 de LICENSE-RECURSOS.",
    "The game music (recursos/musica) was made with Google Flow Music and is distributed only as part of the game.",
    "It is not covered by the CC BY 4.0 license in LICENSE-RECURSOS."
)
$Plataforma = "x86_64-pc-windows-msvc"
$ModelosSinUsar = @("nave_arrozal.glb", "piloto_arrozal.glb")
$Raiz = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$MakeAppx = Join-Path $HerramientasDeWindows "makeappx.exe"
$MakePri = Join-Path $HerramientasDeWindows "makepri.exe"
$Salida = Join-Path $Raiz "target\tienda"
$Contenido = Join-Path $Salida "contenido"

function Confirm-Exito([string]$Paso) {
    if ($LASTEXITCODE -ne 0) { throw "$Paso fallo con codigo $LASTEXITCODE" }
}

function Get-VersionDelJuego {
    $linea = Select-String -Path (Join-Path $Raiz "Cargo.toml") -Pattern '^version = "(\d+\.\d+\.\d+)"' | Select-Object -First 1
    return "$($linea.Matches[0].Groups[1].Value).0"
}

function Build-Ejecutable {
    $cargo = Join-Path $env:USERPROFILE ".cargo"
    $opciones = @(
        "-Ctarget-feature=+crt-static",
        "--remap-path-prefix=$Raiz=juego",
        "--remap-path-prefix=$cargo=cargo"
    )
    $env:CARGO_ENCODED_RUSTFLAGS = $opciones -join [char]0x1f
    try {
        cargo build --release --locked -p copper-wing --target $Plataforma --target-dir (Join-Path $Salida "compilacion")
        Confirm-Exito "La compilacion"
    } finally {
        Remove-Item Env:CARGO_ENCODED_RUSTFLAGS
    }
    return Join-Path $Salida "compilacion\$Plataforma\release\copper-wing.exe"
}

function Copy-Recursos {
    $destino = Join-Path $Contenido "recursos"
    foreach ($carpeta in "modelos", "texturas", "musica", "sonidos", "iconos") {
        $nueva = New-Item -ItemType Directory -Path (Join-Path $destino $carpeta) -Force
        Get-ChildItem (Join-Path $Raiz "recursos\$carpeta") -File |
            Where-Object { $ModelosSinUsar -notcontains $_.Name } |
            Copy-Item -Destination $nueva
    }
    if (-not (Test-Path (Join-Path $destino "musica\tema_de_vuelo.ogg"))) { throw "Falta la musica del juego." }
}

function Copy-Licencias {
    $destino = New-Item -ItemType Directory -Path (Join-Path $Contenido "licencias") -Force
    foreach ($archivo in "LICENSE-MIT", "LICENSE-APACHE", "LICENSE-RECURSOS") {
        Copy-Item (Join-Path $Raiz $archivo) (Join-Path $destino "$archivo.txt")
    }
    $NotaDeLaMusica | Set-Content (Join-Path $destino "MUSICA.txt") -Encoding UTF8
    python (Join-Path $PSScriptRoot "licencias.py") (Join-Path $destino "TERCEROS.txt")
    Confirm-Exito "El listado de licencias"
}

function Write-Manifiesto([string]$Version) {
    $texto = Get-Content (Join-Path $PSScriptRoot "manifiesto.xml") -Raw -Encoding UTF8
    $texto.Replace("{VERSION}", $Version) | Set-Content (Join-Path $Contenido "AppxManifest.xml") -Encoding UTF8
}

function Write-IndiceDeImagenes {
    $ajustes = Join-Path $Salida "indice.xml"
    $indice = Join-Path $Salida "resources.pri"
    & $MakePri createconfig /cf $ajustes /dq es-ES /pv 10.0.0 /o | Out-Null
    Confirm-Exito "makepri createconfig"
    [xml]$xml = Get-Content $ajustes -Raw
    $partes = $xml.SelectSingleNode("//packaging")
    if ($partes) { $partes.ParentNode.RemoveChild($partes) | Out-Null }
    $xml.Save($ajustes)
    & $MakePri new /pr $Contenido /cf $ajustes /mn (Join-Path $Contenido "AppxManifest.xml") /of $indice /o | Out-Null
    Confirm-Exito "makepri new"
    Copy-Item $indice $Contenido
}

Push-Location $Raiz
try {
    $version = Get-VersionDelJuego
    $ejecutable = Build-Ejecutable | Select-Object -Last 1
    if (Test-Path $Contenido) { Remove-Item $Contenido -Recurse -Force }
    New-Item -ItemType Directory -Path $Contenido -Force | Out-Null
    Copy-Item $ejecutable $Contenido
    Copy-Recursos
    Copy-Licencias
    Copy-Item (Join-Path $PSScriptRoot "imagenes") $Contenido -Recurse
    Write-Manifiesto $version
    Write-IndiceDeImagenes
    $paquete = Join-Path $Salida "AlaDeCobre_${version}_x64.msix"
    & $MakeAppx pack /d $Contenido /p $paquete /o | Select-Object -Last 2
    Confirm-Exito "makeappx"
    "{0} ({1:N1} MB)" -f $paquete, ((Get-Item $paquete).Length / 1MB)
} finally {
    Pop-Location
}
