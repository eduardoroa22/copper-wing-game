struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camara: Camara;

struct EntradaInstancia {
    @location(0) centro_y_radio: vec4<f32>,
    @location(1) eje: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) nucleo: vec4<f32>,
};

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) @interpolate(flat) medidas: vec2<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    @location(3) @interpolate(flat) nucleo: vec4<f32>,
    @location(4) @interpolate(flat) niebla: f32,
};

const ARRIBA: vec3<f32> = vec3<f32>(0.0, 1.0, 0.0);
const LARGO_MINIMO: f32 = 0.001;
const CAIDA_DEL_HALO: f32 = 1.5;
const ADELANTO_MAXIMO: f32 = 1.5;
const ALCANCE_DEL_BANCO_DE_NIEBLA: f32 = 140.0;

fn transparencia_por_niebla(distancia: f32, es_luz: bool) -> f32 {
    let banco = select(camara.pantalla.w, 0.0, es_luz);
    let alcance = mix(camara.niebla.w, ALCANCE_DEL_BANCO_DE_NIEBLA, banco);
    let lejania = clamp(distancia / alcance, 0.0, 1.0);
    return 1.0 - lejania * lejania;
}

fn direccion_en_el_suelo(eje: vec3<f32>) -> vec3<f32> {
    let plano = vec3<f32>(eje.x, 0.0, eje.z);
    let largo = length(plano);
    if (largo > LARGO_MINIMO) {
        return plano / largo;
    }
    return vec3<f32>(1.0, 0.0, 0.0);
}

@vertex
fn vertice(@builtin(vertex_index) indice: u32, instancia: EntradaInstancia) -> SalidaVertice {
    let centro = instancia.centro_y_radio.xyz;
    let radio = instancia.centro_y_radio.w;
    let distancia = distance(camara.posicion.xyz, centro);
    let hacia_camara = (camara.posicion.xyz - centro) / max(distancia, LARGO_MINIMO);
    let adelanto = min(min(radio, distancia * 0.5), ADELANTO_MAXIMO);
    let encogimiento = (distancia - adelanto) / max(distancia, LARGO_MINIMO);
    let esta_en_el_suelo = instancia.eje.w > 0.5;
    let eje_visible = instancia.eje.xyz - hacia_camara * dot(instancia.eje.xyz, hacia_camara);
    var largo = length(eje_visible);
    var direccion = normalize(cross(ARRIBA, hacia_camara));
    if (largo > LARGO_MINIMO) {
        direccion = eje_visible / largo;
    }
    var lado = normalize(cross(hacia_camara, direccion));
    var adelanto_real = adelanto;
    var encogimiento_real = encogimiento;
    if (esta_en_el_suelo) {
        largo = length(instancia.eje.xz);
        direccion = direccion_en_el_suelo(instancia.eje.xyz);
        lado = cross(direccion, ARRIBA);
        adelanto_real = 0.0;
        encogimiento_real = 1.0;
    }
    var esquinas = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, 1.0),
    );
    let esquina = esquinas[indice];
    let local = vec2<f32>(esquina.x * (largo + radio), esquina.y * radio);
    let plano = direccion * local.x + lado * local.y;
    let mundo = centro + hacia_camara * adelanto_real + plano * encogimiento_real;
    var salida: SalidaVertice;
    salida.recorte = camara.vista_proyeccion * vec4<f32>(mundo, 1.0);
    salida.local = local;
    salida.medidas = vec2<f32>(largo, radio);
    salida.color = instancia.color;
    salida.nucleo = instancia.nucleo;
    salida.niebla = transparencia_por_niebla(distancia, instancia.nucleo.a > 0.0);
    return salida;
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let largo = entrada.medidas.x;
    let radio = entrada.medidas.y;
    let desde_el_eje = vec2<f32>(max(abs(entrada.local.x) - largo, 0.0), entrada.local.y);
    let distancia = length(desde_el_eje) / radio;
    let caida = clamp(1.0 - distancia, 0.0, 1.0);
    let halo = pow(caida, CAIDA_DEL_HALO);
    let tamanio_del_nucleo = entrada.nucleo.a;
    let nucleo = 1.0 - smoothstep(tamanio_del_nucleo * 0.55, tamanio_del_nucleo, distancia);
    let fuerza_del_nucleo = select(0.0, nucleo, tamanio_del_nucleo > 0.0);
    let color = entrada.color.rgb * halo * (1.0 - fuerza_del_nucleo)
        + entrada.nucleo.rgb * fuerza_del_nucleo;
    let cobertura = max(entrada.color.a * halo, fuerza_del_nucleo);
    return vec4<f32>(color, cobertura) * entrada.niebla;
}
