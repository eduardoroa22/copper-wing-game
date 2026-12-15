struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
    cielo: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camara: Camara;

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) pantalla: vec2<f32>,
};

@vertex
fn vertice(@builtin(vertex_index) indice: u32) -> SalidaVertice {
    let horizontal = f32((indice << 1u) & 2u);
    let vertical = f32(indice & 2u);
    var salida: SalidaVertice;
    salida.pantalla = vec2<f32>(horizontal * 2.0 - 1.0, vertical * 2.0 - 1.0);
    salida.recorte = vec4<f32>(salida.pantalla, 1.0, 1.0);
    return salida;
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    return vec4<f32>(color_del_cielo(entrada.pantalla), 1.0);
}
