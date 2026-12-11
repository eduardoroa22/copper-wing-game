const COLOR_DEL_FONDO_DEL_RETRATO: vec3<f32> = vec3<f32>(0.06, 0.2, 0.22);
const COLOR_DEL_PANEL: vec4<f32> = vec4<f32>(0.02, 0.045, 0.055, 0.985);
const COLOR_DEL_RESALTADO: vec3<f32> = vec3<f32>(1.0, 0.82, 0.3);
const MEDIO_ALTO_DEL_RESALTADO: f32 = 0.045;

fn placa_del_rectangulo(rectangulo: vec4<f32>, chaflan: f32, relleno: vec4<f32>, borde: vec3<f32>) -> Placa {
    let desde = vec2<f32>(rectangulo.x * aspecto(), rectangulo.y) / escala();
    let hasta = vec2<f32>(rectangulo.z * aspecto(), rectangulo.w) / escala();
    return Placa((desde + hasta) * 0.5, (hasta - desde) * 0.5, chaflan, relleno, borde);
}

fn color_del_retrato(local: vec2<f32>, placa: Placa, animo: vec3<f32>, pixel: f32) -> vec4<f32> {
    let distancia = distancia_a_la_placa(local, placa);
    let altura = clamp((local.y - placa.centro.y) / placa.medio.y * 0.5 + 0.5, 0.0, 1.0);
    let fondo = mix(COLOR_DEL_FONDO_DEL_RETRATO + animo * 0.06, COLOR_VACIO, altura);
    let cuerpo = vec4<f32>(fondo, 0.95 * cobertura(distancia, pixel) * (1.0 - interfaz.radio.x));
    let grosor = max(0.005, pixel);
    let marco = cobertura(abs(distancia - grosor * 0.5) - grosor * 0.5, pixel);
    return encimar(cuerpo, vec4<f32>(animo, marco));
}

fn abrir_hueco_del_retrato(capa: vec4<f32>, local: vec2<f32>, placa: Placa, pixel: f32) -> vec4<f32> {
    let lamina = interfaz.radio.x;
    let hueco = cobertura(distancia_a_la_placa(local, placa), pixel) * lamina;
    let rectangulo = cobertura(distancia_a_caja(local, placa.centro, placa.medio, 0.0), pixel) * lamina;
    let esquinas = max(rectangulo - hueco, 0.0);
    return vec4<f32>(capa.rgb, mix(capa.a * (1.0 - hueco), 1.0, esquinas));
}

fn interferencia_del_retrato(plano: vec2<f32>, local: vec2<f32>, placa: Placa, animo: vec3<f32>, tiempo: f32, pixel: f32) -> vec4<f32> {
    let fuerza = interfaz.radio.y;
    if (fuerza <= 0.0) {
        return vec4<f32>(0.0);
    }
    let pantalla = vec2<f32>(plano.x / aspecto(), plano.y);
    let nieve = nieve_de_interferencia(pantalla, tiempo, fuerza, pixel, animo);
    let capa = encimar(vec4<f32>(COLOR_VACIO, 0.45 * fuerza), nieve);
    let dentro = cobertura(distancia_a_la_placa(local, placa), pixel / escala());
    return vec4<f32>(capa.rgb, capa.a * dentro);
}

fn color_de_la_senial(local: vec2<f32>, caja: Placa, animo: vec3<f32>, tiempo: f32, pixel: f32) -> vec4<f32> {
    let base = caja.centro + caja.medio * vec2<f32>(1.0, -1.0) + vec2<f32>(-0.105, 0.028);
    let indice = floor((local.x - base.x) / 0.02);
    if (indice < 0.0 || indice > 3.0) {
        return vec4<f32>(0.0);
    }
    let alto = 0.012 + indice * 0.009;
    let centro = vec2<f32>(base.x + (indice + 0.5) * 0.02, base.y + alto);
    let barra = cobertura(distancia_a_caja(local, centro, vec2<f32>(0.006, alto), 0.002), pixel);
    let nivel = 2.0 + floor(1.99 * (0.5 + 0.5 * sin(tiempo * 7.0 + sin(tiempo * 3.1) * 2.0)));
    let encendida = step(indice, nivel);
    return vec4<f32>(animo, barra * mix(0.25, 0.95, encendida));
}

