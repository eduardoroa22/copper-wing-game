from math import sin, tau

import bpy
from mathutils import Vector

PREFIJO = "mixamorig:"
CUADROS_DE_UNION = 14


def crear_destinos(esqueleto, palancas):
    destinos = {}
    for lado, lugar in palancas.items():
        destino = bpy.data.objects.new(f"destino_{lado}", None)
        bpy.context.scene.collection.objects.link(destino)
        destino.parent = esqueleto.parent
        destinos[lado] = (destino, Vector(lugar))
        atadura = esqueleto.pose.bones[f"{PREFIJO}{lado}ForeArm"].constraints.new("IK")
        atadura.target = destino
        atadura.chain_count = 2
    return destinos


def mover_destinos(destinos, avance, vaiven):
    for indice, (destino, lugar) in enumerate(destinos.values()):
        destino.location = lugar + Vector((0.0, vaiven * sin(tau * (avance + 0.5 * indice)), 0.0))


def giros_locales(esqueleto, cuadro, destinos, avance, vaiven):
    mover_destinos(destinos, avance, vaiven)
    bpy.context.scene.frame_set(cuadro)
    evaluado = esqueleto.evaluated_get(bpy.context.evaluated_depsgraph_get())
    posturas = {}
    for hueso in evaluado.pose.bones:
        local = evaluado.convert_space(
            pose_bone=hueso, matrix=hueso.matrix, from_space="POSE", to_space="LOCAL"
        )
        posturas[hueso.name] = (local.to_translation(), local.to_quaternion())
    return posturas


def unir_los_extremos(cuadros):
    utiles = len(cuadros) - CUADROS_DE_UNION
    unidos = []
    for indice, postura in enumerate(cuadros[:utiles]):
        if indice < CUADROS_DE_UNION:
            final, peso = cuadros[utiles + indice], indice / CUADROS_DE_UNION
            postura = {
                nombre: (final[nombre][0].lerp(lugar, peso), final[nombre][1].slerp(giro, peso))
                for nombre, (lugar, giro) in postura.items()
            }
        unidos.append(postura)
    return [*unidos, unidos[0]]


def escribir_accion(esqueleto, nombre, posturas):
    accion = bpy.data.actions.new(nombre)
    esqueleto.animation_data.action = accion
    previos = {}
    for indice, postura in enumerate(posturas):
        for hueso in esqueleto.pose.bones:
            lugar, giro = postura[hueso.name]
            if hueso.name in previos and previos[hueso.name].dot(giro) < 0.0:
                giro = -giro
            previos[hueso.name] = giro
            hueso.rotation_mode = "QUATERNION"
            hueso.rotation_quaternion = giro
            hueso.keyframe_insert("rotation_quaternion", frame=indice + 1)
            if hueso.name == f"{PREFIJO}Hips":
                hueso.location = lugar
                hueso.keyframe_insert("location", frame=indice + 1)
    esqueleto.animation_data.action = None
    return accion


def agarrar_palancas(esqueleto, accion, nombre, palancas, vaiven):
    destinos = crear_destinos(esqueleto, palancas)
    esqueleto.animation_data.action = accion
    primero, ultimo = (int(valor) for valor in accion.frame_range)
    utiles = ultimo - primero + 1 - CUADROS_DE_UNION
    cuadros = [
        giros_locales(esqueleto, cuadro, destinos, (cuadro - primero) / utiles, vaiven)
        for cuadro in range(primero, ultimo + 1)
    ]
    for lado, (destino, _) in destinos.items():
        hueso = esqueleto.pose.bones[f"{PREFIJO}{lado}ForeArm"]
        hueso.constraints.remove(hueso.constraints[-1])
        bpy.data.objects.remove(destino, do_unlink=True)
    return escribir_accion(esqueleto, nombre, unir_los_extremos(cuadros))
