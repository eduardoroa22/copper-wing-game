const ANCLA_DEL_MARCADOR: vec2<f32> = vec2<f32>(1.0, 1.0);
const CENTRO_DEL_MARCADOR: vec2<f32> = vec2<f32>(-0.37, -0.175);
const MEDIO_DEL_MARCADOR: vec2<f32> = vec2<f32>(0.32, 0.125);
const ANCLA_DEL_JEFE: vec2<f32> = vec2<f32>(0.0, 1.0);
const CENTRO_DEL_JEFE: vec2<f32> = vec2<f32>(0.0, -0.13);
const MEDIO_DEL_JEFE: vec2<f32> = vec2<f32>(0.64, 0.08);
const COLOR_DEL_JEFE: vec3<f32> = vec3<f32>(1.0, 0.3, 0.07);
const COLOR_DE_LA_CABINA_DEL_JEFE: vec4<f32> = vec4<f32>(0.08, 0.018, 0.015, 0.76);
const CIFRAS_DEL_MARCADOR: u32 = 6u;
const GROSOR_DE_TRAZO: f32 = 0.11;
const MARGEN_DE_TRAZO: f32 = 0.14;
const SEPARACION_DE_CIFRAS: f32 = 1.5;

fn distancia_a_la_cifra(punto: vec2<f32>, cifra: u32) -> f32 {
    var inicios = array<vec2<f32>, 7>(
        vec2<f32>(0.0, 2.0), vec2<f32>(1.0, 2.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 0.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(0.0, 2.0), vec2<f32>(0.0, 1.0),
    );
    var finales = array<vec2<f32>, 7>(
        vec2<f32>(1.0, 2.0), vec2<f32>(1.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 0.0), vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 1.0),
    );
    var mascaras = array<u32, 10>(63u, 6u, 91u, 79u, 102u, 109u, 125u, 7u, 127u, 111u);
    let mascara = mascaras[cifra % 10u];
    var distancia = 10.0;
    for (var indice = 0u; indice < 7u; indice = indice + 1u) {
        if ((mascara & (1u << indice)) != 0u) {
            let rumbo = normalize(finales[indice] - inicios[indice]) * MARGEN_DE_TRAZO;
            let trazo = distancia_al_trazo(punto, inicios[indice] + rumbo, finales[indice] - rumbo);
            distancia = min(distancia, trazo);
        }
    }
    return distancia - GROSOR_DE_TRAZO;
}

fn potencia_de_diez(exponente: u32) -> u32 {
    var potencia = 1u;
    for (var vez = 0u; vez < exponente; vez = vez + 1u) {
        potencia = potencia * 10u;
    }
    return potencia;
}

fn cobertura_del_numero(punto: vec2<f32>, esquina: vec2<f32>, alto: f32, valor: f32, pixel: f32) -> vec2<f32> {
    let ancho = alto * 0.5;
    let paso = ancho * SEPARACION_DE_CIFRAS;
    let desde_la_derecha = esquina.x - punto.x;
    let posicion = floor(desde_la_derecha / paso);
    if (desde_la_derecha < 0.0 || posicion >= f32(CIFRAS_DEL_MARCADOR)) {
        return vec2<f32>(0.0);
    }
    let dentro = vec2<f32>(
        1.0 - (desde_la_derecha - posicion * paso) / ancho,
        (punto.y - (esquina.y - alto)) / ancho,
    );
    if (dentro.x < -0.3 || dentro.y < -0.3 || dentro.y > 2.3) {
        return vec2<f32>(0.0);
    }
    let lugar = potencia_de_diez(u32(posicion));
    let entero = u32(max(valor, 0.0) + 0.5);
    let cifra = (entero / lugar) % 10u;
    let encendido = cobertura(distancia_a_la_cifra(dentro, cifra), pixel / ancho);
    if (posicion > 0.0 && entero < lugar) {
        return vec2<f32>(0.0, encendido);
    }
    return vec2<f32>(encendido, 0.0);
}

fn color_del_numero(punto: vec2<f32>, esquina: vec2<f32>, alto: f32, valor: f32, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    let encendido = cobertura_del_numero(punto, esquina, alto, valor, pixel);
    let brillo = 0.9 + 0.25 * clamp((punto.y - esquina.y + alto) / alto, 0.0, 1.0);
    let apagado = vec4<f32>(color * 0.5, encendido.y * 0.18);
    return encimar(apagado, vec4<f32>(min(color * brillo, vec3<f32>(1.0)), encendido.x));
}

fn color_del_marcador(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let local = local_de(plano, ANCLA_DEL_MARCADOR);
    let fino = pixel / escala();
    if (local.x < -0.8 || local.y < -0.4) {
        return vec4<f32>(0.0);
    }
    let placa = Placa(CENTRO_DEL_MARCADOR, MEDIO_DEL_MARCADOR, 0.05, COLOR_DE_CABINA, COLOR_DE_COBRE);
    var capa = color_de_placa(local, placa, fino);
    let estrella = (local - vec2<f32>(-0.6, -0.135)) / 0.038;
    capa = encimar(capa, icono_de_puntos(estrella, COLOR_HUESO, fino / 0.038));
    capa = encimar(capa, color_del_numero(local, vec2<f32>(-0.1, -0.085), 0.1, interfaz.marcadores.x, COLOR_HUESO, fino));
    let divisoria = distancia_a_caja(local, vec2<f32>(-0.38, -0.204), vec2<f32>(0.26, 0.0018), 0.0);
    capa = encimar(capa, vec4<f32>(COLOR_DE_COBRE, 0.55 * cobertura(divisoria, fino)));
    let corona = (local - vec2<f32>(-0.355, -0.247)) / 0.024;
    capa = encimar(capa, icono_del_record(corona, COLOR_DE_BOMBAS, fino / 0.024));
    return encimar(capa, color_del_numero(local, vec2<f32>(-0.1, -0.222), 0.05, interfaz.marcadores.y, COLOR_DE_BOMBAS, fino));
}

fn color_del_jefe(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let vida = interfaz.marcadores.w;
    let local = local_de(plano, ANCLA_DEL_JEFE);
    let fino = pixel / escala();
    if (vida <= 0.0 || abs(local.x) > 0.75 || local.y < -0.3) {
        return vec4<f32>(0.0);
    }
    let placa = Placa(CENTRO_DEL_JEFE, MEDIO_DEL_JEFE, 0.05, COLOR_DE_LA_CABINA_DEL_JEFE, COLOR_DEL_JEFE * 0.85);
    var capa = color_de_placa(local, placa, fino);
    let engranaje = (local - vec2<f32>(-0.555, -0.13)) / 0.05;
    capa = encimar(capa, icono_del_jefe(engranaje, COLOR_DEL_JEFE, fino / 0.05));
    let color = mix(COLOR_DE_PELIGRO, COLOR_DE_CALOR, 0.3);
    let medidor = Medidor(-0.47, 0.585, -0.165, 0.016, vida, 20.0, color, 1.0);
    return encimar(capa, color_del_medidor(local, medidor, fino));
}
