const MEDIO_PANEL_DEL_SECUESTRO: vec2<f32> = vec2<f32>(1.10, 0.36);
const CHAFLAN_DEL_SECUESTRO: f32 = 0.034;
const FRANJA_DEL_SECUESTRO: f32 = 0.0185;
const CABECERA_DEL_SECUESTRO: f32 = 0.063;
const PERIODO_DE_PELIGRO: f32 = 0.0222;
const RAPIDEZ_DE_PELIGRO: f32 = 0.074;
const ROJO_DEL_SECUESTRO: vec3<f32> = vec3<f32>(1.0, 0.16, 0.10);
const FONDO_DEL_SECUESTRO: vec3<f32> = vec3<f32>(0.02, 0.01, 0.01);
const BANDA_DEL_SECUESTRO: vec3<f32> = vec3<f32>(0.55, 0.06, 0.04);
const NARANJA_DE_PELIGRO: vec3<f32> = vec3<f32>(0.95, 0.45, 0.08);
const NEGRO_DE_PELIGRO: vec3<f32> = vec3<f32>(0.03, 0.03, 0.03);
const HUESO_DEL_SECUESTRO: vec3<f32> = vec3<f32>(0.93, 0.90, 0.78);
const CENTRO_DEL_SELLO: vec2<f32> = vec2<f32>(0.78, -0.03);
const DIENTES_DEL_SELLO: f32 = 12.0;
const VUELTA_COMPLETA: f32 = 6.2831853;
const ALTURA_COMPACTA: f32 = 0.58;
const ESCALA_COMPACTA: f32 = 0.62;
const SOMBRA_COMPACTA: f32 = 0.25;
const PIE_DE_LA_SOMBRA_COMPACTA: vec2<f32> = vec2<f32>(0.18, 0.5);
const PIE_DE_LA_INTERFERENCIA_COMPACTA: vec2<f32> = vec2<f32>(0.2, 0.36);

