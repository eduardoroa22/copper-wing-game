const GROSOR_DEL_CONTORNO: f32 = 0.2;

fn color_de_icono(forma: f32, detalle: f32, color: vec3<f32>, color_del_detalle: vec3<f32>, pixel: f32) -> vec4<f32> {
    let contorno = vec4<f32>(COLOR_DE_CONTORNO, 0.85 * cobertura(forma - GROSOR_DEL_CONTORNO, pixel));
    let relleno = mix(color, color_del_detalle, cobertura(detalle, pixel));
    return encimar(contorno, vec4<f32>(relleno, cobertura(forma, pixel)));
}

fn distancia_a_la_lente(punto: vec2<f32>, radio: f32, separacion: f32) -> f32 {
    let lado = abs(punto);
    let punta = sqrt(radio * radio - separacion * separacion);
    if ((lado.y - punta) * separacion > lado.x * punta) {
        return length(lado - vec2<f32>(0.0, punta));
    }
    return length(lado - vec2<f32>(-separacion, 0.0)) - radio;
}

fn distancia_al_escudo(punto: vec2<f32>) -> f32 {
    let izquierdo = length(punto - vec2<f32>(0.577, 0.3)) - 1.377;
    let derecho = length(punto - vec2<f32>(-0.577, 0.3)) - 1.377;
    return max(max(izquierdo, derecho), punto.y - 0.85);
}

fn distancia_a_la_cruz(punto: vec2<f32>) -> f32 {
    let centro = vec2<f32>(0.0, 0.1);
    let horizontal = distancia_a_caja(punto, centro, vec2<f32>(0.42, 0.12), 0.03);
    let vertical = distancia_a_caja(punto, centro, vec2<f32>(0.12, 0.42), 0.03);
    return min(horizontal, vertical);
}

fn distancia_a_la_llama(punto: vec2<f32>) -> f32 {
    let avance = clamp((punto.y + 0.9) / 1.85, 0.0, 1.0);
    let ladeo = 0.22 * avance * avance;
    let medio = 1.55 * sqrt(avance) * (1.0 - avance);
    let lateral = (abs(punto.x - ladeo) - medio) * 0.8;
    return max(lateral, max(-0.9 - punto.y, punto.y - 0.95));
}

fn distancia_a_las_flechas(punto: vec2<f32>) -> f32 {
    let lado = vec2<f32>(abs(punto.x), punto.y);
    let arriba = distancia_al_trazo(lado, vec2<f32>(0.45, 0.48), vec2<f32>(0.88, 0.0));
    let abajo = distancia_al_trazo(lado, vec2<f32>(0.88, 0.0), vec2<f32>(0.45, -0.48));
    let rombo = (abs(punto.x) + abs(punto.y) - 0.3) * 0.70710678;
    return min(min(arriba, abajo) - 0.14, rombo);
}

fn girado(punto: vec2<f32>, coseno: f32, seno: f32) -> vec2<f32> {
    return vec2<f32>(coseno * punto.x - seno * punto.y, seno * punto.x + coseno * punto.y);
}

fn distancia_a_la_semilla(punto: vec2<f32>) -> f32 {
    return distancia_a_la_lente(girado(punto, 0.819, 0.574), 1.0, 0.42);
}

fn distancia_a_la_ranura(punto: vec2<f32>) -> f32 {
    let eje = girado(punto, 0.819, 0.574);
    return distancia_al_trazo(eje, vec2<f32>(0.0, -0.5), vec2<f32>(0.0, 0.5)) - 0.07;
}

fn distancia_al_engranaje(punto: vec2<f32>) -> f32 {
    let angulo = atan2(punto.y, punto.x + 0.00001);
    let dientes = smoothstep(-0.3, 0.3, cos(angulo * 8.0));
    return (length(punto) - (0.64 + 0.26 * dientes)) * 0.75;
}

fn distancia_a_la_estrella(punto: vec2<f32>) -> f32 {
    let lado = abs(punto);
    let vertical = (lado.x / 0.3 + lado.y / 0.95 - 1.0) * 0.28;
    let horizontal = (lado.x / 0.95 + lado.y / 0.3 - 1.0) * 0.28;
    return min(min(vertical, horizontal), length(punto) - 0.3);
}

fn distancia_a_la_corona(punto: vec2<f32>) -> f32 {
    let fase = abs(fract(punto.x / 0.75 + 0.5) - 0.5) * 2.0;
    let techo = 0.78 - 0.78 * fase;
    return max(max(abs(punto.x) - 0.82, -0.62 - punto.y), (punto.y - techo) * 0.6);
}

fn icono_del_casco(punto: vec2<f32>, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    return color_de_icono(distancia_al_escudo(punto), distancia_a_la_cruz(punto), color, COLOR_VACIO, pixel);
}

fn icono_del_calor(punto: vec2<f32>, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    let interior = distancia_a_la_llama((punto - vec2<f32>(0.0, -0.42)) / 0.5) * 0.5;
    let nucleo = mix(color, vec3<f32>(1.0, 0.95, 0.75), 0.65);
    return color_de_icono(distancia_a_la_llama(punto), interior, color, nucleo, pixel);
}

fn icono_del_derrape(punto: vec2<f32>, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    return color_de_icono(distancia_a_las_flechas(punto), 1.0, color, color, pixel);
}

fn icono_de_bombas(punto: vec2<f32>, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    return color_de_icono(distancia_a_la_semilla(punto), distancia_a_la_ranura(punto), color, color * 0.45, pixel);
}

fn icono_del_jefe(punto: vec2<f32>, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    return color_de_icono(distancia_al_engranaje(punto), length(punto) - 0.26, color, COLOR_VACIO, pixel);
}

fn icono_de_puntos(punto: vec2<f32>, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    return color_de_icono(distancia_a_la_estrella(punto), 1.0, color, color, pixel);
}

fn icono_del_record(punto: vec2<f32>, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    let banda = abs(punto.y + 0.4) - 0.08;
    return color_de_icono(distancia_a_la_corona(punto), banda, color, color * 0.5, pixel);
}
