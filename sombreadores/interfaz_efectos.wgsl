const COLOR_DE_LA_BRUMA: vec3<f32> = vec3<f32>(0.75, 0.92, 1.0);
const ANCHO_DE_LA_BRUMA: f32 = 0.24;
const COLOR_DEL_FLANCO: vec3<f32> = vec3<f32>(1.0, 0.62, 0.10);
const TAMANIO_DEL_CHEVRON: f32 = 0.052;
const GROSOR_DEL_CHEVRON: f32 = 0.0056;
const MARGEN_DEL_CHEVRON: f32 = 0.044;
const SEPARACION_DE_CHEVRONES: f32 = 0.6;
const CONTORNO_DEL_CHEVRON: f32 = 0.0045;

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

fn color_de_los_efectos(pantalla: vec2<f32>, plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    return encimar(color_de_la_bruma(pantalla), color_del_flanco(plano, pixel));
}
