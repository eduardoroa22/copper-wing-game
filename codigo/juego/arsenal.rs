mod disparo;

use glam::{Mat4, Vec3};

use disparo::Disparo;
#[cfg(test)]
pub use disparo::trayectoria_asistida;

use super::amenazas::Blanco;
use super::arena::Traslado;
use super::armas::{Equipo, Mando};
use super::bomba_semilla::{BOMBAS_MAXIMAS, BombasSemilla};
use super::canion::Canion;
use super::carga::{Carga, Gatillo, Liberacion, ModoDeDisparo, TirosCargados};
use super::derrape::{CARGAS_MAXIMAS, Derrape};
use super::doble_toque::{DobleToque, ToqueDeDerrape};
use super::enredaderas::Ramaje;
use super::hangar::Aeronave;
use super::maniobra::Maniobra;
use super::morro::{LineaDeTiro, Morro};
use super::nave::Nave;
use super::proyectiles::Proyectiles;
use super::punteria::destino_asistido;
use super::sucesos::Suceso;
use super::trampa::Trampa;
use crate::motor::{Entrada, Interfaz, Tecla};

const TECLA_DE_BOMBA: Tecla = Tecla::KeyF;
const TECLAS_DE_DERRAPE: [(Tecla, f32); 2] = [(Tecla::KeyQ, -1.0), (Tecla::KeyE, 1.0)];
pub const VELOCIDAD_DEL_LASER: f32 = 240.0;
pub const VIDA_DEL_LASER: f32 = 1.7;
pub const RADIO_DEL_LASER: f32 = 0.7;
pub const SALIDA_DEL_LASER: Vec3 = Vec3::new(1.05, -0.1, -1.6);
const SALIDA_DE_LA_BOMBA: Vec3 = Vec3::new(0.0, -0.3, -2.0);
pub const PUNTA_DEL_MORRO: Vec3 = Vec3::new(0.0, -0.1, -2.3);
const DURACION_DEL_LASER_DOBLE: f32 = 20.0;
const BOMBAS_POR_JEFE: u32 = 1;

pub struct Arsenal {
    canion: Canion,
    laseres: Proyectiles,
    derrape: Derrape,
    bombas: BombasSemilla,
    doble_toque: DobleToque,
    toque_de_derrape: ToqueDeDerrape,
    gatillo: Gatillo,
    carga: Carga,
    tiros_cargados: TirosCargados,
    canion_prestado: f32,
    equipo: Equipo,
}

impl Arsenal {
    pub fn de(aeronave: Aeronave) -> Self {
        let tipo = aeronave.ficha().canion;
        let municion = tipo.municion();
        let mut arsenal = Self {
            canion: Canion::con(tipo.cadencia()),
            laseres: Proyectiles::nuevos(0.5, municion.largo, municion.vida),
            derrape: Derrape::default(),
            bombas: BombasSemilla::default(),
            doble_toque: DobleToque::default(),
            toque_de_derrape: ToqueDeDerrape::default(),
            gatillo: Gatillo::default(),
            carga: Carga::default(),
            tiros_cargados: TirosCargados::default(),
            canion_prestado: 0.0,
            equipo: Equipo::de(aeronave),
        };
        arsenal.fijar_modo_de_disparo(ModoDeDisparo::default());
        arsenal
    }

    pub fn actualizar(
        &mut self,
        entrada: &Entrada,
        nave: &mut Nave,
        blancos: &[Blanco],
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        let puede_actuar = !nave.esta_derribada();
        let lugar = nave.posicion().extend(0.0);
        let morro = nave.morro();
        let pulso = self.gatillo.leer(entrada, puede_actuar, delta);
        let linea = linea_de_tiro(lugar, morro);
        let destino = destino_asistido(linea, blancos);
        let disparo = Disparo {
            lugar,
            morro,
            destino,
            nave: nave.transformacion(),
        };
        self.disparar(pulso.dispara, &disparo, delta, sucesos);
        let admite = self.canion.admite_carga();
        let liberacion = self
            .carga
            .actualizar(pulso.carga, admite, linea, blancos, delta, sucesos);
        if let Some(liberacion) = liberacion.filter(|_| puede_actuar) {
            self.lanzar_la_carga(lugar, morro, liberacion, sucesos);
        }
        if !puede_actuar {
            self.carga.cancelar();
        }
        self.tiros_cargados.actualizar(blancos, delta);
        self.derrape.actualizar(delta);
        self.toque_de_derrape.actualizar(delta);
        for (tecla, sentido) in TECLAS_DE_DERRAPE {
            if puede_actuar && entrada.fue_pulsada(tecla) {
                self.derrapar(sentido, nave, sucesos);
            }
        }
        if let Some(toque) = self.doble_toque.actualizar(entrada, delta)
            && puede_actuar
        {
            self.maniobrar(Maniobra::desde_toque(toque), nave, sucesos);
        }
        let pide_bomba = puede_actuar && entrada.fue_pulsada(TECLA_DE_BOMBA);
        let salida_de_la_bomba = lugar + morro.orientacion() * SALIDA_DE_LA_BOMBA;
        if pide_bomba && self.bombas.lanzar(salida_de_la_bomba, morro.rumbo()) {
            sucesos.push(Suceso::BombaLanzada);
        }
        if self.bombas.actualizar(delta) {
            sucesos.push(Suceso::BombaFlorece);
        }
        self.laseres.actualizar(delta);
        let mando = Mando {
            entrada,
            puede_actuar,
            nave: nave.transformacion(),
            linea,
            destino,
            blancos,
            delta,
        };
        self.equipo.actualizar(&mando, sucesos);
        self.canion_prestado = (self.canion_prestado - delta).max(0.0);
    }

