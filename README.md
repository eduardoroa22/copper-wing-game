# Ala de Cobre · Copper Wing

Juego de naves en 3D para PC, de código abierto, escrito en **Rust sin motor**: nada de Unity, Unreal ni
Godot, solo el lenguaje y librerías gráficas. Pilotas a **Ro**, una mecánica de granja que armó su nave
**Cobre** con piezas de tractor, junto a **Brújula**, su copiloto robot, para defender los campos de
**La Cosechadora** y sus drones.

Se construye en público, episodio a episodio, en el canal de YouTube
[Eduardo Roa | Creo con IA](https://www.youtube.com/@EduaroRoaUpwork): un desarrollador + IA.

> Estado: **en desarrollo inicial**. Todavía no es jugable.

## Plataformas

- Windows y Linux (primero), con Microsoft Store como destino.
- Android (Google Play) más adelante.

## Tecnología

| Parte | Herramienta |
|---|---|
| Lenguaje | Rust (edición 2024) |
| Gráficos | wgpu (Vulkan, DirectX 12, Metal) y sombreadores WGSL |
| Ventana y entrada | winit |
| Matemática | glam |
| Modelos 3D | glTF / GLB |
| Audio | kira |

## Compilar y ejecutar

Necesitas [Rust](https://rustup.rs) estable.

```sh
cargo run --release
```

## Convenciones del código

- **Sin comentarios** en ningún archivo de código: el código se explica con nombres claros.
- **Máximo 300 líneas** por archivo.
- Nombres propios (funciones, variables, constantes, tipos, módulos y carpetas) **en español, sin tildes
  ni eñes**; lo que pertenece a Rust y a las librerías sigue en inglés.
- Programación orientada a objetos (structs, `impl`, traits) y procedimientos reutilizables.

Antes de enviar cambios:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p verificador
```

`verificador` revisa todo el repositorio y falla si encuentra comentarios, archivos de más de 300 líneas
o nombres con caracteres no ASCII.

## Estructura

```
codigo/                     código del juego
recursos/modelos/           modelos 3D listos para el juego (GLB)
herramientas/verificador/   comprobador de convenciones
herramientas/blender/       optimizador de modelos para Blender
```

### Modelos 3D

Los modelos salen de Tripo AI con millones de triángulos. `herramientas/blender/optimizar_modelos.py`
los deja listos para el juego: reduce la malla, crea UV nuevas, hornea el color del original en una
textura de 2048 px y exporta GLB.

```sh
blender -b --factory-startup -P herramientas/blender/optimizar_modelos.py -- carpeta_originales recursos/modelos
```

## Licencia

El código tiene doble licencia, a tu elección:

- [MIT](LICENSE-MIT)
- [Apache 2.0](LICENSE-APACHE)

Puedes usarlo, copiarlo, modificarlo, distribuirlo y venderlo, también en proyectos comerciales,
conservando el aviso de licencia.

Las contribuciones que envíes se publican bajo esas mismas dos licencias, salvo que digas lo contrario.

### Gráficos y modelos 3D

Los modelos, texturas y animaciones de `recursos/` se publican bajo
[Creative Commons Atribución 4.0 (CC BY 4.0)](LICENSE-RECURSOS): puedes usarlos, modificarlos y
venderlos, también en proyectos comerciales, citando «Ala de Cobre / Copper Wing, de Eduardo Roa».

Son contenido **generado con IA**: modelos de [Tripo AI](https://www.tripo3d.ai) con suscripción de pago,
a partir de arte conceptual creado con Gemini. Tripo reconoce estos modelos como propiedad del usuario y
permite distribuirlos y usarlos comercialmente. Según el país, una obra generada con IA puede no tener
protección de derechos de autor; la licencia se ofrece en la medida en que la haya.
