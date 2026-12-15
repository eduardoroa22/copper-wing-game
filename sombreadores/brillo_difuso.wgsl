fn difuminar(coordenada: vec2<f32>, eje: vec2<f32>) -> vec4<f32> {
    let paso = eje / vec2<f32>(textureDimensions(imagen));
    let centro = textureSample(imagen, muestreador, coordenada).rgb * 0.2270270;
    let cerca = (textureSample(imagen, muestreador, coordenada + paso * 1.3846154).rgb
        + textureSample(imagen, muestreador, coordenada - paso * 1.3846154).rgb) * 0.3162162;
    let lejos = (textureSample(imagen, muestreador, coordenada + paso * 3.2307692).rgb
        + textureSample(imagen, muestreador, coordenada - paso * 3.2307692).rgb) * 0.0702703;
    return vec4<f32>(centro + cerca + lejos, 1.0);
}
