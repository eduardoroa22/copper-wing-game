struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
    cielo: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camara: Camara;

const NEBLINA_BASE: f32 = 0.08;
const NEBLINA_DE_LA_SOMBRA: f32 = 0.22;
const NEBLINA_DEL_BORDE: f32 = 0.2;
const NEBLINA_DE_LA_BAJURA: f32 = 0.25;
const NEBLINA_DE_TORMENTA: f32 = 0.45;
const NEBLINA_MAXIMA: f32 = 0.92;
const GRIS_DE_TORMENTA: f32 = 0.55;
const APAGON_DE_TORMENTA: f32 = 0.75;
const APAGON_DEL_BANCO: f32 = 0.6;
const BORDE_DEL_DISCO: f32 = 0.97;
const LUMINANCIA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

fn neblina_del_astro(luminancia: f32, distancia: f32, altura: f32) -> f32 {
    let sombra = 1.0 - smoothstep(0.03, 0.3, luminancia);
    let borde = smoothstep(0.6, 1.0, distancia);
    let bajura = 1.0 - smoothstep(ALTURA_DEL_HORIZONTE, 0.9, altura);
    let clima = camara.pantalla.z * NEBLINA_DE_TORMENTA + camara.pantalla.w * ESPESOR_DEL_BANCO_DE_NIEBLA;
    let total = NEBLINA_BASE + sombra * NEBLINA_DE_LA_SOMBRA + borde * NEBLINA_DEL_BORDE
        + bajura * NEBLINA_DE_LA_BAJURA + clima;
    return clamp(total, 0.0, NEBLINA_MAXIMA);
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let muestra = textureSample(imagen, muestreador, entrada.coordenada);
    let distancia = length(entrada.local - vec2<f32>(0.5)) * 2.0;
    let circulo = 1.0 - smoothstep(BORDE_DEL_DISCO, 1.0, distancia);
    let mascara = select(circulo, 1.0, entrada.ajustes.y > 0.5);
    let recto = muestra.rgb / max(muestra.a, 0.0001);
    let luminancia = dot(recto, LUMINANCIA);
    let tormenta = camara.pantalla.z;
    let apagado = mix(recto, vec3<f32>(luminancia * GRIS_DE_TORMENTA), tormenta);
    let neblina = neblina_del_astro(luminancia, distancia, entrada.pantalla.y);
    let color = mix(apagado, color_del_cielo(entrada.pantalla), neblina);
    let interior = clamp(camara.luz.w, 0.0, 1.0);
    let visible = entrada.ajustes.x * (1.0 - interior) * (1.0 - APAGON_DE_TORMENTA * tormenta)
        * (1.0 - APAGON_DEL_BANCO * camara.pantalla.w);
    let opacidad = muestra.a * mascara * visible;
    return vec4<f32>(color * opacidad, opacidad);
}
