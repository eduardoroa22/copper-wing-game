use glam::{Mat4, Vec3};

use super::ambiente::ambiente_de_verdeluz;
use super::amenazas::Amenazas;
use super::arsenal::Arsenal;
use super::campo_de_silos::CampoDeSilos;
use super::efectos::Efectos;
use super::enjambre::Acoso;
use super::modelos::Modelos;
use super::nave::{CASCO_COMPLETO, Nave, RADIO_DE_CHOQUE};
use super::persecucion::Persecucion;
use super::proyectiles::Proyectiles;
use super::puntaje::Puntaje;
use super::recolectables::Recolectables;
use super::sonidos::Sonidos;
use super::sucesos::Suceso;
use super::trampa::atrapa;
use super::transmisiones::Transmisiones;
use super::turbo::Turbo;
use crate::motor::{Almacen, Altavoz, Entrada, Escena, Interfaz, Juego, Tecla};
use crate::utilidades::Resultado;

const TECLAS_DE_TURBO: [Tecla; 2] = [Tecla::ShiftLeft, Tecla::ShiftRight];
const RADIO_DEL_LASER: f32 = 0.7;
const DISTANCIA_DE_LA_MIRA: f32 = 75.0;
const FORMA_DE_LA_MIRA: Vec3 = Vec3::new(1.6, 1.6, 0.15);
const GIRO_DE_LA_MIRA: f32 = std::f32::consts::FRAC_PI_4;
const SEMILLAS_POR_REPARACION: u32 = 4;

pub struct Partida {
    nave: Nave,
    arsenal: Arsenal,
    turbo: Turbo,
    silos: CampoDeSilos,
    amenazas: Amenazas,
    tiros_enemigos: Proyectiles,
    recolectables: Recolectables,
    semillas_recogidas: u32,
    transmisiones: Transmisiones,
    efectos: Efectos,
    persecucion: Persecucion,
    puntaje: Puntaje,
    sucesos: Vec<Suceso>,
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

    fn reiniciar(&mut self) {
        self.nave = Nave::default();
        self.arsenal = Arsenal::nuevo();
        self.turbo = Turbo::default();
        self.silos = CampoDeSilos::nuevo();
        self.amenazas = Amenazas::nuevas();
        self.tiros_enemigos.vaciar();
        self.recolectables = Recolectables::nuevos();
        self.semillas_recogidas = 0;
        self.persecucion = Persecucion::default();
        self.puntaje.reiniciar();
    }

    fn regular_turbo(&mut self, entrada: &Entrada, delta: f32) {
        let pide_turbo = TECLAS_DE_TURBO
            .iter()
            .any(|tecla| entrada.esta_pulsada(*tecla));
        self.turbo
            .actualizar(pide_turbo && !self.nave.esta_derribada(), delta);
    }

    fn mover_el_mundo(&mut self, delta: f32) {
        let velocidad_de_avance = self.turbo.velocidad_de_avance();
        let trampa = self.arsenal.trampa();
        self.silos.actualizar(velocidad_de_avance, delta);
        let acoso = Acoso {
            objetivo: self.nave.posicion(),
            velocidad_de_avance,
            disparos: &mut self.tiros_enemigos,
            hay_tregua: false,
            trampa,
        };
        self.amenazas.actualizar(delta, acoso, &mut self.sucesos);
        self.tiros_enemigos.actualizar(delta);
        self.tiros_enemigos
            .retirar_si(|punto| atrapa(trampa, punto));
        self.recolectables
            .actualizar(velocidad_de_avance, self.nave.posicion(), delta);
        self.transmisiones.actualizar(delta);
        self.efectos.actualizar(velocidad_de_avance, delta);
        if self.nave.esta_derrapando() {
            self.efectos.chispear(self.nave.posicion().extend(0.0));
        }
    }

    fn resolver_laseres(&mut self) {
        let Self {
            arsenal,
            amenazas,
            silos,
            efectos,
            recolectables,
            sucesos,
            ..
        } = self;
        arsenal.laseres().retirar_si(|punto| {
            let impacto = amenazas
                .recibir_disparo(punto, RADIO_DEL_LASER)
                .map(|baja| (baja.suceso, baja.lugar))
                .or_else(|| {
                    let impacto = silos.recibir_disparo(punto, RADIO_DEL_LASER)?;
                    let suceso = if impacto.fue_destruido {
                        Suceso::SiloRoto
                    } else {
                        Suceso::ImpactoEnSilo
                    };
                    Some((suceso, impacto.lugar))
                });
            let Some((suceso, lugar)) = impacto else {
                return false;
            };
            if suceso == Suceso::SiloRoto {
                recolectables.soltar_semillas(lugar);
            }
            efectos.estallar_por(suceso, lugar);
            sucesos.push(suceso);
            true
        });
    }

    fn resolver_golpes_a_la_nave(&mut self) {
        if self.nave.esta_derribada() {
            return;
        }
        let lugar = self.nave.posicion().extend(0.0);
        self.recolectables.recoger(lugar, &mut self.sucesos);
        let mut golpes = Vec::new();
        if let Some(alejamiento) = self.silos.chocar_con(lugar, RADIO_DE_CHOQUE) {
            golpes.push(alejamiento);
        }
        if let Some(origen) = self.amenazas.embestir(lugar, RADIO_DE_CHOQUE) {
            golpes.push(lugar - origen);
        }
        self.tiros_enemigos.retirar_si(|punto| {
            let acierta = punto.distance(lugar) <= RADIO_DE_CHOQUE;
            if acierta {
                golpes.push(lugar - punto);
            }
            acierta
        });
        for alejamiento in golpes {
            if self.nave.recibir_golpe(alejamiento.truncate()) {
                self.persecucion.sacudir(1.0);
                self.efectos.golpear_a_la_nave(lugar);
                self.sucesos.push(if self.nave.esta_derribada() {
                    Suceso::NaveDerribada
                } else {
                    Suceso::GolpeALaNave
                });
            }
        }
    }

