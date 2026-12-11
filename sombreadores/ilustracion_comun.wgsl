@group(1) @binding(0) var imagen: texture_2d<f32>;
@group(1) @binding(1) var muestreador: sampler;

struct EntradaInstancia {
    @location(0) destino: vec4<f32>,
    @location(1) ventana: vec4<f32>,
    @location(2) ajustes: vec4<f32>,
};

struct SalidaVertice {
    @builtin(position) recorte: vec4<f32>,
    @location(0) coordenada: vec2<f32>,
    @location(1) local: vec2<f32>,
    @location(2) pantalla: vec2<f32>,
    @location(3) ajustes: vec4<f32>,
};

fn esquina_del_cuadro(indice: u32) -> vec2<f32> {
    let derecha = indice == 1u || indice == 4u || indice == 5u;
    let arriba = indice == 2u || indice == 3u || indice == 5u;
    return vec2<f32>(select(0.0, 1.0, derecha), select(0.0, 1.0, arriba));
}

@vertex
fn vertice(@builtin(vertex_index) indice: u32, instancia: EntradaInstancia) -> SalidaVertice {
    let esquina = esquina_del_cuadro(indice);
    let pantalla = mix(instancia.destino.xy, instancia.destino.zw, esquina);
    let volteada = vec2<f32>(esquina.x, 1.0 - esquina.y);
    var salida: SalidaVertice;
    salida.recorte = vec4<f32>(pantalla, 0.0, 1.0);
    salida.coordenada = mix(instancia.ventana.xy, instancia.ventana.zw, volteada);
    salida.local = volteada;
    salida.pantalla = pantalla;
    salida.ajustes = instancia.ajustes;
    return salida;
}
