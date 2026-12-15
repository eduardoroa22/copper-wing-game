const ALTURA_DEL_HORIZONTE: f32 = 0.08;
const COLOR_CENIT: vec3<f32> = vec3<f32>(0.02, 0.17, 0.21);
const COLOR_VERDE_AGUA: vec3<f32> = vec3<f32>(0.12, 0.45, 0.42);
const COLOR_ABISMO: vec3<f32> = vec3<f32>(0.03, 0.10, 0.13);
const COLOR_SOL: vec3<f32> = vec3<f32>(1.0, 0.82, 0.50);
const HORIZONTE_DE_TORMENTA: vec3<f32> = vec3<f32>(0.42, 0.20, 0.16);
const VERDE_AGUA_DE_TORMENTA: vec3<f32> = vec3<f32>(0.22, 0.23, 0.26);
const CENIT_DE_TORMENTA: vec3<f32> = vec3<f32>(0.06, 0.06, 0.09);
const ABISMO_DE_TORMENTA: vec3<f32> = vec3<f32>(0.04, 0.035, 0.05);
const SOL_DE_TORMENTA: vec3<f32> = vec3<f32>(1.0, 0.35, 0.20);
const APAGON_DEL_SOL_EN_TORMENTA: f32 = 0.85;
const COLOR_DEL_BANCO_DE_NIEBLA: vec3<f32> = vec3<f32>(0.50, 0.60, 0.24);
const ESPESOR_DEL_BANCO_DE_NIEBLA: f32 = 0.55;
const ACERO_DEL_HORNO: vec3<f32> = vec3<f32>(0.06, 0.012, 0.012);
const ROJO_DEL_HORNO: vec3<f32> = vec3<f32>(0.24, 0.035, 0.02);
const ABERTURA_DEL_HORNO: f32 = 5.0;

fn color_del_horno(pantalla: vec2<f32>, aspecto: f32) -> vec3<f32> {
    let distancia = length(vec2<f32>(pantalla.x * aspecto, pantalla.y));
    let banda = mix(ACERO_DEL_HORNO, ROJO_DEL_HORNO, 1.0 - smoothstep(0.45, 1.3, distancia));
    return mix(banda, camara.niebla.rgb, exp(-distancia * distancia * ABERTURA_DEL_HORNO));
}

fn enderezar(punto: vec2<f32>) -> vec2<f32> {
    let coseno = cos(camara.cielo.z);
    let seno = sin(camara.cielo.z);
    let girado = vec2<f32>(punto.x * coseno - punto.y * seno, punto.x * seno + punto.y * coseno);
    return vec2<f32>(girado.x, girado.y + camara.cielo.y);
}

fn color_del_cielo(pantalla: vec2<f32>) -> vec3<f32> {
    let tormenta = camara.pantalla.z;
    let banco = camara.pantalla.w;
    let horizonte = mix(camara.niebla.rgb, HORIZONTE_DE_TORMENTA, tormenta);
    let verde_agua = mix(COLOR_VERDE_AGUA, VERDE_AGUA_DE_TORMENTA, tormenta);
    let cenit = mix(COLOR_CENIT, CENIT_DE_TORMENTA, tormenta);
    let abismo = mix(COLOR_ABISMO, ABISMO_DE_TORMENTA, tormenta);
    let sol = mix(COLOR_SOL, SOL_DE_TORMENTA, tormenta) * (1.0 - APAGON_DEL_SOL_EN_TORMENTA * tormenta);
    let aspecto = camara.pantalla.x / camara.pantalla.y;
    let derecho = enderezar(vec2<f32>(pantalla.x * aspecto, pantalla.y));
    let altura = derecho.y - ALTURA_DEL_HORIZONTE;
    let subida = smoothstep(0.0, 0.55, altura);
    let cumbre = smoothstep(0.45, 1.0, altura);
    let bajada = smoothstep(0.0, 0.9, -altura);
    var color = mix(horizonte, verde_agua, subida);
    color = mix(color, cenit, cumbre);
    color = mix(color, abismo, bajada);
    let hacia_el_sol = vec2<f32>(derecho.x - camara.cielo.x, altura * 1.6);
    let resplandor = exp(-dot(hacia_el_sol, hacia_el_sol) * 2.2) * camara.cielo.w;
    color = color + sol * resplandor * 0.38;
    let exterior = mix(color, COLOR_DEL_BANCO_DE_NIEBLA, ESPESOR_DEL_BANCO_DE_NIEBLA * banco);
    return mix(exterior, color_del_horno(pantalla, aspecto), clamp(camara.luz.w, 0.0, 1.0));
}
