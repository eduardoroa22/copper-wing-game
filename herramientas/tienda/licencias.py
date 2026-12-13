import json
import pathlib
import subprocess
import sys

PLATAFORMA = "x86_64-pc-windows-msvc"
PREFIJOS = ("license", "licence", "copying", "notice", "copyright", "unlicense")
PAQUETES_PROPIOS = ("copper-wing", "verificador")


def ejecutar(*argumentos):
    return subprocess.run(
        argumentos, check=True, capture_output=True, text=True, encoding="utf-8"
    ).stdout


def nombres_usados():
    arbol = ejecutar(
        "cargo", "tree", "-p", "copper-wing", "-e", "normal", "--target", PLATAFORMA,
        "--prefix", "none", "--format", "{p}",
    )
    usados = set()
    for linea in arbol.splitlines():
        partes = linea.split()
        if len(partes) >= 2:
            usados.add((partes[0], partes[1].removeprefix("v")))
    return usados


def textos_de_licencia(carpeta):
    return [
        archivo
        for archivo in sorted(carpeta.iterdir())
        if archivo.is_file() and archivo.name.lower().startswith(PREFIJOS)
    ]


def redactar(paquetes):
    partes = [
        "ALA DE COBRE / COPPER WING - AVISOS DE TERCEROS",
        "El juego incluye estas bibliotecas de codigo abierto con sus licencias.",
        "This game includes the following open source libraries and their licenses.",
    ]
    textos = {}
    for paquete in paquetes:
        autores = ", ".join(paquete["authors"]) or "sus autores"
        ficha = f"{paquete['name']} {paquete['version']} | {paquete['license']} | {autores}"
        carpeta = pathlib.Path(paquete["manifest_path"]).parent
        archivos = textos_de_licencia(carpeta)
        if not archivos:
            textos.setdefault("", []).append(ficha)
        for archivo in archivos:
            texto = archivo.read_text(encoding="utf-8", errors="replace").strip()
            textos.setdefault(texto, []).append(ficha)
    for texto, fichas in textos.items():
        partes.append("=" * 78)
        partes.append("\n".join(sorted(set(fichas))))
        if texto:
            partes.append("-" * 78 + "\n" + texto)
    return "\n\n".join(partes) + "\n"


def principal(salida):
    metadatos = json.loads(
        ejecutar("cargo", "metadata", "--format-version", "1", "--filter-platform", PLATAFORMA)
    )
    usados = nombres_usados()
    paquetes = [
        paquete
        for paquete in metadatos["packages"]
        if (paquete["name"], paquete["version"]) in usados
        and paquete["name"] not in PAQUETES_PROPIOS
    ]
    paquetes.sort(key=lambda paquete: paquete["name"])
    pathlib.Path(salida).write_text(redactar(paquetes), encoding="utf-8")
    licencias = sorted({paquete["license"] or "SIN LICENCIA" for paquete in paquetes})
    print(f"{len(paquetes)} bibliotecas; licencias: {'; '.join(licencias)}")


if __name__ == "__main__":
    principal(sys.argv[1])