fn color_de_la_transmision(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    let tiempo = interfaz.animo.w;
    if (tiempo <= 0.0) {
        return vec4<f32>(0.0);
    }
    let animo = interfaz.animo.rgb;
    let local = plano / escala();
    let fino = pixel / escala();
    let caja = placa_del_rectangulo(interfaz.caja, 0.05, vec4<f32>(0.02, 0.05, 0.06, 0.82), animo);
    let distancia = distancia_a_la_placa(local, caja);
    if (distancia > 0.06) {
        return vec4<f32>(0.0);
    }
    let encendido = 1.0 - smoothstep(0.0, 0.3, tiempo);
    let halo = vec4<f32>(animo, (0.22 + 0.5 * encendido) * (1.0 - smoothstep(0.0, 0.06, distancia)) * step(0.0, distancia));
    let retrato = placa_del_rectangulo(interfaz.retrato, 0.02, vec4<f32>(0.0), animo);
    var capa = abrir_hueco_del_retrato(encimar(halo, color_de_placa(local, caja, fino)), local, retrato, fino);
    let rayas = step(0.5, fract(plano.y / (pixel * 4.0))) * 0.05 * step(distancia, 0.0);
    capa = encimar(capa, vec4<f32>(COLOR_DE_CONTORNO, rayas));
    capa = encimar(capa, color_del_retrato(local, retrato, animo, fino));
    capa = encimar(capa, interferencia_del_retrato(plano, local, retrato, animo, tiempo, pixel));
    capa = encimar(capa, color_de_la_senial(local, caja, animo, tiempo, fino));
    let alarma = step(dot(animo, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.40);
    let rotulo = placa_del_rectangulo(interfaz.placa, 0.025, vec4<f32>(animo * mix(0.8, 0.35, alarma), 0.97), mix(animo, vec3<f32>(1.0), 0.45));
    return encimar(capa, color_de_placa(local, rotulo, fino));
}

fn color_del_resaltado(plano: vec2<f32>, placa: Placa, pixel: f32) -> vec4<f32> {
    if (interfaz.resaltado.y <= 0.0) {
        return vec4<f32>(0.0);
    }
    let centro = vec2<f32>(placa.centro.x, interfaz.resaltado.x);
    let ancho = placa.medio.x - 0.07;
    let banda = distancia_a_caja(plano, centro, vec2<f32>(ancho, MEDIO_ALTO_DEL_RESALTADO), 0.01);
    let desvanecido = 1.0 - smoothstep(0.35, 1.0, abs(plano.x - centro.x) / ancho);
    let fondo = vec4<f32>(COLOR_DEL_RESALTADO, 0.12 * desvanecido * cobertura(banda, pixel));
    let lado = vec2<f32>(abs(plano.x - centro.x), plano.y - centro.y);
    let punta = vec2<f32>(ancho - 0.012, 0.0);
    let arriba = distancia_al_trazo(lado, punta + vec2<f32>(0.022, 0.026), punta);
    let abajo = distancia_al_trazo(lado, punta, punta + vec2<f32>(0.022, -0.026));
    let flecha = cobertura(min(arriba, abajo) - 0.006, pixel);
    return encimar(fondo, vec4<f32>(COLOR_DEL_RESALTADO, flecha));
}

fn color_del_panel(plano: vec2<f32>, pixel: f32) -> vec4<f32> {
    if (interfaz.panel.z <= 0.0) {
        return vec4<f32>(0.0);
    }
    let placa = Placa(interfaz.panel.xy, interfaz.panel.zw, 0.07, COLOR_DEL_PANEL, COLOR_DE_COBRE);
    var capa = color_de_placa(plano, placa, pixel);
    let esquina = placa.medio - vec2<f32>(0.035);
    capa = encimar(capa, color_de_remache(plano, placa.centro + vec2<f32>(-esquina.x, esquina.y), 0.011, pixel));
    capa = encimar(capa, color_de_remache(plano, placa.centro + vec2<f32>(esquina.x, -esquina.y), 0.011, pixel));
    return encimar(capa, color_del_resaltado(plano, placa, pixel));
}
