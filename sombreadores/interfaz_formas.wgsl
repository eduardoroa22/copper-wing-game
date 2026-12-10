struct Placa {
    centro: vec2<f32>,
    medio: vec2<f32>,
    chaflan: f32,
    relleno: vec4<f32>,
    borde: vec3<f32>,
};

struct Medidor {
    desde: f32,
    hasta: f32,
    altura: f32,
    medio_alto: f32,
    nivel: f32,
    segmentos: f32,
    color: vec3<f32>,
    parcial: f32,
};

const ALCANCE_DE_LA_SOMBRA: f32 = 0.035;

fn distancia_a_caja(punto: vec2<f32>, centro: vec2<f32>, medio: vec2<f32>, radio: f32) -> f32 {
    let resto = abs(punto - centro) - medio + vec2<f32>(radio);
    return length(max(resto, vec2<f32>(0.0))) + min(max(resto.x, resto.y), 0.0) - radio;
}

fn distancia_al_trazo(punto: vec2<f32>, inicio: vec2<f32>, fin: vec2<f32>) -> f32 {
    let tramo = fin - inicio;
    let avance = clamp(dot(punto - inicio, tramo) / dot(tramo, tramo), 0.0, 1.0);
    return distance(punto, inicio + tramo * avance);
}

fn distancia_a_la_placa(punto: vec2<f32>, placa: Placa) -> f32 {
    let relativo = punto - placa.centro;
    let caja = distancia_a_caja(punto, placa.centro, placa.medio, 0.0);
    let chaflan = placa.chaflan * mix(0.35, 1.0, step(0.0, relativo.x * relativo.y));
    let lejania = abs(relativo);
    let corte = (lejania.x + lejania.y - (placa.medio.x + placa.medio.y - chaflan)) * 0.70710678;
    return max(caja, corte);
}

fn color_de_placa(punto: vec2<f32>, placa: Placa, pixel: f32) -> vec4<f32> {
    let distancia = distancia_a_la_placa(punto, placa);
    if (distancia > ALCANCE_DE_LA_SOMBRA) {
        return vec4<f32>(0.0);
    }
    let sombra = vec4<f32>(0.0, 0.0, 0.0, 0.35 * (1.0 - smoothstep(0.0, ALCANCE_DE_LA_SOMBRA, distancia)));
    let cuerpo = cobertura(distancia, pixel);
    let grosor = max(0.0065, pixel * 1.3);
    let altura = clamp((punto.y - placa.centro.y) / placa.medio.y * 0.5 + 0.5, 0.0, 1.0);
    let fondo = placa.relleno.rgb * (0.7 + 0.6 * altura);
    let borde = cobertura(abs(distancia + grosor * 0.5) - grosor * 0.5, pixel);
    let filete = cobertura(abs(distancia + grosor * 2.4) - pixel * 0.3, pixel) * 0.3;
    let brillo_del_borde = placa.borde * (0.85 + 0.35 * altura);
    let color = mix(mix(fondo, COLOR_HUESO, filete), brillo_del_borde, borde);
    let opacidad = mix(placa.relleno.a, 1.0, max(borde, filete)) * cuerpo;
    return encimar(sombra, vec4<f32>(color, opacidad));
}

fn color_de_remache(punto: vec2<f32>, centro: vec2<f32>, radio: f32, pixel: f32) -> vec4<f32> {
    let relativo = punto - centro;
    let distancia = length(relativo) - radio;
    let brillo = 0.75 + 0.6 * clamp(dot(relativo, vec2<f32>(-0.6, 0.8)) / radio, -1.0, 1.0);
    let contorno = vec4<f32>(COLOR_DE_CONTORNO, 0.7 * cobertura(distancia - radio * 0.45, pixel));
    return encimar(contorno, vec4<f32>(COLOR_DE_COBRE * brillo, cobertura(distancia, pixel)));
}

fn color_del_medidor(punto: vec2<f32>, medidor: Medidor, pixel: f32) -> vec4<f32> {
    let largo_total = medidor.hasta - medidor.desde;
    let centro = vec2<f32>(medidor.desde + largo_total * 0.5, medidor.altura);
    let medio = vec2<f32>(largo_total * 0.5, medidor.medio_alto);
    let pista = distancia_a_caja(punto, centro, medio + vec2<f32>(0.006), 0.006);
    if (pista > pixel) {
        return vec4<f32>(0.0);
    }
    let fondo = vec4<f32>(COLOR_VACIO, 0.85 * cobertura(pista, pixel));
    let largo = largo_total / medidor.segmentos;
    let indice = clamp(floor((punto.x - medidor.desde) / largo), 0.0, medidor.segmentos - 1.0);
    let hueco = min(largo * 0.16, 0.012);
    let centro_del_tramo = vec2<f32>(medidor.desde + (indice + 0.5) * largo, medidor.altura);
    let medio_del_tramo = vec2<f32>(largo * 0.5 - hueco * 0.5, medidor.medio_alto);
    let tramo = cobertura(distancia_a_caja(punto, centro_del_tramo, medio_del_tramo, 0.003), pixel);
    let llenado = clamp(medidor.nivel * medidor.segmentos - indice, 0.0, 1.0);
    let frente = medidor.desde + (indice + llenado) * largo;
    let encendido = cobertura(punto.x - frente, pixel) * step(0.0001, llenado);
    let intensidad = mix(medidor.parcial, 1.0, step(0.999, llenado)) * encendido;
    let brillo = 0.85 + 0.45 * smoothstep(-medidor.medio_alto, medidor.medio_alto, punto.y - medidor.altura);
    let apagado = vec4<f32>(medidor.color * 0.2, 0.55 * tramo);
    let lleno = vec4<f32>(min(medidor.color * brillo, vec3<f32>(1.0)), tramo * intensidad);
    return encimar(encimar(fondo, apagado), lleno);
}
