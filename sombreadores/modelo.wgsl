struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
    cielo: vec4<f32>,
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
    @location(7) borde: vec4<f32>,
    @location(8) destello: vec4<f32>,
};

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) coordenada: vec2<f32>,
    @location(2) mundo: vec3<f32>,
    @location(3) @interpolate(flat) borde: vec4<f32>,
    @location(4) @interpolate(flat) destello: vec4<f32>,
};

const LUZ_AMBIENTE: f32 = 0.72;
const LUZ_DIRECTA: f32 = 0.45;
const BRILLO_LUMINOSO: f32 = 1.7;
const AGUDEZA_DEL_BORDE: f32 = 2.6;
const BORDE_DEL_DESTELLO: f32 = 0.6;
const APAGON_DE_TORMENTA: f32 = 0.6;
const TINTE_DE_TORMENTA: vec3<f32> = vec3<f32>(0.62, 0.66, 0.78);
const ALCANCE_DEL_BANCO_DE_NIEBLA: f32 = 140.0;
const INICIO_DE_LA_NIEBLA: f32 = 50.0;
const CURVA_DE_LA_NIEBLA: f32 = 1.6;
const PESO_DE_LA_CURVA: f32 = 0.92;
const INICIO_DEL_FUNDIDO: f32 = 1.15;
const FIN_DEL_FUNDIDO: f32 = 1.28;
const LUZ_AMBIENTE_INTERIOR: f32 = 0.46;
const TINTE_INTERIOR: vec3<f32> = vec3<f32>(0.86, 0.8, 0.8);
const INICIO_DE_LA_NIEBLA_INTERIOR: f32 = 20.0;

@vertex
fn vertice(entrada: EntradaVertice) -> SalidaVertice {
    return colocar(entrada);
}

fn colocar(entrada: EntradaVertice) -> SalidaVertice {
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
    salida.borde = entrada.borde;
    salida.destello = entrada.destello;
    return salida;
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let muestra = textureSample(textura_color, muestreador, entrada.coordenada);
    let color = muestra.rgb;
    let normal = normalize(entrada.normal);
    let difusa = max(dot(normal, normalize(camara.luz.xyz)), 0.0);
    let hacia_camara = normalize(camara.posicion.xyz - entrada.mundo);
    let rasante = 1.0 - clamp(dot(normal, hacia_camara), 0.0, 1.0);
    let silueta = pow(rasante, AGUDEZA_DEL_BORDE);
    let tormenta = camara.pantalla.z;
    let luz_directa = LUZ_DIRECTA * (1.0 - APAGON_DE_TORMENTA * tormenta);
    let interior = clamp(camara.luz.w, 0.0, 1.0);
    let ambiente = mix(LUZ_AMBIENTE, LUZ_AMBIENTE_INTERIOR, interior);
    let tinte = mix(vec3<f32>(1.0), TINTE_INTERIOR, interior);
    let con_borde = color * tinte * (ambiente + luz_directa * difusa)
        + entrada.borde.rgb * entrada.borde.a * silueta;
    let fuerza_del_destello = entrada.destello.a * (1.0 - BORDE_DEL_DESTELLO + BORDE_DEL_DESTELLO * silueta);
    let iluminado = mix(con_borde, entrada.destello.rgb, clamp(fuerza_del_destello, 0.0, 1.0))
        * mix(vec3<f32>(1.0), TINTE_DE_TORMENTA, tormenta);
    let distancia = distance(entrada.mundo, camara.posicion.xyz);
    let cielo = color_del_cielo(pantalla_de(entrada.recorte.xy));
    let con_niebla = mix(iluminado, cielo, mezcla_de_niebla(distancia));
    return vec4<f32>(mix(color * BRILLO_LUMINOSO, con_niebla, muestra.a), 1.0 - muestra.a);
}

fn pantalla_de(pixel: vec2<f32>) -> vec2<f32> {
    let tamanio = max(camara.pantalla.xy, vec2<f32>(1.0));
    return vec2<f32>(pixel.x / tamanio.x * 2.0 - 1.0, 1.0 - pixel.y / tamanio.y * 2.0);
}

fn mezcla_de_niebla(distancia: f32) -> f32 {
    let alcance = mix(camara.niebla.w, ALCANCE_DEL_BANCO_DE_NIEBLA, camara.pantalla.w);
    let inicio = mix(INICIO_DE_LA_NIEBLA, INICIO_DE_LA_NIEBLA_INTERIOR, clamp(camara.luz.w, 0.0, 1.0));
    let avance = clamp((distancia - inicio) / max(alcance - inicio, 1.0), 0.0, 1.0);
    let curva = pow(avance, CURVA_DE_LA_NIEBLA);
    let cola = smoothstep(INICIO_DEL_FUNDIDO * alcance, FIN_DEL_FUNDIDO * alcance, distancia);
    return min(PESO_DE_LA_CURVA * curva + (1.0 - PESO_DE_LA_CURVA) * cola, 1.0);
}
