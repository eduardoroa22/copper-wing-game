import sys
from math import cos, pi, sin
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

sys.path.append(str(Path(__file__).resolve().parent))

from piezas_sueltas import exportar, importar

HUECOS = {
    "nave_avispa": [((0.0, -0.39, 0.186), 1, 0.2, 0.063)],
    "nave_colibri": [((lado * 0.4138, -0.155, 0.148), 1, 0.053, 0.07) for lado in (1, -1)],
    "nave_buey": [((lado * 0.3383, -0.0202, 0.2416), 2, 0.051, 0.05) for lado in (1, -1)],
    "nave_cobre_doble": [((0.0, -0.1, 0.262), 2, 0.056, 0.043)],
}
CUPULAS = {"nave_cobre_doble": ((0.0, -0.1, 0.222), 0.058)}
MERIDIANOS = 16
PARALELOS = 6


def leer_argumentos():
    argumentos = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if len(argumentos) != 2:
        raise SystemExit("uso: blender -b -P quitar_aspas.py -- carpeta_de_entrada carpeta_de_salida")
    return Path(argumentos[0]), Path(argumentos[1])


def esta_dentro(punto, hueco):
    centro, eje, radio, fondo = hueco
    resto = punto - Vector(centro)
    lejos = abs(resto[eje])
    resto[eje] = 0.0
    return resto.length <= radio and lejos <= fondo


def vaciar(malla, huecos):
    sobrantes = [
        cara
        for cara in malla.faces
        if any(all(esta_dentro(vertice.co, hueco) for vertice in cara.verts) for hueco in huecos)
    ]
    muestra = max(sobrantes, key=lambda cara: cara.calc_area())
    coordenadas = malla.loops.layers.uv.active
    color = sum((lazo[coordenadas].uv for lazo in muestra.loops), Vector((0.0, 0.0))) / len(muestra.loops)
    bmesh.ops.delete(malla, geom=sobrantes, context="FACES")
    return color, len(sobrantes)


def punto_de_la_cupula(centro, radio, paralelo, meridiano):
    alto = paralelo / PARALELOS * pi / 2
    giro = meridiano / MERIDIANOS * 2 * pi
    return Vector(centro) + radio * Vector((cos(alto) * cos(giro), cos(alto) * sin(giro), sin(alto)))


def cubrir(malla, centro, radio, color):
    coordenadas = malla.loops.layers.uv.active
    filas = [
        [malla.verts.new(punto_de_la_cupula(centro, radio, fila, paso)) for paso in range(MERIDIANOS)]
        for fila in range(PARALELOS)
    ]
    cima = malla.verts.new(punto_de_la_cupula(centro, radio, PARALELOS, 0))
    for fila in range(PARALELOS):
        for paso in range(MERIDIANOS):
            otro = (paso + 1) % MERIDIANOS
            if fila + 1 < PARALELOS:
                esquinas = (filas[fila][paso], filas[fila][otro], filas[fila + 1][otro], filas[fila + 1][paso])
            else:
                esquinas = (filas[fila][paso], filas[fila][otro], cima)
            cara = malla.faces.new(esquinas)
            cara.smooth = True
            for lazo in cara.loops:
                lazo[coordenadas].uv = color


def principal():
    entrada, salida = leer_argumentos()
    for nombre, huecos in HUECOS.items():
        casco = importar(entrada / f"{nombre}.glb")
        malla = bmesh.new()
        malla.from_mesh(casco.data)
        color, quitadas = vaciar(malla, huecos)
        if nombre in CUPULAS:
            cubrir(malla, *CUPULAS[nombre], color)
        malla.to_mesh(casco.data)
        malla.free()
        print(f"HUECO {nombre}: {quitadas} caras")
        exportar(casco, salida / f"{nombre}.glb")


principal()
