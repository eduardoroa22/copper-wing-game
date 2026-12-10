struct Interfaz {
    bordes: vec4<f32>,
    estado: vec4<f32>,
    secundaria: vec4<f32>,
};

@group(0) @binding(0) var<uniform> interfaz: Interfaz;

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) pantalla: vec2<f32>,
};

const COLOR_DE_PELIGRO: vec3<f32> = vec3<f32>(1.0, 0.05, 0.02);
const COLOR_DE_CASCO: vec3<f32> = vec3<f32>(0.10, 0.85, 0.75);
const COLOR_DE_CASCO_BAJO: vec3<f32> = vec3<f32>(1.0, 0.25, 0.05);
const COLOR_VACIO: vec3<f32> = vec3<f32>(0.02, 0.05, 0.06);
const INICIO_DEL_BORDE: f32 = 0.45;
const BARRA_IZQUIERDA: f32 = -0.95;
const BARRA_DERECHA: f32 = -0.55;
const BARRA_ABAJO: f32 = -0.93;
const BARRA_ARRIBA: f32 = -0.88;
const HUECO_ENTRE_SEGMENTOS: f32 = 0.12;
const CALOR_ABAJO: f32 = -0.865;
const CALOR_ARRIBA: f32 = -0.845;
const COLOR_DE_CALOR: vec3<f32> = vec3<f32>(1.0, 0.62, 0.12);

@vertex
fn vertice(@builtin(vertex_index) indice: u32) -> SalidaVertice {
    let horizontal = f32((indice << 1u) & 2u);
    let vertical = f32(indice & 2u);
    var salida: SalidaVertice;
    salida.pantalla = vec2<f32>(horizontal * 2.0 - 1.0, vertical * 2.0 - 1.0);
    salida.recorte = vec4<f32>(salida.pantalla, 0.0, 1.0);
    return salida;
}

fn cercania_al_borde(coordenada: f32) -> f32 {
    let avance = smoothstep(INICIO_DEL_BORDE, 1.0, coordenada);
    return avance * avance;
}

fn opacidad_de_peligro(punto: vec2<f32>) -> f32 {
    let izquierda = interfaz.bordes.x * cercania_al_borde(-punto.x);
    let derecha = interfaz.bordes.y * cercania_al_borde(punto.x);
    let arriba = interfaz.bordes.z * cercania_al_borde(punto.y);
    let abajo = interfaz.bordes.w * cercania_al_borde(-punto.y);
    let bordes = max(max(izquierda, derecha), max(arriba, abajo));
    let destello = interfaz.estado.x * (0.18 + 0.5 * clamp(dot(punto, punto) * 0.6, 0.0, 1.0));
    return clamp(max(bordes * 0.85, destello), 0.0, 1.0);
}

fn color_de_barra(punto: vec2<f32>) -> vec4<f32> {
    let dentro = punto.x >= BARRA_IZQUIERDA && punto.x <= BARRA_DERECHA
        && punto.y >= BARRA_ABAJO && punto.y <= BARRA_ARRIBA;
    if (!dentro) {
        return vec4<f32>(0.0);
    }
    let segmentos = max(interfaz.estado.z, 1.0);
    let recorrido = (punto.x - BARRA_IZQUIERDA) / (BARRA_DERECHA - BARRA_IZQUIERDA) * segmentos;
    if (fract(recorrido) > 1.0 - HUECO_ENTRE_SEGMENTOS) {
        return vec4<f32>(0.0);
    }
    let lleno = (floor(recorrido) + 0.5) / segmentos <= interfaz.estado.y;
    if (!lleno) {
        return vec4<f32>(COLOR_VACIO, 0.45);
    }
    let color = mix(COLOR_DE_CASCO_BAJO, COLOR_DE_CASCO, step(0.45, interfaz.estado.y));
    return vec4<f32>(color, 0.95);
}

fn color_de_calor(punto: vec2<f32>) -> vec4<f32> {
    let dentro = punto.x >= BARRA_IZQUIERDA && punto.x <= BARRA_DERECHA
        && punto.y >= CALOR_ABAJO && punto.y <= CALOR_ARRIBA;
    if (!dentro) {
        return vec4<f32>(0.0);
    }
    let recorrido = (punto.x - BARRA_IZQUIERDA) / (BARRA_DERECHA - BARRA_IZQUIERDA);
    if (recorrido > interfaz.secundaria.x) {
        return vec4<f32>(COLOR_VACIO, 0.45);
    }
    return vec4<f32>(mix(COLOR_DE_CALOR, COLOR_DE_PELIGRO, interfaz.secundaria.y), 0.95);
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let casco = color_de_barra(entrada.pantalla);
    let calor = color_de_calor(entrada.pantalla);
    let barra = mix(casco, calor, step(0.001, calor.a));
    let peligro = opacidad_de_peligro(entrada.pantalla);
    let color = mix(COLOR_DE_PELIGRO, barra.rgb, step(0.001, barra.a));
    return vec4<f32>(color, max(peligro, barra.a));
}
