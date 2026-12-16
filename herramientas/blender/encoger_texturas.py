import sys
from pathlib import Path

import bpy

sys.path.append(str(Path(__file__).resolve().parent))

from piezas_sueltas import exportar, importar


def leer_argumentos():
    argumentos = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if len(argumentos) < 3:
        raise SystemExit("uso: blender -b -P encoger_texturas.py -- lado salida entrada.glb [otras.glb]")
    return int(argumentos[0]), Path(argumentos[1]), [Path(ruta) for ruta in argumentos[2:]]


def principal():
    lado, salida, rutas = leer_argumentos()
    for ruta in rutas:
        modelo = importar(ruta)
        for imagen in bpy.data.images:
            if max(imagen.size) > lado:
                imagen.scale(lado, lado)
        exportar(modelo, salida / ruta.name)


principal()
