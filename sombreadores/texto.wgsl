struct EntradaVertice {
    @location(0) posicion: vec2<f32>,
    @location(1) color: vec4<f32>,
};

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vertice(entrada: EntradaVertice) -> SalidaVertice {
    var salida: SalidaVertice;
    salida.recorte = vec4<f32>(entrada.posicion, 0.0, 1.0);
    salida.color = entrada.color;
    return salida;
}

@fragment
fn fragmento(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    return entrada.color;
}
