struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
    cielo: vec4<f32>,
    agua: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camara: Camara;

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) mundo: vec3<f32>,
};

const MEDIO_ANCHO: f32 = 1400.0;
const DETRAS: f32 = 30.0;
const DELANTE: f32 = -1150.0;
const PARCELA: vec2<f32> = vec2<f32>(68.0, 96.0);
const AGUA_HONDA: vec3<f32> = vec3<f32>(0.10, 0.31, 0.32);
const AGUA_CON_PLANTONES: vec3<f32> = vec3<f32>(0.22, 0.38, 0.20);
const COLOR_DEL_DESTELLO: vec3<f32> = vec3<f32>(1.0, 0.94, 0.82);
const FUERZA_DEL_DESTELLO: f32 = 0.22;
const REFLEJO_DE_CERCA: f32 = 0.6;
const COBERTURA_DE_CERCA: f32 = 0.5;
const COBERTURA_DE_LEJOS: f32 = 0.72;
const ALCANCE_DE_LAS_ONDAS: f32 = 70.0;

@vertex
fn vertice(@builtin(vertex_index) indice: u32) -> SalidaVertice {
    let derecha = indice == 1u || indice == 4u || indice == 5u;
    let lejos = indice == 2u || indice == 3u || indice == 5u;
    let lado = select(-MEDIO_ANCHO, MEDIO_ANCHO, derecha);
    let fondo = select(DETRAS, DELANTE, lejos);
    var salida: SalidaVertice;
    salida.mundo = vec3<f32>(camara.posicion.x + lado, camara.agua.x, camara.posicion.z + fondo);
    salida.recorte = camara.vista_proyeccion * vec4<f32>(salida.mundo, 1.0);
    return salida;
}

fn azar_de(celda: vec2<f32>) -> f32 {
    let mezcla = fract(celda * vec2<f32>(0.1031, 0.1130));
    let suma = mezcla.x + mezcla.y * 37.17 + dot(mezcla, mezcla.yx + 33.33);
    return fract(suma * (suma + 19.19));
}

fn ruido(punto: vec2<f32>) -> f32 {
    let celda = floor(punto);
    let local = fract(punto);
    let suave = local * local * (3.0 - 2.0 * local);
    let abajo = mix(azar_de(celda), azar_de(celda + vec2<f32>(1.0, 0.0)), suave.x);
    let arriba = mix(azar_de(celda + vec2<f32>(0.0, 1.0)), azar_de(celda + vec2<f32>(1.0, 1.0)), suave.x);
    return mix(abajo, arriba, suave.y);
}

fn ondas(punto: vec2<f32>, tiempo: f32) -> vec2<f32> {
    let anchas = vec2<f32>(punto.x * 0.16 + tiempo * 0.35, punto.y * 0.035);
    let finas = vec2<f32>(punto.x * 0.55 - tiempo * 0.5, punto.y * 0.07 + tiempo * 0.2);
    return vec2<f32>(ruido(anchas) - 0.5, ruido(finas) - 0.5);
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let tiempo = camara.agua.y;
    let punto = vec2<f32>(entrada.mundo.x, entrada.mundo.z - camara.agua.z);
    let distancia = distance(entrada.mundo, camara.posicion.xyz);
    let cercania = ALCANCE_DE_LAS_ONDAS / (ALCANCE_DE_LAS_ONDAS + distancia);
    let onda = ondas(punto, tiempo);
    let pantalla = pantalla_de(entrada.recorte.xy);
    let horizonte = ALTURA_DEL_HORIZONTE - camara.cielo.y;
    let volteada = vec2<f32>(
        pantalla.x + (onda.x + onda.y) * 0.22 * cercania,
        2.0 * horizonte - pantalla.y + (onda.x * 0.34 + onda.y * 0.2) * cercania,
    );
    let reflejo = color_del_cielo(volteada);
    let parcela = azar_de(floor(punto / PARCELA + vec2<f32>(0.5, 0.0)));
    let fondo = mix(AGUA_HONDA, AGUA_CON_PLANTONES, smoothstep(0.35, 0.9, parcela));
    let hacia_camara = normalize(camara.posicion.xyz - entrada.mundo);
    let rasante = pow(1.0 - clamp(hacia_camara.y, 0.0, 1.0), 2.5);
    var color = mix(fondo, reflejo, mix(REFLEJO_DE_CERCA, 1.0, rasante));
    let hebra = ruido(vec2<f32>(punto.x * 0.42 + onda.x * 2.0, punto.y * 0.045 + tiempo * 0.15));
    color = color + COLOR_DEL_DESTELLO * smoothstep(0.8, 0.93, hebra) * FUERZA_DEL_DESTELLO * cercania;
    let lejania = mezcla_de_niebla(distancia);
    let cielo = color_del_cielo(vec2<f32>(pantalla.x, max(pantalla.y, horizonte)));
    let cobertura = mix(mix(COBERTURA_DE_CERCA, COBERTURA_DE_LEJOS, rasante), 1.0, lejania);
    return vec4<f32>(mix(color, cielo, lejania), cobertura);
}
