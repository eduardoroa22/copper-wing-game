use glam::{Vec2, Vec3};

use super::mapa::{DURACION_DE_LA_SALIDA, Mapa};
use super::orbitas::{camara_del_mapa, orbita_de, puntos_de_la_ruta};
use super::rotulos::{AYUDA, TITULO, detalle, orden, rotulo};
use super::{Cuaderno, Estado, Luna};
use crate::juego::ambiente::ambiente_del_mapa;
use crate::juego::modelos::Modelos;
use crate::juego::propulsor::{Empuje, Tobera, componer_tobera, muestras_para};
use crate::motor::{Escena, Interfaz, Panel, Resalte, Resplandor, Texto};
use crate::utilidades::avance_entre;

pub const CENTRO_DEL_GIGANTE: Vec2 = Vec2::new(0.0, 0.16);
pub const RADIO_DEL_GIGANTE: f32 = 0.5;
const VELOCIDAD_DE_LA_CORRIENTE: f32 = 9.0;
const TEAL: [f32; 3] = [0.3, 0.95, 0.85];
const ROJO_DE_LA_BALIZA: [f32; 3] = [1.0, 0.2, 0.1];
const GRIS: [f32; 3] = [0.42, 0.5, 0.52];
const BLANCO_DE_LA_SENIAL: [f32; 3] = [0.8, 1.0, 0.95];
const DORADO: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const COBRE: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const HUESO: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const APAGADO: [f32; 4] = [0.68, 0.74, 0.74, 0.85];
const PANEL: Panel = Panel {
    centro: Vec2::new(0.0, -0.71),
    medio_tamanio: Vec2::new(0.72, 0.205),
    resaltado: None,
};

impl Mapa {
    pub fn componer(&self, escena: &mut Escena, modelos: &Modelos, cuaderno: &Cuaderno) {
        escena.ambiente = ambiente_del_mapa();
        escena.camara = camara_del_mapa(self.tiempo);
        escena.interfaz = Interfaz {
            oculta_indicadores: true,
            ..Interfaz::default()
        };
        modelos
            .laminas
            .poner_gigante_en(escena, CENTRO_DEL_GIGANTE, RADIO_DEL_GIGANTE);
        escena.agregar_resplandores(self.estrellas.brillos(self.tiempo));
        for luna in Luna::TODAS {
            self.componer_la_luna(escena, modelos, cuaderno, luna);
            self.componer_la_ruta(escena, cuaderno, luna);
        }
        let cobre = self.forma_de_cobre();
        escena.agregar(modelos.nave, cobre);
        let empuje = Empuje {
            intensidad: if self.esta_en_marcha() { 1.0 } else { 0.4 },
            turbo: 0.0,
            fase: self.tiempo * VELOCIDAD_DE_LA_CORRIENTE,
            tiempo: self.tiempo,
            muestras: muestras_para(1.0),
        };
        componer_tobera(escena, &Tobera::de_la_nave(cobre), &empuje);
        match self.salida {
            Some(segundos) => {
                let oscuridad = avance_entre(segundos, 0.3, DURACION_DE_LA_SALIDA);
                escena.interfaz.velo = [0.01, 0.02, 0.04, oscuridad];
            }
            None => self.escribir(escena, cuaderno),
        }
    }

    fn componer_la_luna(
        &self,
        escena: &mut Escena,
        modelos: &Modelos,
        cuaderno: &Cuaderno,
        luna: Luna,
    ) {
        let orbita = orbita_de(luna);
        let estado = self.estado_visible(luna, cuaderno);
        let borde = if luna == self.elegida { 0.5 } else { 0.15 };
        let resalte = Resalte::de_borde(TEAL, borde)
            .con_destello(BLANCO_DE_LA_SENIAL, 0.8 * self.destello_de(luna));
        escena.agregar_resaltado(
            modelos.lunas.de(luna, estado),
            orbita.transformacion(self.tiempo),
            resalte,
        );
        if luna == Luna::Verdeluz {
            let anillo = orbita.anillo(self.tiempo);
            escena.agregar(modelos.escenario.anillo_de_riego, anillo);
        }
        if estado == Estado::SinSenial {
            let pulso = 0.45 + 0.35 * (self.tiempo * 1.3 + orbita.lugar.x).sin();
            let [rojo, verde, azul] = ROJO_DE_LA_BALIZA;
            escena.agregar_resplandor(Resplandor::redondo(
                orbita.baliza(),
                0.55,
                [rojo, verde, azul, pulso],
            ));
        } else {
            let [rojo, verde, azul] = TEAL;
            let latido = 0.12 + 0.05 * (self.tiempo * 1.6).sin();
            let color = [rojo, verde, azul, latido];
            escena.agregar_resplandor(Resplandor::redondo(
                orbita.lugar - Vec3::Z * orbita.radio,
                orbita.radio * 2.0,
                color,
            ));
        }
    }

    fn componer_la_ruta(&self, escena: &mut Escena, cuaderno: &Cuaderno, luna: Luna) {
        let Some(previa) = luna.previa() else {
            return;
        };
        let senial = if cuaderno.estado(luna) == Estado::SinSenial {
            0.0
        } else {
            self.senial_hacia(luna)
        };
        let puntos = puntos_de_la_ruta(previa, luna).map(|(avance, lugar)| {
            let encendido = senial > 0.0 && avance <= senial;
            let ([rojo, verde, azul], radio, fuerza) = if encendido {
                (TEAL, 0.3, 0.95)
            } else {
                (GRIS, 0.2, 0.25)
            };
            Resplandor::redondo(lugar, radio, [rojo, verde, azul, fuerza])
        });
        escena.agregar_resplandores(puntos);
    }

    fn escribir(&self, escena: &mut Escena, cuaderno: &Cuaderno) {
        escena.escribir(Texto::centrado(TITULO, Vec2::new(0.0, 0.92), 0.085, COBRE));
        for luna in Luna::TODAS {
            let estado = self.estado_visible(luna, cuaderno);
            let color = match estado {
                _ if luna == self.elegida => DORADO,
                Estado::SinSenial => APAGADO,
                _ => HUESO,
            };
            escena.escribir(
                Texto::centrado(rotulo(luna, estado), Vec2::ZERO, 0.036, color)
                    .sobre(orbita_de(luna).lugar_del_nombre()),
            );
        }
        escena.interfaz.panel = Some(PANEL);
        let estado = self.estado_visible(self.elegida, cuaderno);
        let resumen = detalle(estado, cuaderno.marca(self.elegida));
        let renglones = [
            (self.elegida.nombre(), -0.545, 0.07, DORADO),
            (resumen.as_str(), -0.665, 0.043, HUESO),
            (orden(self.elegida, estado), -0.745, 0.043, COBRE),
            (AYUDA, -0.835, 0.034, APAGADO),
        ];
        for (contenido, altura, alto, color) in renglones {
            let lugar = Vec2::new(0.0, altura);
            escena.escribir(Texto::centrado(contenido, lugar, alto, color));
        }
    }
}
