struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camara: Camara;

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) pantalla: vec2<f32>,
};

const ALTURA_DEL_HORIZONTE: f32 = 0.08;
const COLOR_CENIT: vec3<f32> = vec3<f32>(0.02, 0.17, 0.21);
const COLOR_VERDE_AGUA: vec3<f32> = vec3<f32>(0.12, 0.45, 0.42);
const COLOR_ABISMO: vec3<f32> = vec3<f32>(0.03, 0.10, 0.13);
const COLOR_SOL: vec3<f32> = vec3<f32>(1.0, 0.82, 0.50);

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
    let altura = entrada.pantalla.y - ALTURA_DEL_HORIZONTE;
    let subida = smoothstep(0.0, 0.55, altura);
    let cumbre = smoothstep(0.45, 1.0, altura);
    let bajada = smoothstep(0.0, 0.9, -altura);
    var color = mix(camara.niebla.rgb, COLOR_VERDE_AGUA, subida);
    color = mix(color, COLOR_CENIT, cumbre);
    color = mix(color, COLOR_ABISMO, bajada);
    let aspecto = camara.pantalla.x / camara.pantalla.y;
    let hacia_el_sol = vec2<f32>(entrada.pantalla.x * aspecto, altura * 1.6);
    let resplandor = exp(-dot(hacia_el_sol, hacia_el_sol) * 2.2);
    color = color + COLOR_SOL * resplandor * 0.38;
    return vec4<f32>(color, 1.0);
}
