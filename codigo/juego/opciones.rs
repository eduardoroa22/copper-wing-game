use glam::Vec2;

use crate::motor::{Entrada, Escena, Tecla, Texto, guardar_texto, leer_texto};

const ARCHIVO_DE_OPCIONES: &str = "opciones.txt";
const NIVEL_MAXIMO: u32 = 10;
const NIVEL_INICIAL: u32 = 8;
const RENGLONES: usize = 4;
const TECLAS_ARRIBA: [Tecla; 2] = [Tecla::KeyW, Tecla::ArrowUp];
const TECLAS_ABAJO: [Tecla; 2] = [Tecla::KeyS, Tecla::ArrowDown];
const TECLAS_IZQUIERDA: [Tecla; 2] = [Tecla::KeyA, Tecla::ArrowLeft];
const TECLAS_DERECHA: [Tecla; 2] = [Tecla::KeyD, Tecla::ArrowRight];
const TECLAS_PARA_ACEPTAR: [Tecla; 2] = [Tecla::Enter, Tecla::Space];
const COLOR_DEL_TITULO: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const COLOR_ELEGIDO: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const COLOR_NORMAL: [f32; 4] = [0.95, 0.92, 0.82, 0.8];
const COLOR_DE_AYUDA: [f32; 4] = [0.85, 0.85, 0.85, 0.8];
const AYUDA: &str = "W / S: ELEGIR · A / D: CAMBIAR · ESC: VOLVER";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cambio {
    Nada,
    Volumenes,
    PantallaCompleta(bool),
    Volver,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Opciones {
    pub musica: u32,
    pub efectos: u32,
    pub pantalla_completa: bool,
    seleccion: usize,
}

fn alguna(entrada: &Entrada, teclas: &[Tecla]) -> bool {
    teclas.iter().any(|tecla| entrada.fue_pulsada(*tecla))
}

impl Opciones {
    pub fn cargar() -> Self {
        leer_texto(ARCHIVO_DE_OPCIONES)
            .map_or_else(Self::por_defecto, |texto| Self::desde_texto(&texto))
    }

    pub fn guardar(&self) -> bool {
        guardar_texto(ARCHIVO_DE_OPCIONES, &self.a_texto()).is_ok()
    }

    pub fn nivel_de_musica(&self) -> f32 {
        self.musica as f32 / NIVEL_MAXIMO as f32
    }

    pub fn nivel_de_efectos(&self) -> f32 {
        self.efectos as f32 / NIVEL_MAXIMO as f32
    }

    pub fn actualizar(&mut self, entrada: &Entrada) -> Cambio {
        if entrada.fue_pulsada(Tecla::Escape) {
            return Cambio::Volver;
        }
        if alguna(entrada, &TECLAS_ARRIBA) {
            self.seleccion = (self.seleccion + RENGLONES - 1) % RENGLONES;
        }
        if alguna(entrada, &TECLAS_ABAJO) {
            self.seleccion = (self.seleccion + 1) % RENGLONES;
        }
        if alguna(entrada, &TECLAS_IZQUIERDA) {
            return self.cambiar(-1);
        }
        if alguna(entrada, &TECLAS_DERECHA) {
            return self.cambiar(1);
        }
        if alguna(entrada, &TECLAS_PARA_ACEPTAR) {
            return match self.seleccion {
                2 => self.cambiar(1),
                3 => Cambio::Volver,
                _ => Cambio::Nada,
            };
        }
        Cambio::Nada
    }

    pub fn escribir(&self, escena: &mut Escena) {
        let pantalla = if self.pantalla_completa { "SÍ" } else { "NO" };
        let renglones = [
            format!("MÚSICA   < {:>2} >", self.musica),
            format!("EFECTOS  < {:>2} >", self.efectos),
            format!("PANTALLA COMPLETA  < {pantalla} >"),
            "VOLVER".to_string(),
        ];
        escena.escribir(Texto::centrado(
            "OPCIONES",
            Vec2::new(0.0, 0.3),
            0.1,
            COLOR_DEL_TITULO,
        ));
        for (numero, renglon) in renglones.iter().enumerate() {
            let color = if numero == self.seleccion {
                COLOR_ELEGIDO
            } else {
                COLOR_NORMAL
            };
            let altura = 0.08 - numero as f32 * 0.12;
            if numero == self.seleccion {
                escena.interfaz.resaltar_renglon(altura, 0.055);
            }
            escena.escribir(Texto::centrado(
                renglon,
                Vec2::new(0.0, altura),
                0.055,
                color,
            ));
        }
        escena.escribir(Texto::centrado(
            AYUDA,
            Vec2::new(0.0, -0.55),
            0.035,
            COLOR_DE_AYUDA,
        ));
    }

    fn por_defecto() -> Self {
        Self {
            musica: NIVEL_INICIAL,
            efectos: NIVEL_INICIAL,
            pantalla_completa: false,
            seleccion: 0,
        }
    }

    fn desde_texto(texto: &str) -> Self {
        let mut opciones = Self::por_defecto();
        for (clave, valor) in texto.lines().filter_map(|linea| linea.split_once('=')) {
            let valor = valor.trim();
            match clave.trim() {
                "musica" => opciones.musica = leer_nivel(valor, opciones.musica),
                "efectos" => opciones.efectos = leer_nivel(valor, opciones.efectos),
                "pantalla_completa" => opciones.pantalla_completa = valor == "si",
                _ => {}
            }
        }
        opciones
    }

    fn a_texto(&self) -> String {
        let pantalla = if self.pantalla_completa { "si" } else { "no" };
        format!(
            "musica={}\nefectos={}\npantalla_completa={pantalla}\n",
            self.musica, self.efectos
        )
    }

    fn cambiar(&mut self, paso: i32) -> Cambio {
        let ajustar = |nivel: u32| nivel.saturating_add_signed(paso).min(NIVEL_MAXIMO);
        match self.seleccion {
            0 => self.musica = ajustar(self.musica),
            1 => self.efectos = ajustar(self.efectos),
            2 => {
                self.pantalla_completa = !self.pantalla_completa;
                return Cambio::PantallaCompleta(self.pantalla_completa);
            }
            _ => return Cambio::Nada,
        }
        Cambio::Volumenes
    }
}

fn leer_nivel(valor: &str, respaldo: u32) -> u32 {
    valor
        .parse::<u32>()
        .map_or(respaldo, |nivel| nivel.min(NIVEL_MAXIMO))
}

#[cfg(test)]
mod pruebas {
    use super::{Cambio, NIVEL_INICIAL, NIVEL_MAXIMO, Opciones};
    use crate::motor::{Entrada, Tecla};

    fn pulsar(opciones: &mut Opciones, tecla: Tecla) -> Cambio {
        let mut entrada = Entrada::default();
        entrada.pulsar(tecla);
        opciones.actualizar(&entrada)
    }

    #[test]
    fn lo_guardado_se_vuelve_a_leer_igual() {
        let mut opciones = Opciones::por_defecto();
        opciones.musica = 3;
        opciones.pantalla_completa = true;
        assert_eq!(Opciones::desde_texto(&opciones.a_texto()), opciones);
    }

    #[test]
    fn un_archivo_roto_deja_los_valores_por_defecto() {
        let opciones = Opciones::desde_texto("musica=mucha\nefectos=99\nbasura");
        assert_eq!(opciones.musica, NIVEL_INICIAL);
        assert_eq!(opciones.efectos, NIVEL_MAXIMO);
    }

    #[test]
    fn el_menu_cambia_volumenes_sin_salirse_y_alterna_la_pantalla() {
        let mut opciones = Opciones::por_defecto();
        for _ in 0..5 {
            pulsar(&mut opciones, Tecla::KeyD);
        }
        assert_eq!(opciones.musica, NIVEL_MAXIMO);
        pulsar(&mut opciones, Tecla::ArrowDown);
        assert_eq!(pulsar(&mut opciones, Tecla::KeyA), Cambio::Volumenes);
        assert_eq!(opciones.efectos, NIVEL_INICIAL - 1);
        pulsar(&mut opciones, Tecla::ArrowDown);
        assert_eq!(
            pulsar(&mut opciones, Tecla::Enter),
            Cambio::PantallaCompleta(true)
        );
        pulsar(&mut opciones, Tecla::ArrowDown);
        assert_eq!(pulsar(&mut opciones, Tecla::Enter), Cambio::Volver);
        assert_eq!(pulsar(&mut opciones, Tecla::Escape), Cambio::Volver);
    }
}
