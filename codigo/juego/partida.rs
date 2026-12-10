use glam::{Mat4, Vec3};

use super::ambiente::ambiente_de_verdeluz;
use super::modelos::Modelos;
use super::nave::CASCO_COMPLETO;
use super::simulacion::Simulacion;
use super::sonidos::Sonidos;
use crate::motor::{Almacen, Altavoz, Entrada, Escena, Interfaz, Juego};
use crate::utilidades::Resultado;

const DISTANCIA_DE_LA_MIRA: f32 = 75.0;
const FORMA_DE_LA_MIRA: Vec3 = Vec3::new(1.6, 1.6, 0.15);
const GIRO_DE_LA_MIRA: f32 = std::f32::consts::FRAC_PI_4;

pub struct Partida {
    simulacion: Simulacion,
    sonidos: Sonidos,
    modelos: Modelos,
}

impl Partida {
    pub fn modelos(&self) -> Modelos {
        self.modelos
    }

    pub fn sonidos(&self) -> &Sonidos {
        &self.sonidos
    }

    fn interfaz(&self) -> Interfaz {
        let simulacion = &self.simulacion;
        let mut interfaz = Interfaz {
            avisos_de_borde: simulacion.nave.avisos_de_borde(),
            destello: simulacion.efectos.destello(),
            barra: simulacion.nave.casco_restante(),
            segmentos_de_barra: CASCO_COMPLETO,
            barra_superior: simulacion.amenazas.vida_del_jefe(),
            marcador: simulacion.puntaje.actual(),
            marcador_secundario: simulacion.puntaje.mejor(),
            ..Interfaz::default()
        };
        simulacion.arsenal.anotar_en(&mut interfaz);
        interfaz
    }

    fn transformacion_de_la_mira(&self) -> Mat4 {
        let lugar = self
            .simulacion
            .nave
            .posicion()
            .extend(-DISTANCIA_DE_LA_MIRA);
        Mat4::from_translation(lugar)
            * Mat4::from_rotation_z(GIRO_DE_LA_MIRA)
            * Mat4::from_scale(FORMA_DE_LA_MIRA)
    }
}

impl Juego for Partida {
    fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            simulacion: Simulacion::nueva(),
            sonidos: Sonidos::crear(almacen.altavoz),
            modelos: Modelos::cargar(almacen)?,
        })
    }

    fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) {
        let sucesos = self.simulacion.avanzar(entrada, delta);
        self.sonidos.anunciar(&sucesos, altavoz);
    }

    fn componer(&self, escena: &mut Escena) {
        let modelos = &self.modelos;
        let simulacion = &self.simulacion;
        let amenazas = &simulacion.amenazas;
        let arsenal = &simulacion.arsenal;
        let recolectables = &simulacion.recolectables;
        escena.camara = simulacion.persecucion.camara(simulacion.turbo.nivel());
        escena.interfaz = self.interfaz();
        escena.ambiente = ambiente_de_verdeluz();
        if simulacion.nave.es_visible() {
            escena.agregar(modelos.nave, simulacion.nave.transformacion());
        }
        if !simulacion.nave.esta_derribada() {
            escena.agregar(modelos.laser, self.transformacion_de_la_mira());
        }
        let centro_de_camara = simulacion.persecucion.centro();
        escena.agregar(modelos.cosechadora, amenazas.cosechadora(centro_de_camara));
        escena.agregar_varios(modelos.punto_debil, amenazas.seniales_de_puntos_debiles());
        escena.agregar_varios(modelos.silo, simulacion.silos.transformaciones());
        escena.agregar_varios(modelos.panel_claro, simulacion.tunel.paneles(true));
        escena.agregar_varios(modelos.panel_oscuro, simulacion.tunel.paneles(false));
        escena.agregar_varios(modelos.luz_de_riego, simulacion.tunel.luces());
        escena.agregar_varios(modelos.segador, amenazas.segadores());
        escena.agregar_varios(modelos.trillador, amenazas.jefes());
        escena.agregar_varios(modelos.laser, arsenal.rayos());
        escena.agregar_varios(modelos.semilla, arsenal.semillas_en_vuelo());
        escena.agregar_varios(modelos.enredadera, arsenal.enredaderas().into_iter());
        escena.agregar_varios(
            modelos.tiro_enemigo,
            simulacion.tiros_enemigos.transformaciones(),
        );
        escena.agregar_varios(modelos.chispa, simulacion.efectos.chispas());
        escena.agregar_varios(modelos.semilla, simulacion.efectos.semillas());
        escena.agregar_varios(modelos.bidon, recolectables.bidones());
        escena.agregar_varios(modelos.laser, recolectables.halos());
        escena.agregar_varios(modelos.semilla, recolectables.semillas());
        simulacion.transmisiones.escribir(escena);
        let puntos = simulacion.puntaje.actual();
        let esta_derribada = simulacion.nave.esta_derribada();
        simulacion.nivel.escribir(escena, puntos, esta_derribada);
    }
}