    fn cerrar_sucesos(&mut self, altavoz: &mut Altavoz) {
        if self.sucesos.contains(&Suceso::CosechadoraVencida) {
            self.nave.reparar();
            self.tiros_enemigos.vaciar();
        }
        for _ in self
            .sucesos
            .iter()
            .filter(|suceso| **suceso == Suceso::SemillaRecogida)
        {
            self.semillas_recogidas += 1;
            if self
                .semillas_recogidas
                .is_multiple_of(SEMILLAS_POR_REPARACION)
            {
                self.nave.curar();
            }
        }
        self.transmisiones.reaccionar(&self.sucesos);
        self.arsenal.reabastecer_por(&self.sucesos);
        self.sonidos.anunciar(&self.sucesos, altavoz);
        self.puntaje.anotar(&self.sucesos);
        self.sucesos.clear();
    }

    fn interfaz(&self) -> Interfaz {
        let mut interfaz = Interfaz {
            avisos_de_borde: self.nave.avisos_de_borde(),
            destello: self.efectos.destello(),
            barra: self.nave.casco_restante(),
            segmentos_de_barra: CASCO_COMPLETO,
            barra_superior: self.amenazas.vida_del_jefe(),
            marcador: self.puntaje.actual(),
            marcador_secundario: self.puntaje.mejor(),
            ..Interfaz::default()
        };
        self.arsenal.anotar_en(&mut interfaz);
        interfaz
    }

    fn transformacion_de_la_mira(&self) -> Mat4 {
        let lugar = self.nave.posicion().extend(-DISTANCIA_DE_LA_MIRA);
        Mat4::from_translation(lugar)
            * Mat4::from_rotation_z(GIRO_DE_LA_MIRA)
            * Mat4::from_scale(FORMA_DE_LA_MIRA)
    }
}

impl Juego for Partida {
    fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            nave: Nave::default(),
            arsenal: Arsenal::nuevo(),
            turbo: Turbo::default(),
            silos: CampoDeSilos::nuevo(),
            amenazas: Amenazas::nuevas(),
            tiros_enemigos: Proyectiles::nuevos(0.45, 2.6, 5.0),
            recolectables: Recolectables::nuevos(),
            semillas_recogidas: 0,
            transmisiones: Transmisiones::default(),
            efectos: Efectos::nuevos(),
            persecucion: Persecucion::default(),
            puntaje: Puntaje::default(),
            sucesos: Vec::new(),
            sonidos: Sonidos::crear(almacen.altavoz),
            modelos: Modelos::cargar(almacen)?,
        })
    }

    fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) {
        self.regular_turbo(entrada, delta);
        self.nave.actualizar(entrada.direccion(), delta);
        self.arsenal
            .actualizar(entrada, &mut self.nave, delta, &mut self.sucesos);
        self.mover_el_mundo(delta);
        self.resolver_laseres();
        self.resolver_golpes_a_la_nave();
        self.cerrar_sucesos(altavoz);
        self.persecucion.actualizar(self.nave.posicion(), delta);
        if self.nave.termino_de_caer() {
            self.reiniciar();
        }
    }

    fn componer(&self, escena: &mut Escena) {
        let modelos = &self.modelos;
        let amenazas = &self.amenazas;
        escena.camara = self.persecucion.camara(self.turbo.nivel());
        escena.interfaz = self.interfaz();
        escena.ambiente = ambiente_de_verdeluz();
        if self.nave.es_visible() {
            escena.agregar(modelos.nave, self.nave.transformacion());
        }
        if !self.nave.esta_derribada() {
            escena.agregar(modelos.laser, self.transformacion_de_la_mira());
        }
        let centro_de_camara = self.persecucion.centro();
        escena.agregar(modelos.cosechadora, amenazas.cosechadora(centro_de_camara));
        escena.agregar_varios(modelos.punto_debil, amenazas.seniales_de_puntos_debiles());
        escena.agregar_varios(modelos.silo, self.silos.transformaciones());
        escena.agregar_varios(modelos.segador, amenazas.segadores());
        escena.agregar_varios(modelos.trillador, amenazas.jefes());
        escena.agregar_varios(modelos.laser, self.arsenal.rayos());
        escena.agregar_varios(modelos.semilla, self.arsenal.semillas_en_vuelo());
        escena.agregar_varios(modelos.enredadera, self.arsenal.enredaderas().into_iter());
        escena.agregar_varios(modelos.tiro_enemigo, self.tiros_enemigos.transformaciones());
        escena.agregar_varios(modelos.chispa, self.efectos.chispas());
        escena.agregar_varios(modelos.semilla, self.efectos.semillas());
        escena.agregar_varios(modelos.bidon, self.recolectables.bidones());
        escena.agregar_varios(modelos.laser, self.recolectables.halos());
        escena.agregar_varios(modelos.semilla, self.recolectables.semillas());
        self.transmisiones.escribir(escena);
    }
}
