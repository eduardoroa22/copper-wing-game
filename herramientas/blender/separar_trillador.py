import sys
from math import hypot, tau
from pathlib import Path

import bmesh
import bpy

sys.path.append(str(Path(__file__).resolve().parent))

from horneado import configurar_cycles, crear_imagen, montar_material_final, seleccionar_solo

EJE_DEL_RODILLO = (-0.351, 0.126)
ALCANCE_DEL_RODILLO = 0.155
MITAD_DEL_RODILLO = 0.318
LADO_DE_LA_TEXTURA_PEQUENIA = 1024
LADO_DE_LA_TEXTURA_DEL_NUCLEO = 256
CALIDAD_JPEG = 90
NARANJA = (1.0, 0.27, 0.02, 1.0)
NEGRO = (0.012, 0.012, 0.014, 1.0)
ACERO = (0.06, 0.065, 0.08, 1.0)
BRASA = (1.0, 0.2, 0.015, 1.0)


def leer_argumentos():
    argumentos = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if len(argumentos) != 2:
        raise SystemExit("uso: blender -b -P separar_trillador.py -- trillador_entero.glb salida")
    return Path(argumentos[0]), Path(argumentos[1])


def importar(ruta):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ruta))
    malla = next(objeto for objeto in bpy.context.scene.objects if objeto.type == "MESH")
    seleccionar_solo([malla], malla)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    return malla


def es_del_rodillo(vertice):
    lejos = hypot(vertice.co.y - EJE_DEL_RODILLO[0], vertice.co.z - EJE_DEL_RODILLO[1])
    return lejos <= ALCANCE_DEL_RODILLO and abs(vertice.co.x) <= MITAD_DEL_RODILLO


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


def separar_el_rodillo(cuerpo):
    rodillo = cuerpo.copy()
    rodillo.data = cuerpo.data.copy()
    rodillo.name = "trillador_rodillo"
    bpy.context.collection.objects.link(rodillo)
    for objeto, conserva_el_rodillo in ((cuerpo, False), (rodillo, True)):
        malla = bmesh.new()
        malla.from_mesh(objeto.data)
        sobrantes = [
            vertice
            for parte in partes_sueltas(malla)
            if all(es_del_rodillo(vertice) for vertice in parte) != conserva_el_rodillo
            for vertice in parte
        ]
        bmesh.ops.delete(malla, geom=sobrantes, context="VERTS")
        malla.to_mesh(objeto.data)
        malla.free()
    for vertice in rodillo.data.vertices:
        vertice.co.y -= EJE_DEL_RODILLO[0]
        vertice.co.z -= EJE_DEL_RODILLO[1]
    return rodillo


def imagen_de(objeto):
    for nodo in objeto.data.materials[0].node_tree.nodes:
        if nodo.type == "TEX_IMAGE":
            return nodo.image
    raise SystemExit("el modelo no tiene textura")


def hornear_emision(objeto, material, imagen):
    nodo = material.node_tree.nodes.new("ShaderNodeTexImage")
    nodo.image = imagen
    material.node_tree.nodes.active = nodo
    objeto.data.materials.clear()
    objeto.data.materials.append(material)
    seleccionar_solo([objeto], objeto)
    bpy.ops.object.bake(type="EMIT", margin=16, margin_type="EXTEND")
    imagen.pack()


def operar(arbol, operacion, primero, segundo):
    nodo = arbol.nodes.new("ShaderNodeMath")
    nodo.operation = operacion
    for entrada, valor in zip(nodo.inputs, (primero, segundo)):
        if hasattr(valor, "is_output"):
            arbol.links.new(valor, entrada)
        else:
            entrada.default_value = valor
    return nodo.outputs[0]


def entre(arbol, valor, minimo, maximo):
    mayor = operar(arbol, "GREATER_THAN", valor, minimo)
    return operar(arbol, "MULTIPLY", mayor, operar(arbol, "LESS_THAN", valor, maximo))


def mezclar(arbol, factor, primero, segundo, tipo="MIX"):
    nodo = arbol.nodes.new("ShaderNodeMix")
    nodo.data_type = "RGBA"
    nodo.blend_type = tipo
    entradas = [entrada for entrada in nodo.inputs if entrada.type == "RGBA"]
    factores = [entrada for entrada in nodo.inputs if entrada.name == "Factor"]
    for entrada, valor in ((factores[0], factor), (entradas[0], primero), (entradas[1], segundo)):
        if hasattr(valor, "is_output"):
            arbol.links.new(valor, entrada)
        else:
            entrada.default_value = valor
    return next(salida for salida in nodo.outputs if salida.type == "RGBA")


def mascara_de_las_franjas(arbol, x, y, z, normal):
    lateral = operar(arbol, "GREATER_THAN", operar(arbol, "ABSOLUTE", normal, 0.0), 0.75)
    ancho = operar(arbol, "ABSOLUTE", x, 0.0)
    flanco = entre(arbol, ancho, 0.15, 0.3)
    flanco = operar(arbol, "MULTIPLY", flanco, entre(arbol, y, -0.12, 0.26))
    flanco = operar(arbol, "MULTIPLY", flanco, entre(arbol, z, 0.08, 0.2))
    testera = operar(arbol, "GREATER_THAN", ancho, 0.31)
    testera = operar(arbol, "MULTIPLY", testera, entre(arbol, y, -0.5, -0.14))
    costados = operar(arbol, "MULTIPLY", lateral, operar(arbol, "ADD", flanco, testera))
    punta = operar(arbol, "MULTIPLY", entre(arbol, ancho, 0.4, 0.455), entre(arbol, y, -0.2, 0.2))
    return operar(arbol, "MINIMUM", operar(arbol, "ADD", costados, punta), 1.0)


