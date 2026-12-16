const UMBRAL: f32 = 0.55;
const PLENO: f32 = 0.9;
const FUERZA: f32 = 0.26;

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    let paso = 1.0 / vec2<f32>(textureDimensions(imagen));
    var suma = vec3<f32>(0.0);
    for (var fila = 0; fila < 2; fila = fila + 1) {
        for (var columna = 0; columna < 2; columna = columna + 1) {
            let salto = (vec2<f32>(f32(columna), f32(fila)) * 2.0 - 1.0) * paso;
            let muestra = textureSample(imagen, muestreador, entrada.coordenada + salto);
            let mayor = max(muestra.r, max(muestra.g, muestra.b));
            suma = suma + muestra.rgb * muestra.a * smoothstep(UMBRAL, PLENO, mayor);
        }
    }
    return vec4<f32>(suma * 0.25 * FUERZA, 1.0);
}
