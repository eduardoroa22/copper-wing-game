const ANCLA_DEL_TABLERO: vec2<f32> = vec2<f32>(-1.0, -1.0);
const CENTRO_DEL_TABLERO: vec2<f32> = vec2<f32>(0.45, 0.225);
const MEDIO_DEL_TABLERO: vec2<f32> = vec2<f32>(0.40, 0.175);
const COLUMNA_DE_ICONOS: f32 = 0.115;
const INICIO_DE_BARRAS: f32 = 0.175;
const FIN_DE_BARRAS: f32 = 0.79;
const FILA_DEL_CASCO: f32 = 0.115;
const FILA_DEL_CALOR: f32 = 0.195;
const FILA_DEL_DERRAPE: f32 = 0.265;
const FILA_DE_BOMBAS: f32 = 0.335;
const TAMANIO_DE_ICONO: f32 = 0.028;
const ZONA_ROJA: f32 = 0.85;

fn medidor_del_tablero(fila: f32, medio_alto: f32, nivel: f32, segmentos: f32, color: vec3<f32>) -> Medidor {
    return Medidor(INICIO_DE_BARRAS, FIN_DE_BARRAS, fila, medio_alto, nivel, segmentos, color, 0.4);
}

fn icono_en_fila(local: vec2<f32>, fila: f32) -> vec2<f32> {
    return (local - vec2<f32>(COLUMNA_DE_ICONOS, fila)) / TAMANIO_DE_ICONO;
}

fn color_del_casco(local: vec2<f32>, pixel: f32) -> vec4<f32> {
    let nivel = interfaz.estado.y;
    let color = mix(COLOR_DE_CASCO_BAJO, COLOR_DE_CASCO, step(0.45, nivel));
    let segmentos = max(interfaz.estado.z, 1.0);
    let barra = color_del_medidor(local, medidor_del_tablero(FILA_DEL_CASCO, 0.024, nivel, segmentos, color), pixel);
    let icono = icono_del_casco(icono_en_fila(local, FILA_DEL_CASCO) / 1.15, color, pixel / TAMANIO_DE_ICONO / 1.15);
    return encimar(barra, icono);
}

fn color_del_calor(local: vec2<f32>, pixel: f32) -> vec4<f32> {
    let alerta = interfaz.secundaria.y;
    let color = mix(COLOR_DE_CALOR, COLOR_DE_PELIGRO, alerta);
    let medidor = medidor_del_tablero(FILA_DEL_CALOR, 0.014, interfaz.secundaria.x, 1.0, color);
    let barra = color_del_medidor(local, medidor, pixel);
    let inicio_rojo = mix(INICIO_DE_BARRAS, FIN_DE_BARRAS, ZONA_ROJA);
    let centro_rojo = vec2<f32>((inicio_rojo + FIN_DE_BARRAS) * 0.5, FILA_DEL_CALOR - 0.025);
    let medio_rojo = vec2<f32>((FIN_DE_BARRAS - inicio_rojo) * 0.5, 0.003);
    let linea_roja = cobertura(distancia_a_caja(local, centro_rojo, medio_rojo, 0.0), pixel);
    let zona = vec4<f32>(COLOR_DE_PELIGRO, 0.9 * linea_roja);
    let icono = icono_del_calor(icono_en_fila(local, FILA_DEL_CALOR), color, pixel / TAMANIO_DE_ICONO);
    return encimar(encimar(barra, zona), icono);
}

fn color_de_reserva(local: vec2<f32>, fila: f32, reserva: vec2<f32>, color: vec3<f32>, pixel: f32) -> vec4<f32> {
    if (reserva.y < 1.0) {
        return vec4<f32>(0.0);
    }
    let medidor = medidor_del_tablero(fila, 0.013, reserva.x, reserva.y, color);
    return color_del_medidor(local, medidor, pixel);
}

fn color_de_los_iconos_de_reserva(local: vec2<f32>, pixel: f32) -> vec4<f32> {
    let fino = pixel / TAMANIO_DE_ICONO;
    let derrape = icono_del_derrape(icono_en_fila(local, FILA_DEL_DERRAPE), COLOR_DE_DERRAPE, fino);
    let bombas = icono_de_bombas(icono_en_fila(local, FILA_DE_BOMBAS), COLOR_DE_BOMBAS, fino);
    return encimar(derrape, bombas);
}

fn color_del_tablero(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let local = local_de(plano, ANCLA_DEL_TABLERO);
    let fino = pixel / escala();
    if (local.x > 0.95 || local.y > 0.5) {
        return vec4<f32>(0.0);
    }
    let placa = Placa(CENTRO_DEL_TABLERO, MEDIO_DEL_TABLERO, 0.06, COLOR_DE_CABINA, COLOR_DE_COBRE);
    var capa = color_de_placa(local, placa, fino);
    let esquina = MEDIO_DEL_TABLERO - vec2<f32>(0.03);
    capa = encimar(capa, color_de_remache(local, CENTRO_DEL_TABLERO + vec2<f32>(-esquina.x, esquina.y), 0.009, fino));
    capa = encimar(capa, color_de_remache(local, CENTRO_DEL_TABLERO + vec2<f32>(esquina.x, -esquina.y), 0.009, fino));
    capa = encimar(capa, color_del_casco(local, fino));
    capa = encimar(capa, color_del_calor(local, fino));
    capa = encimar(capa, color_de_reserva(local, FILA_DEL_DERRAPE, interfaz.reservas.xy, COLOR_DE_DERRAPE, fino));
    capa = encimar(capa, color_de_reserva(local, FILA_DE_BOMBAS, interfaz.reservas.zw, COLOR_DE_BOMBAS, fino));
    return encimar(capa, color_de_los_iconos_de_reserva(local, fino));
}