    pub fn reabastecer_por(&mut self, sucesos: &[Suceso]) {
        for suceso in sucesos {
            match suceso {
                Suceso::JefeDerribado => self.bombas.reponer(BOMBAS_POR_JEFE),
                Suceso::MateoSalvado => self.canion_prestado = DURACION_DEL_LASER_DOBLE,
                Suceso::CosechadoraVencida | Suceso::DrenadoraVencida => {
                    self.bombas.reponer(BOMBAS_MAXIMAS)
                }
                Suceso::BidonRecogido => {
                    self.derrape.llenar();
                    self.canion.enfriar();
                    self.equipo.recargar();
                }
                _ => {}
            }
        }
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        self.laseres.girar_con_la_nave(traslado);
        self.tiros_cargados.trasladar(traslado);
        self.carga.trasladar(traslado);
        self.bombas.trasladar(traslado);
        self.equipo.trasladar(traslado);
    }

    pub fn asegurar_bombas(&mut self, minimo: u32) {
        self.bombas.asegurar(minimo);
    }

    pub fn bombas(&self) -> u32 {
        (self.bombas.llenado() * BOMBAS_MAXIMAS as f32).round() as u32
    }

    pub fn llenar_derrape(&mut self) {
        self.derrape.llenar();
    }

    pub fn fijar_ambiente_termico(&mut self, factor_de_enfriamiento: f32, calor_minimo: f32) {
        self.canion
            .fijar_ambiente_termico(factor_de_enfriamiento, calor_minimo);
    }

    pub fn refrescar(&mut self) {
        self.canion.refrescar();
    }

    pub fn esta_sobrecalentado(&self) -> bool {
        self.canion.esta_sobrecalentado()
    }

    pub fn fijar_modo_de_disparo(&mut self, modo: ModoDeDisparo) {
        let es_continuo = self.equipo.canion().es_continuo();
        self.gatillo.fijar_modo(if es_continuo {
            ModoDeDisparo::Continuo
        } else {
            modo
        });
    }

    pub fn equipo(&self) -> &Equipo {
        &self.equipo
    }

    pub fn equipo_mut(&mut self) -> &mut Equipo {
        &mut self.equipo
    }

    pub fn carga(&self) -> &Carga {
        &self.carga
    }

    pub fn tiros_cargados(&self) -> &TirosCargados {
        &self.tiros_cargados
    }

    pub fn tiros_cargados_mut(&mut self) -> &mut TirosCargados {
        &mut self.tiros_cargados
    }

    pub fn laseres(&mut self) -> &mut Proyectiles {
        &mut self.laseres
    }

    pub fn trampa(&self) -> Option<Trampa> {
        self.bombas.trampa()
    }

    pub fn anotar_en(&self, interfaz: &mut Interfaz) {
        interfaz.barra_secundaria = self.canion.calor();
        interfaz.alerta_secundaria = self.canion.esta_sobrecalentado();
        interfaz.reservas = [
            (self.derrape.llenado(), CARGAS_MAXIMAS),
            (self.bombas.llenado(), BOMBAS_MAXIMAS),
        ];
    }

    pub fn rayos(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.laseres.trazos()
    }

    pub fn semillas_en_vuelo(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.bombas.semillas_en_vuelo()
    }

    pub fn ramaje(&self) -> Ramaje {
        self.bombas.ramaje()
    }

    fn derrapar(&mut self, sentido: f32, nave: &mut Nave, sucesos: &mut Vec<Suceso>) {
        if self.toque_de_derrape.encadena(sentido) {
            let puede = nave.maniobra().is_none() && self.derrape.gastar();
            if puede && nave.maniobrar(Maniobra::Sacacorchos { sentido }) {
                sucesos.push(Suceso::Sacacorchos);
            }
        } else if self.derrape.gastar() {
            nave.derrapar(sentido);
            self.toque_de_derrape.empezar(sentido);
            sucesos.push(Suceso::Derrape);
        }
    }

    fn maniobrar(&mut self, maniobra: Maniobra, nave: &mut Nave, sucesos: &mut Vec<Suceso>) {
        if nave.maniobra().is_none() && self.derrape.gastar() && nave.maniobrar(maniobra) {
            sucesos.push(Suceso::Derrape);
        }
    }

    fn lanzar_la_carga(
        &mut self,
        lugar: Vec3,
        morro: Morro,
        liberacion: Liberacion,
        sucesos: &mut Vec<Suceso>,
    ) {
        self.canion.calentar_por_la_carga();
        let salida = lugar + morro.orientacion() * PUNTA_DEL_MORRO;
        let rumbo = liberacion
            .blanco
            .map_or(morro.rumbo(), |blanco| blanco - salida);
        self.tiros_cargados.lanzar(salida, rumbo, liberacion.blanco);
        sucesos.push(Suceso::TiroCargado);
    }
}

pub fn linea_de_tiro(lugar: Vec3, morro: Morro) -> LineaDeTiro {
    LineaDeTiro {
        origen: lugar + Vec3::Y * SALIDA_DEL_LASER.y,
        rumbo: morro.rumbo(),
    }
}
