@vertex
fn vertice_reflejado(entrada: EntradaVertice) -> SalidaVertice {
    var salida = colocar(entrada);
    salida.mundo.y = 2.0 * camara.agua.x - salida.mundo.y;
    salida.normal.y = -salida.normal.y;
    salida.recorte = camara.vista_proyeccion * vec4<f32>(salida.mundo, 1.0);
    return salida;
}

@fragment
fn fragmento_reflejado(entrada: SalidaVertice) -> @location(0) vec4<f32> {
    if (entrada.mundo.y > camara.agua.x) {
        discard;
    }
    return pintar(entrada);
}
