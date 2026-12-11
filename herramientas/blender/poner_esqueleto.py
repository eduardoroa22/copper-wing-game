import sys
from pathlib import Path

import bpy
from mathutils import Vector

PREFIJO = "mixamorig:"
TAMANIO_DE_VOXEL = 0.006

ARTICULACIONES_DEL_PILOTO_ARROZAL = {
    "Hips": ((0.0, -0.02, 0.44), (0.0, -0.02, 0.49)),
    "Spine": ((0.0, -0.02, 0.49), (0.0, -0.015, 0.56)),
    "Spine1": ((0.0, -0.015, 0.56), (0.0, -0.01, 0.63)),
    "Spine2": ((0.0, -0.01, 0.63), (0.0, -0.005, 0.72)),
    "Neck": ((0.0, -0.005, 0.72), (0.0, -0.01, 0.78)),
    "Head": ((0.0, -0.01, 0.78), (0.0, -0.02, 0.95)),
    "HeadTop_End": ((0.0, -0.02, 0.95), (0.0, -0.03, 1.08)),
}

ARTICULACIONES_IZQUIERDAS_DEL_PILOTO_ARROZAL = {
    "UpLeg": ((0.075, -0.02, 0.43), (0.1, -0.035, 0.22)),
    "Leg": ((0.1, -0.035, 0.22), (0.115, -0.02, 0.075)),
    "Foot": ((0.115, -0.02, 0.075), (0.125, -0.09, 0.025)),
    "ToeBase": ((0.125, -0.09, 0.025), (0.13, -0.15, 0.025)),
    "Shoulder": ((0.03, -0.005, 0.7), (0.13, -0.005, 0.7)),
    "Arm": ((0.13, -0.005, 0.7), (0.22, -0.01, 0.6)),
    "ForeArm": ((0.22, -0.01, 0.6), (0.275, -0.015, 0.53)),
    "Hand": ((0.275, -0.015, 0.53), (0.29, -0.015, 0.505)),
}

PUNTA_DEL_PIE_IZQUIERDO = ((0.13, -0.15, 0.025), (0.135, -0.19, 0.025))

ZONA_DEL_CINTURON = {"altura_maxima": 0.55, "ancho_maximo": 0.215}
ZONA_DE_LAS_MANOS = {"altura_minima": 0.4, "altura_maxima": 0.62}
HUESO_DEL_CINTURON = f"{PREFIJO}Hips"


def leer_argumentos():
    argumentos = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if len(argumentos) < 3:
        raise SystemExit("uso: blender -b -P poner_esqueleto.py -- donante.glb entrada.glb salida.glb")
    return Path(argumentos[0]), Path(argumentos[1]), Path(argumentos[2])


def importar(ruta):
    antes = set(bpy.context.scene.objects)
    bpy.ops.import_scene.gltf(filepath=str(ruta))
    return [objeto for objeto in bpy.context.scene.objects if objeto not in antes]


def esqueleto_sin_mallas(objetos):
    esqueleto = next(objeto for objeto in objetos if objeto.type == "ARMATURE")
    for objeto in objetos:
        if objeto is not esqueleto:
            bpy.data.objects.remove(objeto, do_unlink=True)
    return esqueleto


def espejar(punto):
    return (-punto[0], punto[1], punto[2])


def destinos_de_huesos():
    destinos = {f"{PREFIJO}{nombre}": puntos for nombre, puntos in ARTICULACIONES_DEL_PILOTO_ARROZAL.items()}
    for nombre, puntos in ARTICULACIONES_IZQUIERDAS_DEL_PILOTO_ARROZAL.items():
        cabeza, cola = puntos
        destinos[f"{PREFIJO}Left{nombre}"] = (cabeza, cola)
        destinos[f"{PREFIJO}Right{nombre}"] = (espejar(cabeza), espejar(cola))
    cabeza, cola = PUNTA_DEL_PIE_IZQUIERDO
    destinos[f"{PREFIJO}LeftToe_End"] = (cabeza, cola)
    destinos[f"{PREFIJO}RightToe_End"] = (espejar(cabeza), espejar(cola))
    return destinos


def es_dedo(nombre):
    return "Hand" in nombre and nombre not in (f"{PREFIJO}LeftHand", f"{PREFIJO}RightHand")


def lado_del_dedo(nombre):
    return f"{PREFIJO}LeftHand" if nombre.startswith(f"{PREFIJO}Left") else f"{PREFIJO}RightHand"


def entrar_en_edicion(objeto):
    bpy.context.view_layer.objects.active = objeto
    for otro in bpy.context.scene.objects:
        otro.select_set(otro is objeto)
    bpy.ops.object.mode_set(mode="EDIT")


def ajustar_huesos(esqueleto):
    destinos = destinos_de_huesos()
    entrar_en_edicion(esqueleto)
    huesos = esqueleto.data.edit_bones
    manos_antes = {lado: huesos[lado].head.copy() for lado in (f"{PREFIJO}LeftHand", f"{PREFIJO}RightHand")}
    dedos = {hueso.name: (hueso.head.copy(), hueso.tail.copy()) for hueso in huesos if es_dedo(hueso.name)}
    for hueso in huesos:
        hueso.use_connect = False
    for nombre, (cabeza, cola) in destinos.items():
        huesos[nombre].head = Vector(cabeza)
        huesos[nombre].tail = Vector(cola)
    for nombre, (cabeza, cola) in dedos.items():
        lado = lado_del_dedo(nombre)
        desplazamiento = huesos[lado].head - manos_antes[lado]
        huesos[nombre].head = cabeza + desplazamiento
        huesos[nombre].tail = cola + desplazamiento
    bpy.ops.object.mode_set(mode="OBJECT")


