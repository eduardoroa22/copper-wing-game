use crate::juego::carga::ModoDeDisparo;
use glam::Vec3;

use super::Simulacion;
use crate::juego::arena::Arena;
use crate::juego::arrozal::Arrozal;
use crate::juego::cosechadora::Etapa;
use crate::juego::drenadora::Drenadora;
use crate::juego::incursion::{
    ActoInterior, BOMBAS_MINIMAS_EN_INCURSION, CASCO_MINIMO_EN_INCURSION, Incursion,
    PasoDeIncursion,
};
use crate::juego::nivel::{Nivel, Sector};
use crate::juego::sucesos::Suceso;
use crate::juego::tunel::PERFIL_CONDUCTO;
use crate::motor::{Entrada, Interfaz};

const LUGAR_DE_LA_VICTORIA: Vec3 = Vec3::new(0.0, 8.0, -120.0);
const NOMBRE_DE_LA_GARZA: &str = "CASCO DE LA GARZA";
const NOMBRE_DEL_TRILLADOR: &str = "TRILLADOR";
const NOMBRE_DE_LA_DRENADORA: &str = "LA DRENADORA";
const NOMBRE_DE_LA_COSECHADORA: &str = "LA COSECHADORA";
const CURACION_POR_EL_ANEXO: u32 = 2;
const CUADRO_DE_DEPURACION: f32 = 1.0 / 60.0;

impl Simulacion {
    pub fn desde_la_incursion(acto: ActoInterior, segundos: f32) -> Self {
        let mut simulacion = match acto {
            ActoInterior::Inactivo | ActoInterior::Succion => {
                let mut simulacion = Self::empezar(Nivel::desde(Sector::Cosechadora));
                simulacion.entrar_en(Arena::con_la_boca_abierta());
                simulacion.avanzar(&Entrada::default(), CUADRO_DE_DEPURACION);
                simulacion
            }
            _ => {
                let mut simulacion = Self::empezar(Nivel::desde(Sector::Incursion));
                simulacion.incursion.saltar_a(acto, &mut simulacion.tunel);
                simulacion
            }
        };
        let entrada = Entrada::default();
        for _ in 0..(segundos / CUADRO_DE_DEPURACION).round() as u32 {
            simulacion.avanzar(&entrada, CUADRO_DE_DEPURACION);
        }
        simulacion
    }

    pub fn fijar_efectos_de_velocidad(&mut self, activos: bool) {
        self.efectos_de_velocidad = activos;
    }

    pub fn fijar_sensibilidad(&mut self, sensibilidad: f32) {
        self.sensibilidad = sensibilidad;
        self.nave.fijar_sensibilidad(sensibilidad);
    }

    pub fn fijar_modo_de_disparo(&mut self, modo: ModoDeDisparo) {
        self.modo_de_disparo = modo;
        self.arsenal.fijar_modo_de_disparo(modo);
    }

    pub fn vida_del_jefe(&self) -> f32 {
        let arena = self.arena.as_ref();
        let del_trillador = arena.map_or(0.0, Arena::vida_del_jefe);
        let de_la_nodriza = arena.map_or(0.0, Arena::vida_de_la_nodriza);
        self.incursion
            .vida_de_reguladores()
            .max(del_trillador)
            .max(de_la_nodriza)
            .max(self.rescate.casco())
            .max(self.drenadora.as_ref().map_or(0.0, Drenadora::vida))
    }