fn ruido_del_secuestro(punto: vec2<f32>) -> f32 {
    return fract(sin(dot(punto, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

fn distancia_al_panel_del_secuestro(punto: vec2<f32>) -> f32 {
    let medio = MEDIO_PANEL_DEL_SECUESTRO;
    let exceso = abs(punto) - medio;
    let caja = length(max(exceso, vec2<f32>(0.0))) + min(max(exceso.x, exceso.y), 0.0);
    let chaflan = (abs(punto.x) + abs(punto.y) - (medio.x + medio.y - CHAFLAN_DEL_SECUESTRO)) * 0.70710678;
    return max(caja, chaflan);
}

fn avance_del_trazo_del_secuestro(punto: vec2<f32>) -> f32 {
    let hasta_el_borde = (MEDIO_PANEL_DEL_SECUESTRO - abs(punto)) / MEDIO_PANEL_DEL_SECUESTRO;
    return max(hasta_el_borde.x, hasta_el_borde.y);
}

fn en_franja_del_secuestro(coordenada: f32, desde: f32, hasta: f32, pixel: f32) -> f32 {
    return cobertura(max(coordenada - hasta, desde - coordenada), pixel);
}

fn rayas_de_peligro(punto: vec2<f32>, tiempo: f32, pixel: f32) -> vec3<f32> {
    let fase = fract((punto.x + punto.y + tiempo * RAPIDEZ_DE_PELIGRO) / PERIODO_DE_PELIGRO);
    let triangulo = abs(fase - 0.5) * 2.0;
    let naranja = clamp((triangulo - 0.5) * PERIODO_DE_PELIGRO / (pixel * 1.4) + 0.5, 0.0, 1.0);
    return mix(NEGRO_DE_PELIGRO, NARANJA_DE_PELIGRO, naranja);
}

fn sello_del_secuestro(punto: vec2<f32>, tiempo: f32, pixel: f32) -> f32 {
    let desde_el_centro = punto - CENTRO_DEL_SELLO;
    let radio = length(desde_el_centro);
    let angulo = atan2(desde_el_centro.y, desde_el_centro.x) / VUELTA_COMPLETA + tiempo * 0.03;
    let diente = fract(angulo * DIENTES_DEL_SELLO);
    let afuera = 0.165 + 0.04 * diente;
    let corona = cobertura(max(radio - afuera, 0.125 - radio), pixel);
    let anillo = cobertura(abs(radio - 0.085) - 0.012, pixel);
    let eje = cobertura(radio - 0.035, pixel);
    return max(max(corona, anillo), eje);
}

fn barras_de_senial(punto: vec2<f32>, pixel: f32) -> f32 {
    let techo = MEDIO_PANEL_DEL_SECUESTRO.y - FRANJA_DEL_SECUESTRO;
    let suelo = techo - CABECERA_DEL_SECUESTRO + 0.016;
    var total = 0.0;
    for (var barra = 0; barra < 4; barra = barra + 1) {
        let izquierda = 0.93 + f32(barra) * 0.022;
        let alto = 0.010 + f32(barra) * 0.008;
        let horizontal = en_franja_del_secuestro(punto.x, izquierda, izquierda + 0.012, pixel);
        let vertical = en_franja_del_secuestro(punto.y, suelo, suelo + alto, pixel);
        total = max(total, horizontal * vertical);
    }
    return total;
}

fn panel_del_secuestro(punto: vec2<f32>, pantalla: vec2<f32>, tiempo: f32, pixel: f32, pixel_de_pantalla: f32) -> vec4<f32> {
    let medio = MEDIO_PANEL_DEL_SECUESTRO;
    let trazo = clamp((tiempo - 0.15) / 0.25, 0.0, 1.0);
    let relleno = clamp((tiempo - 0.15) / 0.35, 0.0, 1.0);
    let distancia = distancia_al_panel_del_secuestro(punto);
    let dentro = cobertura(distancia, pixel) * relleno;
    let techo = medio.y - FRANJA_DEL_SECUESTRO;
    var color = FONDO_DEL_SECUESTRO;
    color = mix(color, BANDA_DEL_SECUESTRO, 0.3 * sello_del_secuestro(punto, tiempo, pixel));
    color = mix(color, BANDA_DEL_SECUESTRO, en_franja_del_secuestro(punto.y, techo - CABECERA_DEL_SECUESTRO, techo, pixel));
    color = mix(color, HUESO_DEL_SECUESTRO, barras_de_senial(punto, pixel));
    let en_rayas = en_franja_del_secuestro(abs(punto.y), medio.y - FRANJA_DEL_SECUESTRO, medio.y + pixel, pixel);
    color = mix(color, rayas_de_peligro(punto, tiempo, pixel), en_rayas);
    let fila = fract(pantalla.y / pixel_de_pantalla / 3.0);
    color = color * (1.0 - 0.10 * step(fila, 0.34));
    let altura_del_barrido = medio.y + 0.08 - fract(tiempo * 0.25) * (2.0 * medio.y + 0.16);
    let barrido = cobertura(abs(punto.y - altura_del_barrido) - 40.0 * pixel, pixel);
    color = color + vec3<f32>(0.035, 0.012, 0.01) * barrido;
    let interior = cobertura(abs(distancia + 6.0 * pixel) - 0.5 * pixel, pixel) * 0.35;
    color = mix(color, ROJO_DEL_SECUESTRO, interior);
    var capa = vec4<f32>(color, 0.92 * dentro);
    let dibujado = step(avance_del_trazo_del_secuestro(punto), trazo);
    let borde = cobertura(abs(distancia) - pixel, pixel) * dibujado;
    let halo = 0.3 * exp(-max(distancia, 0.0) / (10.0 * pixel)) * (1.0 - dentro) * trazo;
    capa = encimar(vec4<f32>(ROJO_DEL_SECUESTRO, halo), capa);
    return encimar(capa, vec4<f32>(ROJO_DEL_SECUESTRO, borde));
}

fn nieve_de_interferencia(pantalla: vec2<f32>, tiempo: f32, fuerza: f32, pixel: f32, tinte: vec3<f32>) -> vec4<f32> {
    let cuadro = floor(tiempo * 60.0);
    let celda = floor(vec2<f32>(pantalla.x / pixel / 3.0, pantalla.y / pixel / 2.0));
    let nieve = ruido_del_secuestro(celda + vec2<f32>(cuadro * 1.7, cuadro * 3.1));
    let fila = floor(pantalla.y / pixel / 14.0);
    let banda = step(0.55, ruido_del_secuestro(vec2<f32>(fila, cuadro)));
    let gris = vec3<f32>(0.55 + 0.45 * nieve);
    let color = mix(gris, tinte, 0.35 * banda);
    return vec4<f32>(color, fuerza * (0.2 + 0.55 * banda) * nieve);
}

fn color_del_secuestro(pantalla: vec2<f32>, plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let tiempo = interfaz.secuestro.x;
    let opacidad = interfaz.secuestro.y;
    let fuerza = interfaz.secuestro.z;
    if (opacidad <= 0.0) {
        return vec4<f32>(0.0);
    }
    let compacto = interfaz.secuestro.w;
    let tamanio = mix(1.0, ESCALA_COMPACTA, compacto);
    let centro = vec2<f32>(0.0, ALTURA_COMPACTA * compacto);
    let banda = floor((pantalla.y * 0.5 + 0.5) * 8.0);
    let desvio = sin(banda * 7.31 + floor(tiempo * 30.0) * 3.7) * 12.0 * pixel * fuerza;
    let punto = (local_de(plano + vec2<f32>(desvio, 0.0), vec2<f32>(0.0)) - centro) / tamanio;
    let panel = panel_del_secuestro(punto, pantalla, tiempo, pixel / escala() / tamanio, pixel);
    let interferencia = nieve_de_interferencia(pantalla, tiempo, fuerza, pixel, ROJO_DEL_SECUESTRO);
    let pie_de_la_interferencia = smoothstep(PIE_DE_LA_INTERFERENCIA_COMPACTA.x, PIE_DE_LA_INTERFERENCIA_COMPACTA.y, pantalla.y);
    let alcance = mix(1.0, pie_de_la_interferencia, compacto);
    let pie_de_la_sombra = smoothstep(PIE_DE_LA_SOMBRA_COMPACTA.x, PIE_DE_LA_SOMBRA_COMPACTA.y, pantalla.y);
    let sombra = vec4<f32>(0.0, 0.0, 0.0, SOMBRA_COMPACTA * compacto * pie_de_la_sombra);
    let fondo = select(panel, encimar(sombra, panel), compacto > 0.5);
    let capa = encimar(fondo, vec4<f32>(interferencia.rgb, interferencia.a * alcance));
    return vec4<f32>(capa.rgb, capa.a * opacidad);
}
