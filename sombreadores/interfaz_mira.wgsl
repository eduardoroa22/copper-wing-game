const COLOR_DEL_MARCO: vec3<f32> = vec3<f32>(0.25, 0.92, 0.82);
const COLOR_DE_ALERTA: vec3<f32> = vec3<f32>(1.0, 0.62, 0.10);
const COLOR_DE_SOBRECALENTADO: vec3<f32> = vec3<f32>(1.0, 0.12, 0.05);
const COLOR_DE_ACIERTO: vec3<f32> = vec3<f32>(1.0, 1.0, 0.97);
const COLOR_DEL_CONTORNO_DE_LA_MIRA: vec3<f32> = vec3<f32>(0.01, 0.045, 0.055);
const OPACIDAD_DEL_CONTORNO_DE_LA_MIRA: f32 = 0.7;
const GROSOR_DEL_CONTORNO_DE_LA_MIRA: f32 = 0.0028;
const ALCANCE_DE_LA_MIRA: f32 = 0.12;
const MEDIO_LADO_DEL_MARCO: f32 = 0.060;
const BRAZO_DEL_MARCO: f32 = 0.024;
const BISEL_DEL_MARCO: f32 = 0.008;
const GROSOR_DEL_MARCO: f32 = 0.0042;
const CIERRE_POR_ALERTA: f32 = 0.18;
const APERTURA_DEL_MARCO: f32 = 0.0065;
const MEDIA_DIAGONAL_DEL_ROMBO: f32 = 0.020;
const HUECO_DEL_ROMBO: f32 = 0.005;
const GROSOR_DEL_ROMBO: f32 = 0.0034;
const APERTURA_DEL_ROMBO: f32 = 0.003;
const RADIO_DEL_PUNTO: f32 = 0.0024;
const GROSOR_DE_LAS_RAYAS: f32 = 0.0036;
const INICIO_DE_LAS_RAYAS: f32 = 0.024;
const FIN_DE_LAS_RAYAS: f32 = 0.036;
const FIN_DE_LAS_RAYAS_AL_DERRIBAR: f32 = 0.046;
const RADIO_DEL_ARCO: f32 = 0.085;
const GROSOR_DEL_ARCO: f32 = 0.0035;
const INICIO_DEL_ARCO: f32 = 2.3561945;
const LARGO_DEL_ARCO: f32 = 4.712389;
const VUELTA: f32 = 6.2831853;
const ENFRIAMIENTO_DEL_CANION: f32 = 0.3;
const PULSOS_POR_SEGUNDO: f32 = 4.0;
const DIAGONAL: vec2<f32> = vec2<f32>(0.70710678, 0.70710678);

fn trazo_con_contorno(borde: f32, color: vec4<f32>, presencia: f32, contorno: f32, fino: f32) -> vec4<f32> {
    let sombra = vec4<f32>(COLOR_DEL_CONTORNO_DE_LA_MIRA, OPACIDAD_DEL_CONTORNO_DE_LA_MIRA * presencia * cobertura(borde - contorno, fino));
    return encimar(sombra, vec4<f32>(color.rgb, color.a * presencia * cobertura(borde, fino)));
}

fn trazo_de_la_mira(distancia: f32, grosor: f32, color: vec4<f32>, presencia: f32, fino: f32) -> vec4<f32> {
    return trazo_con_contorno(distancia - grosor * 0.5, color, presencia, GROSOR_DEL_CONTORNO_DE_LA_MIRA, fino);
}

fn pulso_del_sobrecalentamiento() -> f32 {
    let tiempo = (1.0 - interfaz.secundaria.x) / ENFRIAMIENTO_DEL_CANION;
    return 0.775 + 0.225 * cos(VUELTA * PULSOS_POR_SEGUNDO * tiempo);
}

fn distancia_a_las_esquinas(punto: vec2<f32>, medio_lado: f32) -> f32 {
    let lado = abs(punto);
    let vertice = vec2<f32>(medio_lado);
    let inicio_del_bisel = vertice - vec2<f32>(BISEL_DEL_MARCO, 0.0);
    let fin_del_bisel = vertice - vec2<f32>(0.0, BISEL_DEL_MARCO);
    let horizontal = distancia_al_trazo(lado, vertice - vec2<f32>(BRAZO_DEL_MARCO, 0.0), inicio_del_bisel);
    let bisel = distancia_al_trazo(lado, inicio_del_bisel, fin_del_bisel);
    let vertical = distancia_al_trazo(lado, fin_del_bisel, vertice - vec2<f32>(0.0, BRAZO_DEL_MARCO));
    return min(min(horizontal, bisel), vertical);
}

fn distancia_al_rombo(punto: vec2<f32>, media_diagonal: f32) -> f32 {
    let lado = abs(punto);
    let rumbo = vec2<f32>(-DIAGONAL.x, DIAGONAL.y);
    let inicio = vec2<f32>(media_diagonal, 0.0) + rumbo * HUECO_DEL_ROMBO;
    let fin = vec2<f32>(0.0, media_diagonal) - rumbo * HUECO_DEL_ROMBO;
    return distancia_al_trazo(lado, inicio, fin);
}

fn color_del_marco(local: vec2<f32>, fino: f32) -> vec4<f32> {
    let alerta = interfaz.mira_estado.x;
    let sobrecalentado = interfaz.secundaria.y;
    let medio_lado = MEDIO_LADO_DEL_MARCO * (1.0 - CIERRE_POR_ALERTA * alerta) + APERTURA_DEL_MARCO * interfaz.mira_estado.z;
    let color = mix(mix(COLOR_DEL_MARCO, COLOR_DE_ALERTA, alerta), COLOR_DE_SOBRECALENTADO, sobrecalentado);
    let brillo = mix(1.0, pulso_del_sobrecalentamiento(), sobrecalentado);
    return trazo_de_la_mira(distancia_a_las_esquinas(local, medio_lado), GROSOR_DEL_MARCO, vec4<f32>(color, brillo), 1.0, fino);
}

