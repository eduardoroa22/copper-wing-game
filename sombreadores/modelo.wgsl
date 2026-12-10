struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camara: Camara;
@group(1) @binding(0) var textura_color: texture_2d<f32>;
@group(1) @binding(1) var muestreador: sampler;

struct EntradaVertice {
    @location(0) posicion: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) coordenada: vec2<f32>,
    @location(3) columna_a: vec4<f32>,
    @location(4) columna_b: vec4<f32>,
    @location(5) columna_c: vec4<f32>,
    @location(6) columna_d: vec4<f32>,
};

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) coordenada: vec2<f32>,
    @location(2) mundo: vec3<f32>,
};

const LUZ_AMBIENTE: f32 = 0.72;
const LUZ_DIRECTA: f32 = 0.45;
const BRILLO_LUMINOSO: f32 = 1.7;

@vertex
fn vertice(entrada: EntradaVertice) -> SalidaVertice {
    let transformacion = mat4x4<f32>(
        entrada.columna_a,
        entrada.columna_b,
        entrada.columna_c,
        entrada.columna_d,
    );
    let mundo = transformacion * vec4<f32>(entrada.posicion, 1.0);
    var salida: SalidaVertice;
    salida.recorte = camara.vista_proyeccion * mundo;
    salida.normal = (transformacion * vec4<f32>(entrada.normal, 0.0)).xyz;
    salida.coordenada = entrada.coordenada;
    salida.mundo = mundo.xyz;
    return salida;
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let muestra = textureSample(textura_color, muestreador, entrada.coordenada);
    let color = muestra.rgb;
    let normal = normalize(entrada.normal);
    let difusa = max(dot(normal, normalize(camara.luz.xyz)), 0.0);
    let iluminado = color * (LUZ_AMBIENTE + LUZ_DIRECTA * difusa);
    let distancia = distance(entrada.mundo, camara.posicion.xyz);
    let lejania = clamp(distancia / camara.niebla.w, 0.0, 1.0);
    let mezcla = lejania * lejania;
    let con_niebla = mix(iluminado, camara.niebla.rgb, mezcla);
    return vec4<f32>(mix(color * BRILLO_LUMINOSO, con_niebla, muestra.a), 1.0);
}
