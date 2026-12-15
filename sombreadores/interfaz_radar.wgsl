const ANCLA_DEL_RADAR: vec2<f32> = vec2<f32>(-1.0, 1.0);
const CENTRO_DEL_RADAR: vec2<f32> = vec2<f32>(0.25, -0.25);
const RADIO_DEL_RADAR: f32 = 0.18;
const GROSOR_DEL_ARO: f32 = 0.009;
const MEDIO_ANGULO_DE_VISTA: f32 = 0.8;
const RITMO_DEL_BARRIDO: f32 = 1.6;
const TAMANIO_DEL_CONTACTO: f32 = 0.0085;
const TAMANIO_DE_LA_SENIAL: f32 = 0.034;
const COLOR_DEL_FONDO_DEL_RADAR: vec4<f32> = vec4<f32>(0.015, 0.055, 0.06, 0.74);
const COLOR_DE_LA_REJILLA: vec3<f32> = vec3<f32>(0.15, 0.62, 0.56);
const COLOR_DE_SEGADOR: vec3<f32> = vec3<f32>(1.0, 0.24, 0.10);
const COLOR_DE_VIGIA: vec3<f32> = vec3<f32>(1.0, 0.58, 0.16);
const COLOR_DE_PRIORIDAD: vec3<f32> = vec3<f32>(1.0, 0.86, 0.32);

fn aro(distancia: f32, radio: f32, grosor: f32, fino: f32) -> f32 {
    return cobertura(abs(distancia - radio) - grosor * 0.5, fino);
}

fn distancia_al_rombo_lleno(punto: vec2<f32>, radio: f32) -> f32 {
    return (abs(punto.x) + abs(punto.y) - radio) * 0.70710678;
}

fn distancia_a_la_flecha(punto: vec2<f32>, radio: f32) -> f32 {
    let lados = abs(punto.x) * 0.894427 + punto.y * 0.447214 - radio * 0.447214;
    let muesca = -punto.y - radio * 0.55 + abs(punto.x) * 0.5;
    return max(lados, muesca);
}

fn color_del_contacto(punto: vec2<f32>, contacto: vec4<f32>, fino: f32) -> vec4<f32> {
    let relativo = punto - contacto.xy * (RADIO_DEL_RADAR - 0.016);
    if (dot(relativo, relativo) > 0.0012) {
        return vec4<f32>(0.0);
    }
    let redondo = length(relativo) - TAMANIO_DEL_CONTACTO;
    let cuadrado = max(abs(relativo.x), abs(relativo.y)) - TAMANIO_DEL_CONTACTO * 0.85;
    let distancia = mix(redondo, cuadrado, contacto.z);
    let color = mix(COLOR_DE_SEGADOR, COLOR_DE_VIGIA, contacto.z);
    var capa = vec4<f32>(COLOR_DE_CONTORNO, 0.8 * cobertura(distancia - 0.003, fino));
    capa = encimar(capa, vec4<f32>(color, cobertura(distancia, fino)));
    if (contacto.w > 0.5) {
        let latido = 0.0185 + 0.0025 * sin(interfaz.radar.z * 6.0);
        let rombo = abs(distancia_al_rombo_lleno(relativo, latido)) - 0.0022;
        capa = encimar(capa, vec4<f32>(COLOR_DE_PRIORIDAD, cobertura(rombo, fino)));
    }
    return capa;
}

