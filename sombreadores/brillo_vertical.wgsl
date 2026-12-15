@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    return difuminar(entrada.coordenada, vec2<f32>(0.0, 1.0));
}