def malla_unica(objetos):
    return next(objeto for objeto in objetos if objeto.type == "MESH")


def emparentar(malla, esqueleto, tipo):
    bpy.ops.object.select_all(action="DESELECT")
    malla.select_set(True)
    esqueleto.select_set(True)
    bpy.context.view_layer.objects.active = esqueleto
    bpy.ops.object.parent_set(type=tipo)


def activar_solo(objeto):
    bpy.ops.object.select_all(action="DESELECT")
    objeto.select_set(True)
    bpy.context.view_layer.objects.active = objeto


def copia_cerrada(malla):
    copia = malla.copy()
    copia.data = malla.data.copy()
    bpy.context.scene.collection.objects.link(copia)
    remallado = copia.modifiers.new("remallado", "REMESH")
    remallado.mode = "VOXEL"
    remallado.voxel_size = TAMANIO_DE_VOXEL
    activar_solo(copia)
    bpy.ops.object.modifier_apply(modifier=remallado.name)
    return copia


def copiar_pesos(origen, destino):
    activar_solo(destino)
    transferencia = destino.modifiers.new("pesos", "DATA_TRANSFER")
    transferencia.object = origen
    transferencia.use_vert_data = True
    transferencia.data_types_verts = {"VGROUP_WEIGHTS"}
    transferencia.vert_mapping = "POLYINTERP_NEAREST"
    transferencia.layers_vgroup_select_src = "ALL"
    transferencia.layers_vgroup_select_dst = "NAME"
    bpy.ops.object.datalayout_transfer(modifier=transferencia.name)
    bpy.ops.object.modifier_move_to_index(modifier=transferencia.name, index=0)
    bpy.ops.object.modifier_apply(modifier=transferencia.name)


def es_del_brazo(nombre):
    return "Arm" in nombre or "Hand" in nombre


def esta_en_el_cinturon(punto):
    return punto.z < ZONA_DEL_CINTURON["altura_maxima"] and abs(punto.x) < ZONA_DEL_CINTURON["ancho_maximo"]


def esta_en_las_manos(punto):
    altura_valida = ZONA_DE_LAS_MANOS["altura_minima"] < punto.z < ZONA_DE_LAS_MANOS["altura_maxima"]
    return altura_valida and abs(punto.x) >= ZONA_DEL_CINTURON["ancho_maximo"]


def mano_del_lado(punto):
    return f"{PREFIJO}LeftHand" if punto.x > 0.0 else f"{PREFIJO}RightHand"


def quitar_grupos(malla, vertice, indices, respaldo):
    for indice in [grupo.group for grupo in vertice.groups if grupo.group in indices]:
        malla.vertex_groups[indice].remove([vertice.index])
    if not any(grupo.weight > 0.0 for grupo in vertice.groups):
        malla.vertex_groups[respaldo].add([vertice.index], 1.0, "REPLACE")


def separar_brazos_del_cinturon(malla):
    del_brazo = {grupo.index for grupo in malla.vertex_groups if es_del_brazo(grupo.name)}
    del_cuerpo = {grupo.index for grupo in malla.vertex_groups} - del_brazo
    for vertice in malla.data.vertices:
        punto = malla.matrix_world @ vertice.co
        if esta_en_el_cinturon(punto):
            quitar_grupos(malla, vertice, del_brazo, HUESO_DEL_CINTURON)
        elif esta_en_las_manos(punto):
            quitar_grupos(malla, vertice, del_cuerpo, mano_del_lado(punto))


def pesar_malla(malla, esqueleto):
    copia = copia_cerrada(malla)
    emparentar(copia, esqueleto, "ARMATURE_AUTO")
    emparentar(malla, esqueleto, "ARMATURE_NAME")
    copiar_pesos(copia, malla)
    bpy.data.objects.remove(copia, do_unlink=True)
    separar_brazos_del_cinturon(malla)


def vertices_sin_peso(malla):
    return sum(1 for vertice in malla.data.vertices if not any(grupo.weight > 0.0 for grupo in vertice.groups))


def exportar(ruta):
    bpy.ops.export_scene.gltf(
        filepath=str(ruta),
        export_format="GLB",
        export_image_format="JPEG",
        export_jpeg_quality=90,
        export_animations=True,
        export_skins=True,
        export_apply=False,
    )


def principal():
    donante, entrada, salida = leer_argumentos()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    esqueleto = esqueleto_sin_mallas(importar(donante))
    ajustar_huesos(esqueleto)
    malla = malla_unica(importar(entrada))
    pesar_malla(malla, esqueleto)
    sin_peso = vertices_sin_peso(malla)
    exportar(salida)
    print(f"RESULTADO {salida.stem}: {len(esqueleto.data.bones)} huesos, {sin_peso} vertices sin peso", flush=True)


principal()
