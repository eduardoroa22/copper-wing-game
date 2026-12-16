const ALCANCE_DEL_BANCO_DE_NIEBLA: f32 = 140.0;
const INICIO_DE_LA_NIEBLA: f32 = 50.0;
const CURVA_DE_LA_NIEBLA: f32 = 1.6;
const PESO_DE_LA_CURVA: f32 = 0.92;
const INICIO_DEL_FUNDIDO: f32 = 1.15;
const FIN_DEL_FUNDIDO: f32 = 1.28;
const INICIO_DE_LA_NIEBLA_INTERIOR: f32 = 20.0;

fn pantalla_de(pixel: vec2<f32>) -> vec2<f32> {
    let tamanio = max(camara.pantalla.xy, vec2<f32>(1.0));
    return vec2<f32>(pixel.x / tamanio.x * 2.0 - 1.0, 1.0 - pixel.y / tamanio.y * 2.0);
}

fn mezcla_de_niebla(distancia: f32) -> f32 {
    let alcance = mix(camara.niebla.w, ALCANCE_DEL_BANCO_DE_NIEBLA, camara.pantalla.w);
    let inicio = mix(INICIO_DE_LA_NIEBLA, INICIO_DE_LA_NIEBLA_INTERIOR, clamp(camara.luz.w, 0.0, 1.0));
    let avance = clamp((distancia - inicio) / max(alcance - inicio, 1.0), 0.0, 1.0);
    let curva = pow(avance, CURVA_DE_LA_NIEBLA);
    let cola = smoothstep(INICIO_DEL_FUNDIDO * alcance, FIN_DEL_FUNDIDO * alcance, distancia);
    return min(PESO_DE_LA_CURVA * curva + (1.0 - PESO_DE_LA_CURVA) * cola, 1.0);
}
