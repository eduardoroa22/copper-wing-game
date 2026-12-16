# Ala de Cobre · Copper Wing

Juego de naves en 3D para PC, de código abierto, escrito en **Rust sin motor**: nada de Unity, Unreal ni
Godot, solo el lenguaje y librerías gráficas. Pilotas a **Ro**, una mecánica de granja que armó su nave
**Cobre** con piezas de tractor, junto a **Brújula**, su copiloto robot, para defender los campos de
**La Cosechadora** y sus drones.

Se construye en público, episodio a episodio, en el canal de YouTube
[Eduardo Roa | Creo con IA](https://www.youtube.com/@EduaroRoaUpwork): un desarrollador + IA.

> Estado: **corte vertical en curso**. El prototipado terminó con el prototipo 16 y ahora el nivel 1 se
> lleva a calidad final. Ya se juega de principio a fin, con cinemática, título con menú, opciones de
> volumen, pantalla completa y calidad gráfica, pausa, récord y soporte de mando. Tiene tablero de
> cabina, radio con los retratos de Ro y Brújula, siluetas con borde y resplandores para leer el combate,
> y un escenario con modelos pintados a mano: terrazas flotantes, silos, Espantapájaros, Fumigadores,
> semillas doradas, el Trillador y La Cosechadora.

## Plataformas

- Windows y Linux (primero). La versión para Windows está publicada, gratis, en
  [Microsoft Store](https://apps.microsoft.com/detail/9P5RM6C8GP50).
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

### Controles

| Teclado | Mando | Acción |
|---|---|---|
| W A S D o flechas | Palanca izquierda o cruceta | Mover la nave |
| Espacio (tocar) | A | Ráfaga de tres láseres; en los menús, aceptar |
| Espacio (mantener) | A (mantener) | Tiro cargado teledirigido |
| Mayús (mantener) | Gatillos traseros | Turbo |
| Q / E | Botones superiores | Derrape lateral a izquierda o derecha |
| Doble Q / E | Doble botón superior | Sacacorchos: desvía tiros y gasta las dos cargas de derrape |
| C | Y | Media vuelta, solo en campo abierto |
| F | B | Bomba semilla |
| V | Pulsar la palanca derecha | Misiles |
| G | Pulsar la palanca izquierda | Drones |
| Enter | A | Empezar, seguir y volver a volar |
| W / S o flechas | Cruceta | Elegir en los menús |
| A / D o flechas | Cruceta | Cambiar volumen y calidad en las opciones |
| Esc | Start / Select | Pausa; en el título, salir (Select) |
| F11 | | Pantalla completa |

### Hangar

Las semillas doradas que recoges se guardan entre partidas. En el hangar, desde el título, las cambias por naves nuevas, cada una con su cañón, sus misiles y sus drones.

### Calidad gráfica

El juego elige solo un nivel según la tarjeta gráfica (**automática**) y se puede fijar otro en las
opciones; la elección se guarda.

| Nivel | Resolución interna | Antialiasing | Detalle |
|---|---|---|---|
| Bajo | 70 % | No | Menos silos, chispas y niebla más cercana |
| Medio | 85 % | 4 muestras | Algo menos de silos y chispas |
| Alto | 100 % | 4 muestras | Completo |
| Ultra | Hasta 4K, como máximo el doble | 4 muestras | Completo |

La automática da Alto a las tarjetas dedicadas (Medio si solo hay OpenGL), Medio a las integradas (Bajo
con OpenGL) y Bajo a las virtuales o por software. Para probar, `COPPER_WING_CALIDAD` (`bajo`,
`medio`, `alto` o `ultra`) fuerza un nivel y `COPPER_WING_ADAPTADOR=software` usa la tarjeta por software.

### Música

La música no se distribuye en el repositorio. El juego busca tres temas en `recursos/musica`:
`tema_de_vuelo.ogg` (portada, mapa y Verdeluz), `tema_de_aguamansa.ogg` (Aguamansa) y `tema_de_la_drenadora.ogg`
(su jefe). Los reproduce en bucle y pasa de uno a otro con un fundido. Si falta uno, sigue el que estaba
sonando; sin ninguno, suena solo con los efectos.

### Efectos de sonido

Los efectos de `recursos/sonidos` se generan con [MOSS-SoundEffect v2.0](https://huggingface.co/OpenMOSS-Team/MOSS-SoundEffect-v2.0)
(Apache 2.0) en Google Colab. El cuaderno `herramientas/sonidos/efectos_de_sonido.ipynb` instala el modelo y
guarda varias tomas de cada pedido; de ahí se elige, recorta y nivela cada archivo. El juego no sintetiza sonidos:
qué efecto acompaña a cada suceso está en `codigo/juego/catalogo_de_sonidos.rs`.

### Ensayo de dificultad

Las reglas del juego corren sin ventana, así que un piloto automático puede jugar partidas simuladas y
dar un informe de cuánto dura, qué lo golpea y si vence a los jefes:

```sh
cargo test -p copper-wing ensayo_de_dificultad -- --ignored --nocapture
```

### Hitos

Cada hito queda marcado con una etiqueta de git para poder volver a ese punto y ejecutarlo:

| Etiqueta | Qué muestra |
|---|---|
| `prototipo-01` | Motor base: ventana, render con wgpu, modelos GLB, cámara, teclado y cielo |
| `prototipo-02` | Vuelo libre, silos que se esquivan, choques, casco, aviso de borde y turbo |
| `prototipo-03` | Láser con sobrecalentamiento, oleadas de Segadores, silos que se rompen y chispas |
| `prototipo-04` | Efectos de sonido generados por código, puntaje y mejor puntaje en pantalla |
| `prototipo-05` | El Trillador como jefe intermedio, con barra de vida, y música de fondo |
| `prototipo-06` | La Cosechadora como jefe final de tres fases y lluvia de semillas doradas |
| `prototipo-07` | Cinemática de inicio con diálogos, texto en pantalla y título |
| `prototipo-08` | Derrape lateral con chispas y bomba semilla con enredaderas que atrapan |
| `prototipo-09` | Bidones de combustible, semillas doradas y avisos de Brújula durante el vuelo |
| `prototipo-10` | Dificultad ajustada con un ensayo de pilotos automáticos sobre la simulación |
| `prototipo-11` | Nivel 1 completo: tres sectores, tutorial de Brújula, túnel de Los Silos y final |
| `prototipo-12` | Pantalla de título, pausa, reaparición por sector y mejor puntaje guardado |
| `prototipo-13` | Terrazas de cultivo, Espantapájaros y Fumigadores; nivel más largo |
| `prototipo-14` | Retratos de Ro y Brújula en las transmisiones y soporte de mando |
| `prototipo-15` | Antialiasing multimuestra, estela teal de Cobre y motor que reacciona al vuelo |
| `prototipo-16` | Menú en el título y opciones de volumen y pantalla completa guardadas |

```sh
git checkout prototipo-01
cargo run --release
```

### Paquete para Microsoft Store

`herramientas/tienda/empaquetar.ps1` compila el juego y deja el paquete MSIX sin firmar en `target/tienda/`.
Necesita Windows, Python, los tres temas de `recursos/musica` y las herramientas `makeappx` y
`makepri` del SDK de Windows:

```powershell
./herramientas/tienda/empaquetar.ps1 -HerramientasDeWindows "C:\ruta\del\sdk\bin\x64"
```

La identidad de `herramientas/tienda/manifiesto.xml` es la de la ficha oficial; para publicar una versión
propia hay que cambiarla.

El juego no se conecta a internet ni recopila datos:
[política de privacidad](https://eduardoroa.codes/ala-de-cobre/privacy).

## Estructura

```
codigo/principal.rs         punto de entrada
codigo/motor/               ventana, render con wgpu, modelos, cámara, entrada y tiempo
codigo/juego/               la nave, los silos y la partida
codigo/utilidades/          funciones puras reutilizables
sombreadores/               sombreadores WGSL
recursos/modelos/           modelos 3D listos para el juego (GLB)
recursos/iconos/            icono de la ventana
herramientas/tienda/        paquete para Microsoft Store
herramientas/               utilidades de desarrollo
```

## Licencia

El código tiene doble licencia, a tu elección:

- [MIT](LICENSE-MIT)
- [Apache 2.0](LICENSE-APACHE)

Puedes usarlo, copiarlo, modificarlo, distribuirlo y venderlo, también en proyectos comerciales,
conservando el aviso de licencia.

Las contribuciones que envíes se publican bajo esas mismas dos licencias, salvo que digas lo contrario.

### Gráficos, modelos 3D y efectos de sonido

Los modelos, texturas, animaciones y efectos de sonido de `recursos/` se publican bajo
[Creative Commons Atribución 4.0 (CC BY 4.0)](LICENSE-RECURSOS): puedes usarlos, modificarlos y
venderlos, también en proyectos comerciales, citando «Ala de Cobre / Copper Wing, de Eduardo Roa».

La música no entra en esa licencia: se creó con Google Flow Music y solo se distribuye como parte del juego.
