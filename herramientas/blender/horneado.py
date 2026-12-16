import bpy
from mathutils import Vector

LADO_DE_TEXTURA = 2048
MARGEN_DE_HORNEADO = 48
SEPARACION_ENTRE_ISLAS = 0.0015
DISTANCIA_DE_SOLDADURA = 0.00002
PROPORCION_DE_EXTRUSION = 0.012
PROPORCION_DE_DISTANCIA_DE_RAYO = 0.05


def configurar_cycles():
    escena = bpy.context.scene
    escena.render.engine = "CYCLES"
    escena.cycles.samples = 1
    preferencias = bpy.context.preferences.addons["cycles"].preferences
    for tipo in ("OPTIX", "CUDA", "NONE"):
        try:
            preferencias.compute_device_type = tipo
            break
        except TypeError:
            continue
    preferencias.get_devices()
    for dispositivo in preferencias.devices:
        dispositivo.use = True
    escena.cycles.device = "GPU" if preferencias.compute_device_type != "NONE" else "CPU"


def seleccionar_solo(objetos, activo):
    bpy.ops.object.select_all(action="DESELECT")
    for objeto in objetos:
        objeto.select_set(True)
    bpy.context.view_layer.objects.active = activo


def unir_mallas(mallas):
    if len(mallas) == 1:
        return mallas[0]
    seleccionar_solo(mallas, mallas[0])
    bpy.ops.object.join()
    return bpy.context.view_layer.objects.active


def medir_radio(objeto):
    puntos = [objeto.matrix_world @ Vector(esquina) for esquina in objeto.bound_box]
    minimo = Vector(tuple(min(punto[eje] for punto in puntos) for eje in range(3)))
    maximo = Vector(tuple(max(punto[eje] for punto in puntos) for eje in range(3)))
    return (maximo - minimo).length / 2


def soldar_costuras(objeto):
    seleccionar_solo([objeto], objeto)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.remove_doubles(threshold=DISTANCIA_DE_SOLDADURA)
    bpy.ops.object.mode_set(mode="OBJECT")


def crear_copia_reducida(alto, proporcion):
    bajo = alto.copy()
    bajo.data = alto.data.copy()
    bajo.name = f"{alto.name}_bajo"
    bpy.context.collection.objects.link(bajo)
    soldar_costuras(bajo)
    modificador = bajo.modifiers.new(name="reducir", type="DECIMATE")
    modificador.decimate_type = "COLLAPSE"
    modificador.ratio = proporcion
    modificador.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier=modificador.name)
    return bajo


def desplegar_uv(objeto):
    while objeto.data.uv_layers:
        objeto.data.uv_layers.remove(objeto.data.uv_layers[0])
    objeto.data.uv_layers.new(name="UVMap")
    seleccionar_solo([objeto], objeto)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=SEPARACION_ENTRE_ISLAS)
    bpy.ops.object.mode_set(mode="OBJECT")


def crear_imagen(nombre):
    return bpy.data.images.new(nombre, LADO_DE_TEXTURA, LADO_DE_TEXTURA, alpha=False)


def crear_material_de_horneado(objeto, imagen):
    material = bpy.data.materials.new(f"{objeto.name}_horneado")
    material.use_nodes = True
    nodo = material.node_tree.nodes.new("ShaderNodeTexImage")
    nodo.image = imagen
    material.node_tree.nodes.active = nodo
    objeto.data.materials.clear()
    objeto.data.materials.append(material)
    return material, nodo


def anular_metal(objeto):
    for material in objeto.data.materials:
        if not material or not material.use_nodes:
            continue
        for nodo in material.node_tree.nodes:
            if nodo.type != "BSDF_PRINCIPLED":
                continue
            entrada = nodo.inputs["Metallic"]
            for enlace in list(entrada.links):
                material.node_tree.links.remove(enlace)
            entrada.default_value = 0.0


def hornear(alto, bajo, imagen, radio):
    material, nodo = crear_material_de_horneado(bajo, imagen)
    seleccionar_solo([alto, bajo], bajo)
    bpy.ops.object.bake(
        type="DIFFUSE",
        use_selected_to_active=True,
        cage_extrusion=radio * PROPORCION_DE_EXTRUSION,
        max_ray_distance=radio * PROPORCION_DE_DISTANCIA_DE_RAYO,
        margin=MARGEN_DE_HORNEADO,
        margin_type="EXTEND",
        pass_filter={"COLOR"},
    )
    imagen.pack()
    bpy.data.materials.remove(material)


def montar_material_final(objeto, imagen_color):
    material = bpy.data.materials.new(f"{objeto.name}_final")
    material.use_nodes = True
    nodos = material.node_tree.nodes
    enlaces = material.node_tree.links
    principal = next(nodo for nodo in nodos if nodo.type == "BSDF_PRINCIPLED")
    principal.inputs["Roughness"].default_value = 0.7
    color = nodos.new("ShaderNodeTexImage")
    color.image = imagen_color
    enlaces.new(color.outputs["Color"], principal.inputs["Base Color"])
    objeto.data.materials.clear()
    objeto.data.materials.append(material)


def hornear_version_ligera(mallas, triangulos_objetivo, contar_triangulos):
    configurar_cycles()
    alto = unir_mallas(mallas)
    bajo = crear_copia_reducida(alto, triangulos_objetivo / max(1, contar_triangulos(alto)))
    desplegar_uv(bajo)
    anular_metal(alto)
    radio = medir_radio(alto)
    imagen_color = crear_imagen(f"{alto.name}_color")
    hornear(alto, bajo, imagen_color, radio)
    montar_material_final(bajo, imagen_color)
    bpy.data.objects.remove(alto, do_unlink=True)
    return bajo
