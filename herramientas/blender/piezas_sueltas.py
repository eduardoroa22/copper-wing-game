import bpy

from horneado import seleccionar_solo

CALIDAD_JPEG = 90


def importar(ruta):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ruta))
    malla = next(objeto for objeto in bpy.context.scene.objects if objeto.type == "MESH")
    seleccionar_solo([malla], malla)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    return malla


def agrupar_por_lugar(malla):
    grupos = {}
    for vertice in malla.verts:
        clave = tuple(round(valor, 4) for valor in vertice.co)
        grupos.setdefault(clave, []).append(vertice)
    return grupos


def partes_sueltas(malla):
    grupos = agrupar_por_lugar(malla)
    vecinos = {}
    for juntos in grupos.values():
        for vertice in juntos:
            vecinos[vertice] = juntos
    vistos = set()
    for semilla in malla.verts:
        if semilla in vistos:
            continue
        vistos.add(semilla)
        pendientes, parte = [semilla], []
        while pendientes:
            vertice = pendientes.pop()
            parte.append(vertice)
            cercanos = [arista.other_vert(vertice) for arista in vertice.link_edges]
            for otro in cercanos + vecinos[vertice]:
                if otro not in vistos:
                    vistos.add(otro)
                    pendientes.append(otro)
        yield parte


def exportar(objeto, ruta):
    seleccionar_solo([objeto], objeto)
    bpy.ops.export_scene.gltf(
        filepath=str(ruta),
        export_format="GLB",
        export_image_format="JPEG",
        export_jpeg_quality=CALIDAD_JPEG,
        use_selection=True,
        export_animations=False,
    )
    triangulos = sum(len(poligono.vertices) - 2 for poligono in objeto.data.polygons)
    print(f"RESULTADO {ruta.name}: {triangulos} triangulos, {ruta.stat().st_size / 1e6:.1f} MB")
