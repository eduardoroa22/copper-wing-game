struct Interfaz {
    bordes: vec4<f32>,
    estado: vec4<f32>,
    secundaria: vec4<f32>,
    marcadores: vec4<f32>,
    velo: vec4<f32>,
    reservas: vec4<f32>,
    retrato: vec4<f32>,
    caja: vec4<f32>,
    placa: vec4<f32>,
    animo: vec4<f32>,
    panel: vec4<f32>,
    resaltado: vec4<f32>,
    mira_puntos: vec4<f32>,
    mira_estado: vec4<f32>,
    efectos: vec4<f32>,
    secuestro: vec4<f32>,
    incursion: vec4<f32>,
    radio: vec4<f32>,
    retaguardia: vec4<f32>,
    radar: vec4<f32>,
    radar_cerco: vec4<f32>,
    radar_senial: vec4<f32>,
    radar_contactos: array<vec4<f32>, 24>,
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
const COLOR_DE_CALOR: vec3<f32> = vec3<f32>(1.0, 0.62, 0.12);
const COLOR_DE_DERRAPE: vec3<f32> = vec3<f32>(0.92, 0.48, 0.22);
const COLOR_DE_BOMBAS: vec3<f32> = vec3<f32>(1.0, 0.82, 0.22);
const COLOR_HUESO: vec3<f32> = vec3<f32>(0.93, 0.90, 0.78);
const COLOR_DE_COBRE: vec3<f32> = vec3<f32>(0.78, 0.45, 0.22);
const COLOR_DE_CABINA: vec4<f32> = vec4<f32>(0.025, 0.06, 0.07, 0.72);
const COLOR_DE_CONTORNO: vec3<f32> = vec3<f32>(0.005, 0.015, 0.02);
const INICIO_DEL_BORDE: f32 = 0.45;

@vertex
fn vertice(@builtin(vertex_index) indice: u32) -> SalidaVertice {
    let horizontal = f32((indice << 1u) & 2u);
    let vertical = f32(indice & 2u);
    var salida: SalidaVertice;
    salida.pantalla = vec2<f32>(horizontal * 2.0 - 1.0, vertical * 2.0 - 1.0);
    salida.recorte = vec4<f32>(salida.pantalla, 0.0, 1.0);
    return salida;
}

fn aspecto() -> f32 {
    return max(interfaz.marcadores.z, 0.01);
}

fn escala() -> f32 {
    return max(interfaz.secundaria.w, 0.01);
}

fn local_de(plano: vec2<f32>, ancla: vec2<f32>) -> vec2<f32> {
    return (plano - vec2<f32>(ancla.x * aspecto(), ancla.y)) / escala();
}

fn cobertura(distancia: f32, pixel: f32) -> f32 {
    return clamp(0.5 - distancia / pixel, 0.0, 1.0);
}

fn encimar(abajo: vec4<f32>, arriba: vec4<f32>) -> vec4<f32> {
    let opacidad = arriba.a + abajo.a * (1.0 - arriba.a);
    let color = arriba.rgb * arriba.a + abajo.rgb * abajo.a * (1.0 - arriba.a);
    return vec4<f32>(color / max(opacidad, 0.0001), opacidad);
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

fn color_de_los_indicadores(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    var capa = color_del_tablero(plano, pixel);
    capa = encimar(capa, color_del_marcador(plano, pixel));
    capa = encimar(capa, color_del_jefe(plano, pixel));
    capa = encimar(capa, color_del_radar(plano, pixel));
    capa = encimar(capa, color_de_la_prioridad(plano, pixel));
    return vec4<f32>(capa.rgb, capa.a * (1.0 - interfaz.secundaria.z));
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let pixel = max(fwidth(entrada.pantalla.y), 0.0001);
    let plano = vec2<f32>(entrada.pantalla.x * aspecto(), entrada.pantalla.y);
    let aviso = vec4<f32>(COLOR_DE_PELIGRO, opacidad_de_peligro(entrada.pantalla));
    var capa = encimar(interfaz.velo, aviso);
    capa = encimar(capa, color_de_los_efectos(entrada.pantalla, plano, pixel));
    capa = encimar(capa, color_del_panel(plano, pixel));
    capa = encimar(capa, color_de_la_transmision(plano, pixel));
    capa = encimar(capa, color_de_los_indicadores(plano, pixel));
    capa = encimar(capa, color_de_la_mira(plano, pixel));
    capa = encimar(capa, color_del_secuestro(entrada.pantalla, plano, pixel));
    let en_franja = step(1.0 - interfaz.estado.w, abs(entrada.pantalla.y));
    return encimar(capa, vec4<f32>(0.0, 0.0, 0.0, en_franja));
}
