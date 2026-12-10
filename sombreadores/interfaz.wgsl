struct Interfaz {
    bordes: vec4<f32>,
    estado: vec4<f32>,
    secundaria: vec4<f32>,
    marcadores: vec4<f32>,
    velo: vec4<f32>,
    reservas: vec4<f32>,
    retrato: vec4<f32>,
    marco: vec4<f32>,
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
const COLOR_DEL_FONDO_DEL_RETRATO: vec3<f32> = vec3<f32>(0.06, 0.2, 0.22);
const COLOR_DE_DERRAPE: vec3<f32> = vec3<f32>(0.85, 0.42, 0.18);
const COLOR_DE_BOMBAS: vec3<f32> = vec3<f32>(1.0, 0.82, 0.22);
const RESERVA_DERECHA: f32 = -0.79;
const ALTO_DE_RESERVA: f32 = 0.024;
const DERRAPE_ABAJO: f32 = -0.828;
const BOMBAS_ABAJO: f32 = -0.79;
const COLOR_DEL_MARCADOR: vec3<f32> = vec3<f32>(0.93, 0.90, 0.78);
const CIFRAS_DEL_MARCADOR: i32 = 6;
const GROSOR_DE_TRAZO: f32 = 0.11;
const MARGEN_DE_TRAZO: f32 = 0.14;
const SEPARACION_DE_CIFRAS: f32 = 1.5;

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

fn distancia_al_trazo(punto: vec2<f32>, inicio: vec2<f32>, fin: vec2<f32>) -> f32 {
    let tramo = fin - inicio;
    let avance = clamp(dot(punto - inicio, tramo) / dot(tramo, tramo), 0.0, 1.0);
    return distance(punto, inicio + tramo * avance);
}

fn trazo_encendido(punto: vec2<f32>, mascara: u32, indice: u32) -> f32 {
    var inicios = array<vec2<f32>, 7>(
        vec2<f32>(0.0, 2.0), vec2<f32>(1.0, 2.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 0.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(0.0, 2.0), vec2<f32>(0.0, 1.0),
    );
    var finales = array<vec2<f32>, 7>(
        vec2<f32>(1.0, 2.0), vec2<f32>(1.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 0.0), vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 1.0),
    );
    if ((mascara & (1u << indice)) == 0u) {
        return 0.0;
    }
    let rumbo = normalize(finales[indice] - inicios[indice]) * MARGEN_DE_TRAZO;
    let distancia = distancia_al_trazo(punto, inicios[indice] + rumbo, finales[indice] - rumbo);
    return 1.0 - step(GROSOR_DE_TRAZO, distancia);
}

fn cifra_encendida(punto: vec2<f32>, cifra: u32) -> f32 {
    var mascaras = array<u32, 10>(63u, 6u, 91u, 79u, 102u, 109u, 125u, 7u, 127u, 111u);
    let mascara = mascaras[cifra % 10u];
    var encendido = 0.0;
    for (var indice = 0u; indice < 7u; indice = indice + 1u) {
        encendido = max(encendido, trazo_encendido(punto, mascara, indice));
    }
    return encendido;
}

fn numero_encendido(punto: vec2<f32>, esquina: vec2<f32>, alto: f32, valor: f32) -> f32 {
    let ancho = alto * 0.5 / interfaz.marcadores.z;
    let paso = ancho * SEPARACION_DE_CIFRAS;
    let desde_la_derecha = esquina.x - punto.x;
    let posicion = i32(floor(desde_la_derecha / paso));
    if (desde_la_derecha < 0.0 || posicion >= CIFRAS_DEL_MARCADOR) {
        return 0.0;
    }
    let dentro_de_la_cifra = vec2<f32>(
        1.0 - (desde_la_derecha - f32(posicion) * paso) / ancho,
        (punto.y - (esquina.y - alto)) / alto * 2.0,
    );
    if (dentro_de_la_cifra.x < -0.2 || dentro_de_la_cifra.y < -0.2 || dentro_de_la_cifra.y > 2.2) {
        return 0.0;
    }
    let cifra = u32(floor(valor / pow(10.0, f32(posicion)))) % 10u;
    return cifra_encendida(dentro_de_la_cifra, cifra);
}

fn color_de_marcadores(punto: vec2<f32>) -> vec4<f32> {
    let principal = numero_encendido(punto, vec2<f32>(0.95, 0.93), 0.11, interfaz.marcadores.x);
    let secundario = numero_encendido(punto, vec2<f32>(0.95, 0.78), 0.055, interfaz.marcadores.y);
    let color = mix(COLOR_DE_CALOR, COLOR_DEL_MARCADOR, principal);
    return vec4<f32>(color, max(principal, secundario * 0.9));
}

fn color_de_barra_superior(punto: vec2<f32>) -> vec4<f32> {
    let dentro = abs(punto.x) <= 0.42 && punto.y >= 0.895 && punto.y <= 0.935;
    if (!dentro || interfaz.marcadores.w <= 0.0) {
        return vec4<f32>(0.0);
    }
    let recorrido = (punto.x + 0.42) / 0.84;
    if (recorrido > interfaz.marcadores.w) {
        return vec4<f32>(COLOR_VACIO, 0.55);
    }
    return vec4<f32>(mix(COLOR_DE_PELIGRO, COLOR_DE_CALOR, recorrido * 0.5), 0.95);
}

fn color_de_reserva(punto: vec2<f32>, abajo: f32, reserva: vec2<f32>, color: vec3<f32>) -> vec4<f32> {
    let dentro = punto.x >= BARRA_IZQUIERDA && punto.x <= RESERVA_DERECHA
        && punto.y >= abajo && punto.y <= abajo + ALTO_DE_RESERVA;
    if (!dentro || reserva.y < 1.0) {
        return vec4<f32>(0.0);
    }
    let recorrido = (punto.x - BARRA_IZQUIERDA) / (RESERVA_DERECHA - BARRA_IZQUIERDA) * reserva.y;
    if (fract(recorrido) > 1.0 - HUECO_ENTRE_SEGMENTOS) {
        return vec4<f32>(0.0);
    }
    if ((floor(recorrido) + 1.0) / reserva.y > reserva.x + 0.001) {
        return vec4<f32>(COLOR_VACIO, 0.45);
    }
    return vec4<f32>(color, 0.95);
}

fn color_del_retrato(punto: vec2<f32>) -> vec4<f32> {
    if (interfaz.marco.w <= 0.0) {
        return vec4<f32>(0.0);
    }
    let borde = vec2<f32>(0.012, 0.012 * interfaz.marcadores.z);
    let fuera = punto.x < interfaz.retrato.x - borde.x || punto.x > interfaz.retrato.z + borde.x
        || punto.y < interfaz.retrato.y - borde.y || punto.y > interfaz.retrato.w + borde.y;
    if (fuera) {
        return vec4<f32>(0.0);
    }
    let dentro = punto.x >= interfaz.retrato.x && punto.x <= interfaz.retrato.z
        && punto.y >= interfaz.retrato.y && punto.y <= interfaz.retrato.w;
    if (dentro) {
        let altura = (punto.y - interfaz.retrato.y) / (interfaz.retrato.w - interfaz.retrato.y);
        return vec4<f32>(mix(COLOR_DEL_FONDO_DEL_RETRATO, COLOR_VACIO, altura), 0.88);
    }
    return vec4<f32>(interfaz.marco.rgb, 1.0);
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

fn encimar(abajo: vec4<f32>, arriba: vec4<f32>) -> vec4<f32> {
    let opacidad = arriba.a + abajo.a * (1.0 - arriba.a);
    let color = arriba.rgb * arriba.a + abajo.rgb * abajo.a * (1.0 - arriba.a);
    return vec4<f32>(color / max(opacidad, 0.0001), opacidad);
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let casco = color_de_barra(entrada.pantalla);
    let calor = color_de_calor(entrada.pantalla);
    let marcadores = color_de_marcadores(entrada.pantalla);
    let derrape = color_de_reserva(entrada.pantalla, DERRAPE_ABAJO, interfaz.reservas.xy, COLOR_DE_DERRAPE);
    let bombas = color_de_reserva(entrada.pantalla, BOMBAS_ABAJO, interfaz.reservas.zw, COLOR_DE_BOMBAS);
    let reservas = mix(derrape, bombas, step(0.001, bombas.a));
    let medidores = mix(casco, calor, step(0.001, calor.a));
    let barras = mix(medidores, reservas, step(0.001, reservas.a));
    let superior = color_de_barra_superior(entrada.pantalla);
    let textos = mix(marcadores, superior, step(0.001, superior.a));
    let barra = mix(barras, textos, step(0.001, textos.a));
    let peligro = opacidad_de_peligro(entrada.pantalla);
    let indicadores = barra * (1.0 - interfaz.secundaria.z);
    let aviso = vec4<f32>(COLOR_DE_PELIGRO, peligro);
    let fondo = encimar(interfaz.velo, aviso);
    let con_retrato = encimar(fondo, color_del_retrato(entrada.pantalla));
    let con_indicadores = encimar(con_retrato, indicadores);
    let en_franja = step(1.0 - interfaz.estado.w, abs(entrada.pantalla.y));
    return encimar(con_indicadores, vec4<f32>(0.0, 0.0, 0.0, en_franja));
}