def pintar_las_franjas(cuerpo):
    original = imagen_de(cuerpo)
    material = bpy.data.materials.new("franjas")
    material.use_nodes = True
    arbol = material.node_tree
    arbol.nodes.clear()
    textura = arbol.nodes.new("ShaderNodeTexImage")
    textura.image = original
    geometria = arbol.nodes.new("ShaderNodeNewGeometry")
    lugar = arbol.nodes.new("ShaderNodeSeparateXYZ")
    arbol.links.new(geometria.outputs["Position"], lugar.inputs[0])
    normal = arbol.nodes.new("ShaderNodeSeparateXYZ")
    arbol.links.new(geometria.outputs["Normal"], normal.inputs[0])
    x, y, z = lugar.outputs
    diagonal = operar(arbol, "ADD", operar(arbol, "ADD", y, z), operar(arbol, "ABSOLUTE", x, 0.0))
    tramo = operar(arbol, "FRACT", operar(arbol, "MULTIPLY", diagonal, 13.0), 0.0)
    franja = operar(arbol, "GREATER_THAN", tramo, 0.45)
    pintura = mezclar(arbol, franja, NEGRO, NARANJA)
    claro = mezclar(arbol, 1.0, textura.outputs["Color"], (5.5, 5.5, 5.5, 1.0), "MULTIPLY")
    gastada = mezclar(arbol, 0.55, pintura, mezclar(arbol, 1.0, pintura, claro, "MULTIPLY"))
    mascara = mascara_de_las_franjas(arbol, x, y, z, normal.outputs[0])
    color = mezclar(arbol, operar(arbol, "MULTIPLY", mascara, 0.92), textura.outputs["Color"], gastada)
    emision = arbol.nodes.new("ShaderNodeEmission")
    salida = arbol.nodes.new("ShaderNodeOutputMaterial")
    arbol.links.new(color, emision.inputs["Color"])
    arbol.links.new(emision.outputs[0], salida.inputs["Surface"])
    imagen = crear_imagen("trillador_color")
    hornear_emision(cuerpo, material, imagen)
    montar_material_final(cuerpo, imagen)


def material_liso(nombre, color):
    material = bpy.data.materials.new(nombre)
    material.use_nodes = True
    arbol = material.node_tree
    arbol.nodes.clear()
    emision = arbol.nodes.new("ShaderNodeEmission")
    emision.inputs["Color"].default_value = color
    salida = arbol.nodes.new("ShaderNodeOutputMaterial")
    arbol.links.new(emision.outputs[0], salida.inputs["Surface"])
    return material


def cilindro(radio, abajo, arriba, material):
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=12, radius=radio, depth=arriba - abajo, location=(0, 0, (arriba + abajo) / 2)
    )
    objeto = bpy.context.object
    objeto.data.materials.append(material)
    return objeto


def crear_el_nucleo():
    acero = material_liso("acero", ACERO)
    brasa = material_liso("brasa", BRASA)
    piezas = [
        cilindro(0.056, -0.09, 0.0, brasa),
        cilindro(0.074, -0.1, -0.084, acero),
        cilindro(0.068, -0.052, -0.042, acero),
        cilindro(0.078, -0.004, 0.012, acero),
    ]
    for indice in range(6):
        bpy.ops.mesh.primitive_cube_add(size=1.0, rotation=(0, 0, tau * indice / 6))
        barra = bpy.context.object
        barra.scale = (0.012, 0.016, 0.09)
        direccion = barra.rotation_euler.to_matrix() @ barra.location.__class__((0.064, 0, 0))
        barra.location = (direccion.x, direccion.y, -0.045)
        barra.data.materials.append(acero)
        piezas.append(barra)
    seleccionar_solo(piezas, piezas[0])
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    bpy.ops.object.join()
    nucleo = bpy.context.object
    nucleo.name = "trillador_nucleo"
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=0.02)
    bpy.ops.object.mode_set(mode="OBJECT")
    lado = LADO_DE_LA_TEXTURA_DEL_NUCLEO
    imagen = bpy.data.images.new("nucleo_color", lado, lado, alpha=False)
    for material in nucleo.data.materials:
        nodo = material.node_tree.nodes.new("ShaderNodeTexImage")
        nodo.image = imagen
        material.node_tree.nodes.active = nodo
    seleccionar_solo([nucleo], nucleo)
    bpy.ops.object.bake(type="EMIT", margin=4, margin_type="EXTEND")
    imagen.pack()
    indices = [0] * len(nucleo.data.polygons)
    montar_material_final(nucleo, imagen)
    nucleo.data.polygons.foreach_set("material_index", indices)
    return nucleo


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


def principal():
    entrada, salida = leer_argumentos()
    cuerpo = importar(entrada)
    configurar_cycles()
    rodillo = separar_el_rodillo(cuerpo)
    copia = imagen_de(rodillo).copy()
    copia.scale(LADO_DE_LA_TEXTURA_PEQUENIA, LADO_DE_LA_TEXTURA_PEQUENIA)
    copia.pack()
    montar_material_final(rodillo, copia)
    pintar_las_franjas(cuerpo)
    nucleo = crear_el_nucleo()
    exportar(cuerpo, salida / "trillador.glb")
    exportar(rodillo, salida / "trillador_rodillo.glb")
    exportar(nucleo, salida / "trillador_nucleo.glb")


principal()
