import sys
from pathlib import Path

import bpy

sys.path.append(str(Path(__file__).resolve().parent))

from manos_a_las_palancas import agarrar_palancas

PREFIJO = "mixamorig:"
TORSO = ("Spine2", "Neck", "Head", "Shoulder", "Arm", "Hand")
CALIDAD_JPEG = 90

NOMBRES_DEL_JUEGO = {
    "A driver": "conducir",
    "A cheerful": "contar",
    "wave_goodbye": "despedirse",
    "farewell": "despedirse",
    "bye": "despedirse",
    "sit": "sentarse",
    "laugh": "reir",
    "greet": "saludar",
    "walk": "walk",
    "idle": "idle",
    "jump": "jump",
    "look_around": "look_around",
    "run": "run",
}


GESTOS_SENTADOS = {"contar": "hablar", "despedirse": "despedirse"}

AGARRES = {
    "mateo_de_pie": {
        "palancas": {"Left": (0.105, -0.215, 0.43), "Right": (-0.105, -0.215, 0.43)},
        "vaiven": 0.022,
    },
}


def leer_argumentos():
    argumentos = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if len(argumentos) < 2:
        raise SystemExit("uso: blender -b -P juntar_animaciones.py -- salida.glb base.glb [otros.glb]")
    return Path(argumentos[0]), [Path(ruta) for ruta in argumentos[1:]]


def importar(ruta):
    antes = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(ruta))
    return [objeto for objeto in bpy.data.objects if objeto not in antes]


def nombre_del_juego(accion):
    for inicio, nombre in NOMBRES_DEL_JUEGO.items():
        if accion.name.startswith(inicio):
            return nombre
    return accion.name


def curvas_de(accion):
    return accion.layers[0].strips[0].channelbags[0].fcurves


def es_prescindible(curva):
    es_de_la_cadera = f'"{PREFIJO}Hips"' in curva.data_path
    return curva.data_path.endswith("scale") or (
        curva.data_path.endswith("location") and not es_de_la_cadera
    )


def dejar_solo_los_giros(accion):
    curvas = curvas_de(accion)
    for curva in [curva for curva in curvas if es_prescindible(curva)]:
        curvas.remove(curva)


def es_del_torso(curva):
    hueso = curva.data_path.split('"')[1].removeprefix(PREFIJO)
    return any(parte in hueso for parte in TORSO)


def mezclar_torso(piernas, torso, nombre):
    mezcla = piernas.copy()
    mezcla.name = nombre
    curvas = curvas_de(mezcla)
    for curva in [curva for curva in curvas if es_del_torso(curva)]:
        curvas.remove(curva)
    for curva in curvas_de(torso):
        if not es_del_torso(curva) or not curva.data_path.endswith("rotation_quaternion"):
            continue
        copia = curvas.new(curva.data_path, index=curva.array_index)
        copia.keyframe_points.add(len(curva.keyframe_points))
        for destino, origen in zip(copia.keyframe_points, curva.keyframe_points):
            destino.co = origen.co
            destino.interpolation = "LINEAR"
        copia.update()
    return mezcla


def dejar_en_pistas(esqueleto, acciones):
    esqueleto.animation_data_create()
    esqueleto.animation_data.action = None
    for pista in list(esqueleto.animation_data.nla_tracks):
        esqueleto.animation_data.nla_tracks.remove(pista)
    for nombre, accion in sorted(acciones.items()):
        pista = esqueleto.animation_data.nla_tracks.new()
        pista.name = nombre
        pista.strips.new(nombre, int(accion.frame_range[0]), accion)


def sujetar_los_mandos(esqueleto, acciones, agarre):
    if agarre is None:
        return
    esqueleto.animation_data_create()
    for pista in list(esqueleto.animation_data.nla_tracks):
        esqueleto.animation_data.nla_tracks.remove(pista)
    palancas, vaiven = agarre["palancas"], agarre["vaiven"]
    manos = {"conducir": palancas, "hablar": {"Left": palancas["Left"]}}
    for nombre, agarradas in manos.items():
        previa = acciones[nombre]
        acciones[nombre] = agarrar_palancas(esqueleto, previa, nombre, agarradas, vaiven)


def quitar_mapa_normal():
    for material in bpy.data.materials:
        if material.use_nodes:
            for nodo in [nodo for nodo in material.node_tree.nodes if nodo.type == "NORMAL_MAP"]:
                material.node_tree.nodes.remove(nodo)


def principal():
    salida, rutas = leer_argumentos()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    base = importar(rutas[0])
    esqueleto = next(objeto for objeto in base if objeto.type == "ARMATURE")
    for ruta in rutas[1:]:
        for objeto in importar(ruta):
            bpy.data.objects.remove(objeto, do_unlink=True)
    for accion in bpy.data.actions:
        dejar_solo_los_giros(accion)
    acciones = {nombre_del_juego(accion): accion for accion in bpy.data.actions}
    for gesto, nombre in GESTOS_SENTADOS.items():
        if gesto in acciones and "conducir" in acciones:
            acciones[nombre] = mezclar_torso(acciones["conducir"], acciones[gesto], nombre)
    sujetar_los_mandos(esqueleto, acciones, AGARRES.get(rutas[0].stem))
    dejar_en_pistas(esqueleto, acciones)
    quitar_mapa_normal()
    bpy.ops.export_scene.gltf(
        filepath=str(salida),
        export_format="GLB",
        export_image_format="JPEG",
        export_jpeg_quality=CALIDAD_JPEG,
        export_animation_mode="NLA_TRACKS",
        export_force_sampling=True,
        export_skins=True,
    )
    print(f"RESULTADO {salida.name}: {sorted(acciones)} {salida.stat().st_size / 1e6:.1f} MB")


principal()
