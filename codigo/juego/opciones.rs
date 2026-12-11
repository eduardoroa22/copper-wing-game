use glam::Vec2;

use crate::motor::{Calidad, Entrada, Escena, Tecla, Texto, guardar_texto, leer_texto};

const ARCHIVO_DE_OPCIONES: &str = "opciones.txt";
const NIVEL_MAXIMO: u32 = 10;
const NIVEL_INICIAL: u32 = 8;
const RENGLONES: usize = 6;
const SEPARACION_DE_RENGLONES: f32 = 0.1;
const TECLAS_ARRIBA: [Tecla; 2] = [Tecla::KeyW, Tecla::ArrowUp];
const TECLAS_ABAJO: [Tecla; 2] = [Tecla::KeyS, Tecla::ArrowDown];
const TECLAS_IZQUIERDA: [Tecla; 2] = [Tecla::KeyA, Tecla::ArrowLeft];
const TECLAS_DERECHA: [Tecla; 2] = [Tecla::KeyD, Tecla::ArrowRight];
const TECLAS_PARA_ACEPTAR: [Tecla; 2] = [Tecla::Enter, Tecla::Space];
const COLOR_DEL_TITULO: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const COLOR_ELEGIDO: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const COLOR_NORMAL: [f32; 4] = [0.95, 0.92, 0.82, 0.8];
const COLOR_DE_AYUDA: [f32; 4] = [0.85, 0.85, 0.85, 0.8];
const CALIDAD_AUTOMATICA: &str = "automatica";
const PREFERENCIAS_DE_CALIDAD: [Option<Calidad>; 5] = [
    None,
    Some(Calidad::Bajo),
    Some(Calidad::Medio),
    Some(Calidad::Alto),
    Some(Calidad::Ultra),
];
const AYUDA: &str = "W / S: ELEGIR · A / D: CAMBIAR · ESC: VOLVER";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cambio {
    Nada,
    Volumenes,
    PantallaCompleta(bool),
    Calidad(Option<Calidad>),
    EfectosDeVelocidad(bool),
    Volver,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Opciones {
    pub musica: u32,
    pub efectos: u32,
    pub pantalla_completa: bool,
    pub calidad: Option<Calidad>,
    pub calidad_en_uso: Option<Calidad>,
    pub efectos_de_velocidad: bool,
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
                2..=4 => self.cambiar(1),
                5 => Cambio::Volver,
                _ => Cambio::Nada,
            };
        }
        Cambio::Nada
    }

    pub fn escribir(&self, escena: &mut Escena) {
        let pantalla = si_o_no(self.pantalla_completa);
        let velocidad = si_o_no(self.efectos_de_velocidad);
        let renglones = [
            format!("MÚSICA   < {:>2} >", self.musica),
            format!("EFECTOS  < {:>2} >", self.efectos),
            format!("PANTALLA COMPLETA  < {pantalla} >"),
            format!(
                "CALIDAD  < {} >",
                nombre_de_calidad(self.calidad, self.calidad_en_uso)
            ),
            format!("EFECTOS DE VELOCIDAD  < {velocidad} >"),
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
            let altura = 0.12 - numero as f32 * SEPARACION_DE_RENGLONES;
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
            calidad: None,
            calidad_en_uso: None,
            efectos_de_velocidad: true,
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
                "calidad" => opciones.calidad = Calidad::desde_clave(valor),
                "efectos_de_velocidad" => opciones.efectos_de_velocidad = valor != "no",
                _ => {}
            }
        }
        opciones
    }

    fn a_texto(&self) -> String {
        let pantalla = if self.pantalla_completa { "si" } else { "no" };
        let calidad = self.calidad.map_or(CALIDAD_AUTOMATICA, Calidad::clave);
        let velocidad = if self.efectos_de_velocidad {
            "si"
        } else {
            "no"
        };
        format!(
            "musica={}\nefectos={}\npantalla_completa={pantalla}\ncalidad={calidad}\nefectos_de_velocidad={velocidad}\n",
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
            3 => {
                self.calidad = calidad_vecina(self.calidad, paso);
                return Cambio::Calidad(self.calidad);
            }
            4 => {
                self.efectos_de_velocidad = !self.efectos_de_velocidad;
                return Cambio::EfectosDeVelocidad(self.efectos_de_velocidad);
            }
            _ => return Cambio::Nada,
        }
        Cambio::Volumenes
    }
}

fn si_o_no(valor: bool) -> &'static str {
    if valor { "SÍ" } else { "NO" }
}

fn nombre_de_calidad(calidad: Option<Calidad>, en_uso: Option<Calidad>) -> String {
    match (calidad, en_uso) {
        (Some(calidad), _) => calidad.nombre().to_string(),
        (None, Some(en_uso)) => format!("AUTOMÁTICA ({})", en_uso.nombre()),
        (None, None) => "AUTOMÁTICA".to_string(),
    }
}

fn calidad_vecina(calidad: Option<Calidad>, paso: i32) -> Option<Calidad> {
    let total = PREFERENCIAS_DE_CALIDAD.len() as i32;
    let actual = PREFERENCIAS_DE_CALIDAD
        .iter()
        .position(|preferencia| *preferencia == calidad)
        .unwrap_or(0) as i32;
    PREFERENCIAS_DE_CALIDAD[(actual + paso).rem_euclid(total) as usize]
}

fn leer_nivel(valor: &str, respaldo: u32) -> u32 {
    valor
        .parse::<u32>()
        .map_or(respaldo, |nivel| nivel.min(NIVEL_MAXIMO))
}

#[cfg(test)]
mod pruebas {
    use super::{Cambio, NIVEL_INICIAL, NIVEL_MAXIMO, Opciones};
    use crate::motor::{Calidad, Entrada, Tecla};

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
        opciones.calidad = Some(Calidad::Medio);
        opciones.efectos_de_velocidad = false;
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
        assert_eq!(
            pulsar(&mut opciones, Tecla::KeyA),
            Cambio::Calidad(Some(Calidad::Ultra))
        );
        assert_eq!(pulsar(&mut opciones, Tecla::KeyD), Cambio::Calidad(None));
        assert_eq!(
            pulsar(&mut opciones, Tecla::Enter),
            Cambio::Calidad(Some(Calidad::Bajo))
        );
        pulsar(&mut opciones, Tecla::ArrowDown);
        assert_eq!(
            pulsar(&mut opciones, Tecla::Enter),
            Cambio::EfectosDeVelocidad(false)
        );
        pulsar(&mut opciones, Tecla::ArrowDown);
        assert_eq!(pulsar(&mut opciones, Tecla::Enter), Cambio::Volver);
        assert_eq!(pulsar(&mut opciones, Tecla::Escape), Cambio::Volver);
    }
}
