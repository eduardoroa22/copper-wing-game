@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    return textureSample(imagen, muestreador, entrada.coordenada) * entrada.ajustes.x;
}