fn color_del_radar(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let opacidad = interfaz.radar.x;
    let punto = local_de(plano, ANCLA_DEL_RADAR) - CENTRO_DEL_RADAR;
    let distancia = length(punto);
    if (opacidad <= 0.0 || distancia > RADIO_DEL_RADAR + 0.03) {
        return vec4<f32>(0.0);
    }
    let fino = pixel / escala();
    let dentro = cobertura(distancia - RADIO_DEL_RADAR, fino);
    let sombra = 0.35 * (1.0 - smoothstep(RADIO_DEL_RADAR, RADIO_DEL_RADAR + 0.03, distancia));
    var capa = encimar(vec4<f32>(0.0, 0.0, 0.0, sombra), vec4<f32>(COLOR_DEL_FONDO_DEL_RADAR.rgb, COLOR_DEL_FONDO_DEL_RADAR.a * dentro));
    let angulo = abs(atan2(punto.x, punto.y));
    let vista = (1.0 - smoothstep(MEDIO_ANGULO_DE_VISTA - 0.02, MEDIO_ANGULO_DE_VISTA + 0.02, angulo)) * (1.0 - distancia / RADIO_DEL_RADAR);
    capa = encimar(capa, vec4<f32>(COLOR_DE_LA_REJILLA, 0.30 * vista * dentro));
    let onda = fract(interfaz.radar.z / RITMO_DEL_BARRIDO) * RADIO_DEL_RADAR;
    let barrido = smoothstep(onda - 0.035, onda, distancia) * step(distancia, onda) * (1.0 - onda / RADIO_DEL_RADAR);
    let rejilla = max(aro(distancia, RADIO_DEL_RADAR * 0.5, 0.0022, fino) * 0.5, barrido * 0.35);
    capa = encimar(capa, vec4<f32>(COLOR_DE_LA_REJILLA, rejilla * dentro));
    let alerta = interfaz.radar.y;
    let pulso = 0.65 + 0.35 * sin(interfaz.radar.z * 9.0);
    let al_cerco = distance(punto, interfaz.radar_cerco.xy * RADIO_DEL_RADAR) - interfaz.radar_cerco.z * RADIO_DEL_RADAR;
    let afuera = smoothstep(0.0, 0.012, al_cerco) * dentro;
    let color_del_cerco = mix(COLOR_DE_COBRE, COLOR_DE_SEGADOR, alerta);
    capa = encimar(capa, vec4<f32>(color_del_cerco, afuera * mix(0.22, 0.5 * pulso, alerta)));
    capa = encimar(capa, vec4<f32>(color_del_cerco, cobertura(abs(al_cerco) - 0.0016, fino) * dentro * 0.9));
    for (var indice = 0u; indice < u32(interfaz.radar.w); indice = indice + 1u) {
        capa = encimar(capa, color_del_contacto(punto, interfaz.radar_contactos[indice], fino));
    }
    let nave = distancia_a_la_flecha(punto, 0.017);
    capa = encimar(capa, vec4<f32>(COLOR_DE_CONTORNO, 0.8 * cobertura(nave - 0.003, fino)));
    capa = encimar(capa, vec4<f32>(COLOR_DE_CASCO, cobertura(nave, fino)));
    let borde = mix(COLOR_DE_COBRE, COLOR_DE_SEGADOR, alerta * pulso);
    capa = encimar(capa, vec4<f32>(borde, aro(distancia, RADIO_DEL_RADAR, GROSOR_DEL_ARO, fino)));
    return vec4<f32>(capa.rgb, capa.a * opacidad);
}

fn color_de_la_prioridad(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let opacidad = interfaz.radar.x * interfaz.radar_senial.w;
    let centro = vec2<f32>(interfaz.radar_senial.x * aspecto(), interfaz.radar_senial.y);
    let punto = (plano - centro) / escala();
    if (opacidad <= 0.0 || dot(punto, punto) > 0.006) {
        return vec4<f32>(0.0);
    }
    let fino = pixel / escala();
    var distancia = abs(distancia_al_rombo_lleno(punto, TAMANIO_DE_LA_SENIAL)) - 0.0024;
    let cortado = min(abs(punto.x), abs(punto.y));
    distancia = max(distancia, 0.009 - cortado);
    if (interfaz.radar_senial.z > 0.5) {
        let rumbo = normalize(centro);
        let girado = vec2<f32>(punto.x * rumbo.y - punto.y * rumbo.x, dot(punto, rumbo));
        distancia = distancia_a_la_flecha(girado, TAMANIO_DE_LA_SENIAL);
    }
    var capa = vec4<f32>(COLOR_DE_CONTORNO, 0.7 * cobertura(distancia - 0.004, fino));
    capa = encimar(capa, vec4<f32>(COLOR_DE_PRIORIDAD, cobertura(distancia, fino)));
    return vec4<f32>(capa.rgb, capa.a * opacidad);
}
