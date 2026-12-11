const HUESOS_MAXIMOS: u32 = 96u;

struct Paleta {
    huesos: array<mat4x4<f32>, HUESOS_MAXIMOS>,
};

@group(2) @binding(0) var<uniform> paleta: Paleta;

struct Atadura {
    @location(9) huesos: vec4<u32>,
    @location(10) pesos: vec4<f32>,
};

@vertex
fn vertice_animado(entrada: EntradaVertice, atadura: Atadura) -> SalidaVertice {
    let total = max(dot(atadura.pesos, vec4<f32>(1.0)), 0.0001);
    let pesos = atadura.pesos / total;
    let piel = paleta.huesos[atadura.huesos.x] * pesos.x
        + paleta.huesos[atadura.huesos.y] * pesos.y
        + paleta.huesos[atadura.huesos.z] * pesos.z
        + paleta.huesos[atadura.huesos.w] * pesos.w;
    var movida = entrada;
    movida.posicion = (piel * vec4<f32>(entrada.posicion, 1.0)).xyz;
    movida.normal = (piel * vec4<f32>(entrada.normal, 0.0)).xyz;
    return colocar(movida);
}
