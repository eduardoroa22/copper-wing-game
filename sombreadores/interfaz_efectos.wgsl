const COLOR_DE_LA_BRUMA: vec3<f32> = vec3<f32>(0.75, 0.92, 1.0);
const ANCHO_DE_LA_BRUMA: f32 = 0.24;
const COLOR_DEL_FLANCO: vec3<f32> = vec3<f32>(1.0, 0.62, 0.10);
const TAMANIO_DEL_CHEVRON: f32 = 0.052;
const GROSOR_DEL_CHEVRON: f32 = 0.0056;
const MARGEN_DEL_CHEVRON: f32 = 0.044;
const SEPARACION_DE_CHEVRONES: f32 = 0.6;
const CONTORNO_DEL_CHEVRON: f32 = 0.0045;
const ALCANCE_DE_LA_RETAGUARDIA: f32 = 0.82;
const COLOR_DE_LAS_LINEAS: vec3<f32> = vec3<f32>(1.0, 0.88, 0.7);
const SECTORES_DE_LINEAS: f32 = 44.0;
const RADIO_LIBRE_DE_LINEAS: f32 = 0.56;
const GROSOR_DE_LAS_LINEAS: f32 = 0.07;
const LARGO_DE_LAS_LINEAS: f32 = 0.32;
const OPACIDAD_DE_LAS_LINEAS: f32 = 0.6;
const COLOR_DEL_CALOR: vec3<f32> = vec3<f32>(1.0, 0.3, 0.07);
const OPACIDAD_DEL_CALOR: f32 = 0.14;
const RITMO_DEL_CALOR: f32 = 2.2;

fn color_de_la_bruma(pantalla: vec2<f32>) -> vec4<f32> {
    let fuerza = interfaz.efectos.x;
    if (fuerza <= 0.0) {
        return vec4<f32>(0.0);
    }
    let cercania = 1.0 - min(1.0 - abs(pantalla.x), 1.0 - abs(pantalla.y));
    let borde = smoothstep(1.0 - ANCHO_DE_LA_BRUMA, 1.0, cercania);
    let ruido = 0.7 + 0.3 * sin(pantalla.x * 23.0 + pantalla.y * 17.0) * sin(pantalla.y * 31.0 - pantalla.x * 11.0);
    return vec4<f32>(COLOR_DE_LA_BRUMA, clamp(fuerza * borde * ruido, 0.0, 1.0));
}

fn distancia_al_chevron(punto: vec2<f32>, tamanio: f32) -> f32 {
    let punta = vec2<f32>(tamanio * 0.5, 0.0);
    let arriba = distancia_al_trazo(punto, vec2<f32>(-tamanio * 0.5, tamanio * 0.5), punta);
    let abajo = distancia_al_trazo(punto, vec2<f32>(-tamanio * 0.5, -tamanio * 0.5), punta);
    return min(arriba, abajo);
}

fn color_del_flanco(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let flanco = interfaz.efectos.y;
    if (abs(flanco) <= 0.0) {
        return vec4<f32>(0.0);
    }
    let lado = sign(flanco);
    let tamanio = TAMANIO_DEL_CHEVRON * escala();
    let borde = lado * aspecto() - lado * (MARGEN_DEL_CHEVRON * escala() + tamanio * 0.5);
    let centro = vec2<f32>(borde, interfaz.efectos.z);
    let local = vec2<f32>((plano.x - centro.x) * -lado, plano.y - centro.y);
    if (abs(local.x) > tamanio * 2.0 || abs(local.y) > tamanio) {
        return vec4<f32>(0.0);
    }
    let paso = vec2<f32>(tamanio * SEPARACION_DE_CHEVRONES, 0.0);
    let distancia = min(distancia_al_chevron(local, tamanio), distancia_al_chevron(local - paso, tamanio));
    let medio_grosor = GROSOR_DEL_CHEVRON * escala() * 0.5;
    let contorno = vec4<f32>(COLOR_DE_CONTORNO, 0.7 * cobertura(distancia - medio_grosor - CONTORNO_DEL_CHEVRON * escala(), pixel));
    let trazo = vec4<f32>(COLOR_DEL_FLANCO, cobertura(distancia - medio_grosor, pixel));
    let capa = encimar(contorno, trazo);
    return vec4<f32>(capa.rgb, capa.a * abs(flanco));
}

