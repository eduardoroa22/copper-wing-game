@group(0) @binding(0) var imagen: texture_2d<f32>;
@group(0) @binding(1) var muestreador: sampler;

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) coordenada: vec2<f32>,
};

@vertex
fn vertice(@builtin(vertex_index) indice: u32) -> SalidaVertice {
    let horizontal = f32((indice << 1u) & 2u);
    let vertical = f32(indice & 2u);
    var salida: SalidaVertice;
    salida.coordenada = vec2<f32>(horizontal, 1.0 - vertical);
    salida.recorte = vec4<f32>(horizontal * 2.0 - 1.0, vertical * 2.0 - 1.0, 0.0, 1.0);
    return salida;
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSample(imagen, muestreador, entrada.coordenada).rgb, 1.0);
}
