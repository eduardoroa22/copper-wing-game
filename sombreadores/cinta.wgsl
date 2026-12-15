struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camara: Camara;

struct EntradaVertice {
    @location(0) posicion_y_lado: vec4<f32>,
    @location(1) tangente_y_ancho: vec4<f32>,
    @location(2) color: vec4<f32>,
};

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) lado: f32,
    @location(1) color: vec4<f32>,
};

const LARGO_MINIMO: f32 = 0.0001;
const ARRIBA: vec3<f32> = vec3<f32>(0.0, 1.0, 0.0);

@vertex
fn vertice(entrada: EntradaVertice) -> SalidaVertice {
    let posicion = entrada.posicion_y_lado.xyz;
    let lado = entrada.posicion_y_lado.w;
    let tangente = entrada.tangente_y_ancho.xyz;
    let hacia_camara = camara.posicion.xyz - posicion;
    var costado = cross(tangente, hacia_camara);
    if (length(costado) < LARGO_MINIMO) {
        costado = cross(tangente, ARRIBA);
    }
    let mundo = posicion + normalize(costado) * lado * entrada.tangente_y_ancho.w * 0.5;
    let lejania = clamp(length(hacia_camara) / max(camara.niebla.w, LARGO_MINIMO), 0.0, 1.0);
    var salida: SalidaVertice;
    salida.recorte = camara.vista_proyeccion * vec4<f32>(mundo, 1.0);
    salida.lado = lado;
    salida.color = entrada.color * (1.0 - lejania * lejania);
    return salida;
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let borde = 1.0 - smoothstep(0.35, 1.0, abs(entrada.lado));
    return entrada.color * borde;
}