fn color_de_la_retaguardia(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let fuerza = interfaz.retaguardia.x;
    if (fuerza <= 0.0) {
        return vec4<f32>(0.0);
    }
    let tamanio = TAMANIO_DEL_CHEVRON * escala();
    let suelo = -1.0 + MARGEN_DEL_CHEVRON * escala() + tamanio * 0.5;
    let centro = vec2<f32>(interfaz.retaguardia.y * aspecto() * ALCANCE_DE_LA_RETAGUARDIA, suelo);
    let local = vec2<f32>(plano.y - centro.y, plano.x - centro.x);
    if (local.x < -tamanio || local.x > tamanio * 2.0 || abs(local.y) > tamanio) {
        return vec4<f32>(0.0);
    }
    let paso = vec2<f32>(tamanio * SEPARACION_DE_CHEVRONES, 0.0);
    let distancia = min(distancia_al_chevron(local, tamanio), distancia_al_chevron(local - paso, tamanio));
    let medio_grosor = GROSOR_DEL_CHEVRON * escala() * 0.5;
    let contorno = vec4<f32>(COLOR_DE_CONTORNO, 0.7 * cobertura(distancia - medio_grosor - CONTORNO_DEL_CHEVRON * escala(), pixel));
    let trazo = vec4<f32>(COLOR_DEL_FLANCO, cobertura(distancia - medio_grosor, pixel));
    let capa = encimar(contorno, trazo);
    return vec4<f32>(capa.rgb, capa.a * fuerza);
}

fn azar_de_sector(sector: f32) -> f32 {
    return fract(sin(sector * 12.9898) * 43758.547);
}

fn color_de_las_lineas(pantalla: vec2<f32>) -> vec4<f32> {
    let fuerza = interfaz.incursion.x;
    let radio = length(pantalla);
    if (fuerza <= 0.0 || radio < RADIO_LIBRE_DE_LINEAS) {
        return vec4<f32>(0.0);
    }
    let vuelta = atan2(pantalla.y, pantalla.x) / 6.2831853 + 0.5;
    let posicion = vuelta * SECTORES_DE_LINEAS;
    let sector = floor(posicion);
    let azar = azar_de_sector(sector);
    let desvio = abs(fract(posicion) - 0.5 - (azar - 0.5) * 0.6);
    let trazo = 1.0 - smoothstep(GROSOR_DE_LAS_LINEAS * 0.5, GROSOR_DE_LAS_LINEAS, desvio);
    let fase = fract(radio * 1.4 - interfaz.incursion.z * (1.1 + azar * 1.3) + azar * 7.0);
    let tramo = smoothstep(0.0, 0.05, fase) * (1.0 - smoothstep(LARGO_DE_LAS_LINEAS - 0.08, LARGO_DE_LAS_LINEAS, fase));
    let activa = step(0.3, azar);
    let borde = smoothstep(RADIO_LIBRE_DE_LINEAS, RADIO_LIBRE_DE_LINEAS + 0.3, radio);
    return vec4<f32>(COLOR_DE_LAS_LINEAS, clamp(fuerza * trazo * tramo * activa * borde * OPACIDAD_DE_LAS_LINEAS, 0.0, 1.0));
}

fn color_del_calor_ambiental(pantalla: vec2<f32>) -> vec4<f32> {
    let calor = interfaz.incursion.y;
    if (calor <= 0.0) {
        return vec4<f32>(0.0);
    }
    let cercania = max(max(abs(pantalla.x), -pantalla.y), 0.0);
    let borde = smoothstep(0.55, 1.0, cercania);
    let pulso = 0.75 + 0.25 * sin(interfaz.incursion.z * RITMO_DEL_CALOR);
    return vec4<f32>(COLOR_DEL_CALOR, clamp(calor * borde * pulso * OPACIDAD_DEL_CALOR, 0.0, 1.0));
}

fn color_de_los_efectos(pantalla: vec2<f32>, plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    var capa = encimar(color_del_calor_ambiental(pantalla), color_de_las_lineas(pantalla));
    capa = encimar(capa, color_de_la_bruma(pantalla));
    capa = encimar(capa, color_de_la_retaguardia(plano, pixel));
    return encimar(capa, color_del_flanco(plano, pixel));
}
