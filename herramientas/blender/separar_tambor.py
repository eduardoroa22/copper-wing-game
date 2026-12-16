import sys
from math import hypot
from pathlib import Path

import bmesh
import bpy

sys.path.append(str(Path(__file__).resolve().parent))

from piezas_sueltas import exportar, importar

EJE_DEL_TAMBOR = (-0.405, 0.165)
ALCANCE_DEL_TAMBOR = 0.1
MITAD_DEL_TAMBOR = 0.118


def leer_argumentos():
    argumentos = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if len(argumentos) != 2:
        raise SystemExit("uso: blender -b -P separar_tambor.py -- cosechadora_entera.glb salida")
    return Path(argumentos[0]), Path(argumentos[1])


def es_del_tambor(vertice):
    lejos = hypot(vertice.co.y - EJE_DEL_TAMBOR[0], vertice.co.z - EJE_DEL_TAMBOR[1])
    return lejos <= ALCANCE_DEL_TAMBOR and abs(vertice.co.x) <= MITAD_DEL_TAMBOR


def separar_el_tambor(casco):
    tambor = casco.copy()
    tambor.data = casco.data.copy()
    tambor.name = "cosechadora_tambor"
    bpy.context.collection.objects.link(tambor)
    for objeto, conserva_el_tambor in ((casco, False), (tambor, True)):
        malla = bmesh.new()
        malla.from_mesh(objeto.data)
        sobrantes = [
            cara
            for cara in malla.faces
            if all(es_del_tambor(vertice) for vertice in cara.verts) != conserva_el_tambor
        ]
        bmesh.ops.delete(malla, geom=sobrantes, context="FACES")
        malla.to_mesh(objeto.data)
        malla.free()
    for vertice in tambor.data.vertices:
        vertice.co.y -= EJE_DEL_TAMBOR[0]
        vertice.co.z -= EJE_DEL_TAMBOR[1]
    return tambor


def principal():
    entrada, salida = leer_argumentos()
    casco = importar(entrada)
    tambor = separar_el_tambor(casco)
    exportar(casco, salida / "cosechadora.glb")
    exportar(tambor, salida / "cosechadora_tambor.glb")


principal()
