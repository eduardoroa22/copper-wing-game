struct Camara {
    vista_proyeccion: mat4x4<f32>,
    posicion: vec4<f32>,
    luz: vec4<f32>,
    niebla: vec4<f32>,
    pantalla: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camara: Camara;

struct EntradaInstancia {
    @location(0) base_y_radio: vec4<f32>,
    @location(1) eje_y_fase: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) forma: vec4<f32>,
};

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) mundo: vec3<f32>,
    @location(1) @interpolate(flat) base_y_radio: vec4<f32>,
    @location(2) @interpolate(flat) eje_y_fase: vec4<f32>,
    @location(3) @interpolate(flat) color: vec4<f32>,
    @location(4) @interpolate(flat) forma: vec4<f32>,
};

const LARGO_MINIMO: f32 = 0.0001;
const MUESTRAS_MAXIMAS: i32 = 16;
const HOLGURA_DEL_VOLUMEN: f32 = 1.15;
const GANANCIA: f32 = 2.6;
const FRECUENCIA_RADIAL: f32 = 2.2;
const FRECUENCIA_A_LO_LARGO: f32 = 1.4;
const ALCANCE_DE_LA_NIEBLA: f32 = 1.0;

fn base_ortonormal(eje: vec3<f32>) -> mat3x3<f32> {
    let auxiliar = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(eje.y) > 0.9);
    let primero = normalize(cross(auxiliar, eje));
    let segundo = cross(eje, primero);
    return mat3x3<f32>(primero, segundo, eje);
}

@vertex
fn vertice(@builtin(vertex_index) indice: u32, instancia: EntradaInstancia) -> SalidaVertice {
    var esquinas = array<vec3<f32>, 8>(
        vec3<f32>(-1.0, -1.0, 0.0),
        vec3<f32>(1.0, -1.0, 0.0),
        vec3<f32>(1.0, 1.0, 0.0),
        vec3<f32>(-1.0, 1.0, 0.0),
        vec3<f32>(-1.0, -1.0, 1.0),
        vec3<f32>(1.0, -1.0, 1.0),
        vec3<f32>(1.0, 1.0, 1.0),
        vec3<f32>(-1.0, 1.0, 1.0),
    );
    var caras = array<u32, 36>(
        0u, 2u, 1u, 0u, 3u, 2u,
        4u, 5u, 6u, 4u, 6u, 7u,
        0u, 1u, 5u, 0u, 5u, 4u,
        3u, 7u, 6u, 3u, 6u, 2u,
        0u, 4u, 7u, 0u, 7u, 3u,
        1u, 2u, 6u, 1u, 6u, 5u,
    );
    let esquina = esquinas[caras[indice]];
    let largo = max(length(instancia.eje_y_fase.xyz), LARGO_MINIMO);
    let ejes = base_ortonormal(instancia.eje_y_fase.xyz / largo);
    let radio = instancia.base_y_radio.w * HOLGURA_DEL_VOLUMEN;
    let local = vec3<f32>(esquina.x * radio, esquina.y * radio, esquina.z * largo);
    let mundo = instancia.base_y_radio.xyz + ejes * local;
    var salida: SalidaVertice;
    salida.recorte = camara.vista_proyeccion * vec4<f32>(mundo, 1.0);
    salida.mundo = mundo;
    salida.base_y_radio = instancia.base_y_radio;
    salida.eje_y_fase = instancia.eje_y_fase;
    salida.color = instancia.color;
    salida.forma = instancia.forma;
    return salida;
}

fn picadillo(punto: vec3<f32>) -> f32 {
    let mezcla = fract(punto * 0.3183099 + vec3<f32>(0.71, 0.113, 0.419));
    let revuelto = mezcla + dot(mezcla, mezcla.yzx + 19.19);
    return fract((revuelto.x + revuelto.y) * revuelto.z);
}

fn ruido(punto: vec3<f32>) -> f32 {
    let celda = floor(punto);
    let resto = fract(punto);
    let curva = resto * resto * (3.0 - 2.0 * resto);
    let abajo = mix(
        mix(picadillo(celda), picadillo(celda + vec3<f32>(1.0, 0.0, 0.0)), curva.x),
        mix(picadillo(celda + vec3<f32>(0.0, 1.0, 0.0)), picadillo(celda + vec3<f32>(1.0, 1.0, 0.0)), curva.x),
        curva.y,
    );
    let arriba = mix(
        mix(picadillo(celda + vec3<f32>(0.0, 0.0, 1.0)), picadillo(celda + vec3<f32>(1.0, 0.0, 1.0)), curva.x),
        mix(picadillo(celda + vec3<f32>(0.0, 1.0, 1.0)), picadillo(celda + vec3<f32>(1.0, 1.0, 1.0)), curva.x),
        curva.y,
    );
    return mix(abajo, arriba, curva.z);
}

