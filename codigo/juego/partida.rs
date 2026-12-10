use glam::{Mat4, Vec3};

use super::ambiente::ambiente_de_verdeluz;
use super::modelos::Modelos;
use super::nave::CASCO_COMPLETO;
use super::piezas::TODAS_LAS_PIEZAS;
use super::puntaje::Puntaje;
use super::radio::transmision;
use super::retratos::retrato_de;
use super::simulacion::Simulacion;
use super::sonidos::Sonidos;
use super::sucesos::Suceso;
use super::tablero::escribir_nombre_del_jefe;
use crate::motor::{Almacen, Altavoz, Entrada, Escena, Interfaz, guardar_numero, leer_numero};
use crate::utilidades::Resultado;

const DISTANCIA_DE_LA_MIRA: f32 = 75.0;
const FORMA_DE_LA_MIRA: Vec3 = Vec3::new(1.6, 1.6, 0.15);
const GIRO_DE_LA_MIRA: f32 = std::f32::consts::FRAC_PI_4;
const ARCHIVO_DEL_RECORD: &str = "mejor_puntaje.txt";
const PESO_DEL_MOVIMIENTO: f32 = 0.5;

pub struct Partida {
    simulacion: Simulacion,
    sonidos: Sonidos,
    modelos: Modelos,
    mejor_guardado: u32,
}

impl Partida {
    pub fn modelos(&self) -> Modelos {
        self.modelos
    }

    pub fn sonidos(&self) -> &Sonidos {
        &self.sonidos
    }

    pub fn intensidad_del_motor(&self) -> Option<f32> {
        let simulacion = &self.simulacion;
        let vuela = !simulacion.nave.esta_derribada() && !simulacion.nivel.esta_terminado();
        vuela.then(|| {
            simulacion
                .turbo
                .nivel()
                .max(simulacion.nave.empuje() * PESO_DEL_MOVIMIENTO)
        })
    }

    pub fn mejor_puntaje(&self) -> u32 {
        self.simulacion.puntaje.mejor()
    }

    pub fn volver_a_empezar(&mut self) {
        self.guardar_el_record();
        self.simulacion.volver_a_empezar();
    }

    fn guardar_el_record(&mut self) {
        let mejor = self.mejor_puntaje();
        if mejor > self.mejor_guardado && guardar_numero(ARCHIVO_DEL_RECORD, mejor).is_ok() {
            self.mejor_guardado = mejor;
        }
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

impl Partida {
    pub fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        let mejor_guardado = leer_numero(ARCHIVO_DEL_RECORD).unwrap_or(0);
        let mut simulacion = Simulacion::nueva();
        simulacion.puntaje = Puntaje::con_mejor(mejor_guardado);
        Ok(Self {
            simulacion,
            mejor_guardado,
            sonidos: Sonidos::crear(almacen.altavoz),
            modelos: Modelos::cargar(almacen)?,
        })
    }

    pub fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) {
        let sucesos = self.simulacion.avanzar(entrada, delta);
        self.sonidos.anunciar(&sucesos, altavoz);
        let termino_un_intento = sucesos
            .iter()
            .any(|suceso| matches!(suceso, Suceso::NaveDerribada | Suceso::CosechadoraVencida));
        if termino_un_intento {
            self.guardar_el_record();
        }
    }

    pub fn componer(&self, escena: &mut Escena) {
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
        let piezas = amenazas.piezas();
        for pieza in TODAS_LAS_PIEZAS {
            let de_esta_pieza = piezas
                .iter()
                .filter(|(otra, _)| *otra == pieza)
                .map(|(_, transformacion)| *transformacion);
            escena.agregar_varios(modelos.de_pieza(pieza), de_esta_pieza);
        }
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
        escena.agregar_varios(modelos.laser, simulacion.efectos.estela());
        escena.agregar_varios(modelos.semilla, simulacion.efectos.semillas());
        escena.agregar_varios(modelos.bidon, recolectables.bidones());
        escena.agregar_varios(modelos.laser, recolectables.halos());
        escena.agregar_varios(modelos.semilla, recolectables.semillas());
        simulacion.transmisiones.escribir(escena);
        if let Some((hablante, tiempo, color)) = simulacion.transmisiones.hablante_en_pantalla() {
            escena.retrato = Some(retrato_de(hablante, tiempo, modelos));
            escena.interfaz.transmision = Some(transmision(color, tiempo));
        }
        if simulacion.amenazas.vida_del_jefe() > 0.0 {
            escribir_nombre_del_jefe(escena, simulacion.amenazas.hay_trillador());
        }
        let puntos = simulacion.puntaje.actual();
        let esta_derribada = simulacion.nave.esta_derribada();
        simulacion.nivel.escribir(escena, puntos, esta_derribada);
    }
}
