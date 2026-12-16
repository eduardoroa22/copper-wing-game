import sys
from math import pi
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

sys.path.append(str(Path(__file__).resolve().parent))

from horneado import hornear_version_ligera

TRIANGULOS_OBJETIVO = {
    "nave_cobre": 12000,
    "ro_piloto": 12000,
    "brujula": 10000,
    "segador": 10000,
    "trillador": 18000,
    "bidon_combustible": 6000,
    "silo_flotante": 10000,
    "cosechadora": 40000,
    "fumigador": 10000,
    "espantapajaros": 10000,
    "semilla_dorada": 4000,
    "terraza_flotante": 12000,
    "regulador_de_carga": 10000,
    "desgranadora": 10000,
    "empacadora": 12000,
    "tolva": 24000,
    "nave_colibri": 14000,
    "nave_avispa": 18000,
    "nave_cobre_doble": 14000,
    "nave_buey": 18000,
    "nave_libelula": 16000,
    "nave_condor": 14000,
    "nave_garza": 16000,
    "helice_garza": 2400,
    "misil_buscador": 900,
    "misil_enjambre": 1100,
    "misil_trueno": 2200,
    "misil_racimo": 2600,
    "ametralladora": 2600,
    "remachador": 2400,
    "dron": 3000,
    "trasplantadora": 9000,
    "achicadora": 6000,
    "drenadora": 14000,
    "drenadora_boca": 3000,
}
MIRAN_DE_LADO = {
    "misil_enjambre",
    "misil_trueno",
    "misil_racimo",
    "remachador",
    "nave_buey",
    "nave_libelula",
}
LARGO_DE_LOS_QUE_VIENEN_DE_ESPALDAS = {
    "trasplantadora": 0.74,
}
ORIGEN_EN_EL_CENTRO = {
    "drenadora",
    "drenadora_boca",
}
TRIANGULOS_POR_DEFECTO = 10000
LADO_MAXIMO_DE_TEXTURA = 2048
CALIDAD_JPEG = 90


def leer_argumentos():
    argumentos = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if len(argumentos) < 2:
        raise SystemExit("uso: blender -b -P optimizar_modelos.py -- entrada salida [nombres]")
    return Path(argumentos[0]), Path(argumentos[1]), set(argumentos[2:])


def vaciar_escena():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def importar_glb(ruta):
    bpy.ops.import_scene.gltf(filepath=str(ruta))


def mallas_de_la_escena():
    return [objeto for objeto in bpy.context.scene.objects if objeto.type == "MESH"]


def contar_triangulos(objeto):
    return sum(len(poligono.vertices) - 2 for poligono in objeto.data.polygons)


def poner_de_frente(mallas):
    for malla in mallas:
        malla.data.transform(Matrix.Rotation(pi / 2, 4, "Z") @ malla.matrix_world)
        malla.matrix_world = Matrix.Identity(4)


def medir_caja(mallas):
    puntos = [vertice.co for malla in mallas for vertice in malla.data.vertices]
    minimo = Vector([min(punto[eje] for punto in puntos) for eje in range(3)])
    maximo = Vector([max(punto[eje] for punto in puntos) for eje in range(3)])
    return minimo, maximo


def dar_la_vuelta(mallas, largo):
    giro = Matrix.Rotation(pi, 4, "Z")
    acortado = Matrix.Diagonal((1.0, largo, 1.0, 1.0))
    for malla in mallas:
        malla.data.transform(acortado @ giro @ malla.matrix_world)
        malla.matrix_world = Matrix.Identity(4)
    minimo, maximo = medir_caja(mallas)
    centro = (minimo + maximo) / 2
    base = Matrix.Translation((-centro.x, -centro.y, -minimo.z))
    escala = Matrix.Scale(1 / max(maximo - minimo), 4)
    for malla in mallas:
        malla.data.transform(escala @ base)


def centrar_el_origen(mallas):
    for malla in mallas:
        malla.data.transform(malla.matrix_world)
        malla.matrix_world = Matrix.Identity(4)
    minimo, maximo = medir_caja(mallas)
    centrado = Matrix.Translation(-(minimo + maximo) / 2)
    escala = Matrix.Scale(1 / max(maximo - minimo), 4)
    for malla in mallas:
        malla.data.transform(escala @ centrado)


def reducir_texturas():
    for imagen in bpy.data.images:
        ancho, alto = imagen.size
        lado_mayor = max(ancho, alto)
        if lado_mayor > LADO_MAXIMO_DE_TEXTURA:
            escala = LADO_MAXIMO_DE_TEXTURA / lado_mayor
            imagen.scale(int(ancho * escala), int(alto * escala))


def exportar_glb(ruta):
    bpy.ops.export_scene.gltf(
        filepath=str(ruta),
        export_format="GLB",
        export_image_format="JPEG",
        export_jpeg_quality=CALIDAD_JPEG,
        export_animations=True,
        export_skins=True,
        export_apply=False,
    )


def optimizar_modelo(ruta_entrada, carpeta_salida):
    nombre = ruta_entrada.stem
    objetivo = TRIANGULOS_OBJETIVO.get(nombre, TRIANGULOS_POR_DEFECTO)
    vaciar_escena()
    importar_glb(ruta_entrada)
    mallas = mallas_de_la_escena()
    antes = sum(contar_triangulos(malla) for malla in mallas)
    if antes > objetivo:
        mallas = [hornear_version_ligera(mallas, objetivo, contar_triangulos)]
    if nombre in MIRAN_DE_LADO:
        poner_de_frente(mallas)
    if nombre in LARGO_DE_LOS_QUE_VIENEN_DE_ESPALDAS:
        dar_la_vuelta(mallas, LARGO_DE_LOS_QUE_VIENEN_DE_ESPALDAS[nombre])
    if nombre in ORIGEN_EN_EL_CENTRO:
        centrar_el_origen(mallas)
    reducir_texturas()
    despues = sum(contar_triangulos(malla) for malla in mallas)
    ruta_salida = carpeta_salida / f"{nombre}.glb"
    exportar_glb(ruta_salida)
    tamanio = ruta_salida.stat().st_size / 1_000_000
    print(f"RESULTADO {nombre}: {antes} -> {despues} triangulos, {tamanio:.1f} MB", flush=True)


def principal():
    carpeta_entrada, carpeta_salida, nombres = leer_argumentos()
    carpeta_salida.mkdir(parents=True, exist_ok=True)
    for ruta in sorted(carpeta_entrada.glob("*.glb")):
        if not nombres or ruta.stem in nombres:
            optimizar_modelo(ruta, carpeta_salida)


principal()