fn tramo_dentro(origen: vec3<f32>, rumbo: vec3<f32>, base: vec3<f32>, eje: vec3<f32>, largo: f32, radio: f32) -> vec2<f32> {
    let desde_la_base = origen - base;
    let rumbo_plano = rumbo - eje * dot(rumbo, eje);
    let desde_plano = desde_la_base - eje * dot(desde_la_base, eje);
    let a = max(dot(rumbo_plano, rumbo_plano), LARGO_MINIMO);
    let b = 2.0 * dot(rumbo_plano, desde_plano);
    let c = dot(desde_plano, desde_plano) - radio * radio;
    let discriminante = b * b - 4.0 * a * c;
    if (discriminante < 0.0) {
        return vec2<f32>(1.0, 0.0);
    }
    let raiz = sqrt(discriminante);
    var tramo = vec2<f32>((-b - raiz) / (2.0 * a), (-b + raiz) / (2.0 * a));
    let altura = dot(desde_la_base, eje);
    let avance = dot(rumbo, eje);
    if (abs(avance) > LARGO_MINIMO) {
        let primero = (0.0 - altura) / avance;
        let segundo = (largo - altura) / avance;
        tramo = vec2<f32>(max(tramo.x, min(primero, segundo)), min(tramo.y, max(primero, segundo)));
    } else if (altura < 0.0 || altura > largo) {
        return vec2<f32>(1.0, 0.0);
    }
    return vec2<f32>(max(tramo.x, 0.0), tramo.y);
}

fn densidad(punto: vec3<f32>, base: vec3<f32>, ejes: mat3x3<f32>, largo: f32, radio: f32, fase: f32, turbulencia: f32) -> f32 {
    let local = transpose(ejes) * (punto - base);
    let paso = clamp(local.z / largo, 0.0, 1.0);
    let ancho = radio * pow(1.0 - paso, 0.65) * (0.75 + 0.25 * smoothstep(0.0, 0.12, paso));
    let lejania = length(local.xy) / max(ancho, LARGO_MINIMO);
    let cuerpo = 1.0 - smoothstep(0.25, 1.0, lejania);
    let apagado = pow(1.0 - paso, 1.6);
    let corriente = vec3<f32>(local.xy * FRECUENCIA_RADIAL / radio, local.z * FRECUENCIA_A_LO_LARGO - fase);
    let grumos = ruido(corriente) * 0.65 + ruido(corriente * 2.1 + 7.3) * 0.35;
    return cuerpo * apagado * mix(1.0, grumos * 1.8, turbulencia);
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let base = entrada.base_y_radio.xyz;
    let radio = entrada.base_y_radio.w;
    let largo = max(length(entrada.eje_y_fase.xyz), LARGO_MINIMO);
    let eje = entrada.eje_y_fase.xyz / largo;
    let origen = camara.posicion.xyz;
    let distancia = max(distance(entrada.mundo, origen), LARGO_MINIMO);
    let rumbo = (entrada.mundo - origen) / distancia;
    let tramo = tramo_dentro(origen, rumbo, base, eje, largo, radio);
    if (tramo.y <= tramo.x) {
        discard;
    }
    let ejes = base_ortonormal(eje);
    let muestras = clamp(i32(entrada.forma.y), 1, MUESTRAS_MAXIMAS);
    let paso = (tramo.y - tramo.x) / f32(muestras);
    var acumulado = 0.0;
    for (var numero = 0; numero < muestras; numero = numero + 1) {
        let punto = origen + rumbo * (tramo.x + paso * (f32(numero) + 0.5));
        acumulado = acumulado + densidad(punto, base, ejes, largo, radio, entrada.eje_y_fase.w, entrada.forma.x);
    }
    let grosor_relativo = paso / radio;
    let fuerza = 1.0 - exp(-acumulado * grosor_relativo * GANANCIA);
    let lejania = clamp(distancia / max(camara.niebla.w * ALCANCE_DE_LA_NIEBLA, LARGO_MINIMO), 0.0, 1.0);
    let niebla = 1.0 - lejania * lejania;
    return entrada.color * fuerza * niebla;
}