fn color_del_rombo(local: vec2<f32>, fino: f32) -> vec4<f32> {
    let media_diagonal = MEDIA_DIAGONAL_DEL_ROMBO + APERTURA_DEL_ROMBO * interfaz.mira_estado.z;
    let color = mix(COLOR_HUESO, COLOR_DE_ALERTA, 0.5 * interfaz.mira_estado.x);
    let opacidad = 1.0 - interfaz.secundaria.y;
    let rombo = trazo_de_la_mira(distancia_al_rombo(local, media_diagonal), GROSOR_DEL_ROMBO, vec4<f32>(color, 1.0), opacidad, fino);
    let punto = trazo_con_contorno(length(local) - RADIO_DEL_PUNTO, vec4<f32>(COLOR_HUESO, 1.0), 1.0, fino, fino);
    return encimar(rombo, punto);
}

fn color_de_las_rayas(local: vec2<f32>, fino: f32) -> vec4<f32> {
    let acierto = interfaz.mira_estado.y;
    if (acierto <= 0.0) {
        return vec4<f32>(0.0);
    }
    let golpe = 0.85 + 0.15 * min(1.0, (1.0 - acierto) * 3.0);
    let desde = (INICIO_DE_LAS_RAYAS + 0.004 * (1.0 - acierto)) * golpe;
    let hasta = mix(FIN_DE_LAS_RAYAS, FIN_DE_LAS_RAYAS_AL_DERRIBAR, interfaz.mira_estado.w) * golpe;
    let distancia = distancia_al_trazo(abs(local), DIAGONAL * desde, DIAGONAL * hasta);
    let opacidad = min(1.0, acierto / 0.4);
    return trazo_de_la_mira(distancia, GROSOR_DE_LAS_RAYAS, vec4<f32>(COLOR_DE_ACIERTO, 1.0), opacidad, fino);
}

fn avance_sobre_el_arco(local: vec2<f32>) -> f32 {
    let recorrido = fract((atan2(local.y, local.x) - INICIO_DEL_ARCO) / VUELTA) * VUELTA;
    let mas_cerca_del_final = recorrido < LARGO_DEL_ARCO + (VUELTA - LARGO_DEL_ARCO) * 0.5;
    return select(min(recorrido, LARGO_DEL_ARCO), select(0.0, LARGO_DEL_ARCO, mas_cerca_del_final), recorrido > LARGO_DEL_ARCO);
}

fn color_del_arco(local: vec2<f32>, fino: f32) -> vec4<f32> {
    let calor = interfaz.secundaria.x;
    let sobrecalentado = interfaz.secundaria.y;
    let visibilidad = max(smoothstep(0.56, 0.62, calor), sobrecalentado);
    if (visibilidad <= 0.0) {
        return vec4<f32>(0.0);
    }
    let avance = avance_sobre_el_arco(local);
    let angulo = INICIO_DEL_ARCO + avance;
    let borde = distance(local, RADIO_DEL_ARCO * vec2<f32>(cos(angulo), sin(angulo))) - GROSOR_DEL_ARCO * 0.5;
    let llenado = max(clamp((calor - 0.6) / 0.4, 0.0, 1.0), sobrecalentado);
    let lleno = cobertura((avance - LARGO_DEL_ARCO * llenado) * RADIO_DEL_ARCO, fino) * step(0.0001, llenado);
    let cuerpo = cobertura(borde, fino);
    let sombra = vec4<f32>(COLOR_DEL_CONTORNO_DE_LA_MIRA, OPACIDAD_DEL_CONTORNO_DE_LA_MIRA * cobertura(borde - GROSOR_DEL_CONTORNO_DE_LA_MIRA, fino));
    let pista = vec4<f32>(COLOR_VACIO, 0.35 * cuerpo);
    let brillo = mix(1.0, pulso_del_sobrecalentamiento(), sobrecalentado);
    let relleno = vec4<f32>(mix(COLOR_DE_CALOR, COLOR_DE_SOBRECALENTADO, llenado), cuerpo * lleno * brillo);
    let capa = encimar(encimar(sombra, pista), relleno);
    return vec4<f32>(capa.rgb, capa.a * visibilidad);
}

fn color_de_la_mira(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    if (interfaz.efectos.w < 0.5) {
        return vec4<f32>(0.0);
    }
    let cercana = vec2<f32>(interfaz.mira_puntos.x * aspecto(), interfaz.mira_puntos.y);
    let lejana = vec2<f32>(interfaz.mira_puntos.z * aspecto(), interfaz.mira_puntos.w);
    let alcance = ALCANCE_DE_LA_MIRA * escala();
    let lejos_del_marco = any(abs(plano - cercana) > vec2<f32>(alcance));
    let lejos_del_rombo = any(abs(plano - lejana) > vec2<f32>(alcance));
    if (lejos_del_marco && lejos_del_rombo) {
        return vec4<f32>(0.0);
    }
    let fino = pixel / escala();
    let marco = (plano - cercana) / escala();
    let rombo = (plano - lejana) / escala();
    var capa = color_del_arco(marco, fino);
    capa = encimar(capa, color_del_marco(marco, fino));
    capa = encimar(capa, color_de_las_rayas(rombo, fino));
    return encimar(capa, color_del_rombo(rombo, fino));
}