    pub fn nombre_en_la_barra(&self) -> &'static str {
        if self.rescate.esta_en_curso() {
            NOMBRE_DE_LA_GARZA
        } else if self.drenadora.is_some() {
            NOMBRE_DE_LA_DRENADORA
        } else if self.hay_trillador() {
            NOMBRE_DEL_TRILLADOR
        } else {
            NOMBRE_DE_LA_COSECHADORA
        }
    }

    pub fn hay_trillador(&self) -> bool {
        self.arena
            .as_ref()
            .is_some_and(|arena| arena.trillador().is_some())
    }

    pub(super) fn preparar_la_boca(&mut self) {
        self.incursion = Incursion::desde_la_boca();
        self.tunel.llenar(PERFIL_CONDUCTO);
        self.amenazas.tragar_a_cobre();
        self.silos.vaciar();
        self.arsenal.asegurar_bombas(BOMBAS_MINIMAS_EN_INCURSION);
    }

    pub(super) fn preparar_el_vuelo(&mut self, delta: f32) {
        let incursion = &self.incursion;
        self.nave.fijar_limite(incursion.limite_de_vuelo());
        let deriva = incursion.deriva_de_succion(self.nave.posicion());
        self.nave.aplicar_deriva(deriva, delta);
        let termico = incursion.ambiente_termico();
        let frio_del_agua = self
            .arrozal
            .as_ref()
            .map_or(1.0, Arrozal::factor_de_enfriamiento);
        self.arsenal.fijar_ambiente_termico(
            termico.factor_de_enfriamiento * frio_del_agua,
            termico.calor_minimo,
        );
        let campo_extra = if self.efectos_de_velocidad {
            incursion.campo_visual_extra()
        } else {
            0.0
        };
        self.persecucion.fijar_campo_extra(campo_extra);
        self.persecucion.sacudir(incursion.temblor());
    }

    pub(super) fn guiar_la_incursion(&mut self, velocidad_de_avance: f32, delta: f32) {
        let paso = PasoDeIncursion {
            delta,
            velocidad_de_avance,
            posicion_de_nave: self.nave.posicion(),
            trampa: self.arsenal.trampa(),
            disparos: &mut self.tiros_enemigos,
            recolectables: &mut self.recolectables,
            sucesos: &mut self.sucesos,
        };
        self.incursion.actualizar(paso, &mut self.tunel);
    }

    pub(super) fn reaccionar_a_la_incursion(&mut self, sucesos: &[Suceso]) {
        for suceso in sucesos {
            match suceso {
                Suceso::BocaAbierta => {
                    self.incursion.iniciar_succion();
                    self.tiros_enemigos.vaciar();
                }
                Suceso::IncursionIniciada => self.entrar_al_interior(),
                Suceso::RoceHeroico => self.efectos.chispear(self.nave.posicion().extend(0.0)),
                Suceso::AvisoAnexoTres => {
                    (0..CURACION_POR_EL_ANEXO).for_each(|_| self.nave.curar());
                    self.arsenal.llenar_derrape();
                    self.tiros_enemigos.vaciar();
                }
                Suceso::CosechadoraVencida
                    if self.amenazas.etapa_de_la_cosechadora() == Etapa::Interior =>
                {
                    self.amenazas.retirar_la_cosechadora();
                    self.efectos
                        .estallar_por(Suceso::CosechadoraVencida, LUGAR_DE_LA_VICTORIA);
                }
                _ => {}
            }
        }
    }

    pub(super) fn anotar_la_incursion_en(&self, interfaz: &mut Interfaz) {
        let incursion = &self.incursion;
        interfaz.velo = incursion.velo_de_transicion();
        interfaz.lineas_de_velocidad = if self.efectos_de_velocidad {
            incursion.lineas_de_velocidad()
        } else {
            0.0
        };
        interfaz.calor_ambiental = incursion.calor_del_ambiente();
        interfaz.tiempo_de_efectos = self.persecucion.tiempo();
        if let Some(secuestro) = incursion.secuestro_activo() {
            interfaz.secuestro = Some(secuestro);
        }
    }

    fn entrar_al_interior(&mut self) {
        self.arena = None;
        self.nave.inclinar(0.0);
        self.tunel.abrir();
        self.amenazas.tragar_a_cobre();
        self.silos.vaciar();
        self.arsenal.asegurar_bombas(BOMBAS_MINIMAS_EN_INCURSION);
        self.nave.asegurar_casco(CASCO_MINIMO_EN_INCURSION);
    }
}
