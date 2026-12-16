use glam::{Mat4, Vec3};

use super::drones::Drones;
use super::lanzamisiles::Lanzamisiles;
use super::misiles::{Misiles, Reventon};
use super::rayo::{Rayo, Trayecto};
use super::tipos::TipoDeCanion;
use crate::juego::amenazas::Blanco;
use crate::juego::arena::Traslado;
use crate::juego::hangar::{Aeronave, Ficha};
use crate::juego::morro::LineaDeTiro;
use crate::juego::sucesos::Suceso;
use crate::motor::{Entrada, Tecla};

const TECLA_DE_MISILES: Tecla = Tecla::KeyV;
const TECLA_DE_DRONES: Tecla = Tecla::KeyG;
const CONVERGENCIA: f32 = 250.0;

pub struct Mando<'a> {
    pub entrada: &'a Entrada,
    pub puede_actuar: bool,
    pub nave: Mat4,
    pub linea: LineaDeTiro,
    pub destino: Option<Vec3>,
    pub blancos: &'a [Blanco],
    pub delta: f32,
}

pub struct Equipo {
    aeronave: Aeronave,
    pub(super) lanzamisiles: Lanzamisiles,
    pub(super) misiles: Misiles,
    pub(super) drones: Drones,
    pub(super) rayo: Rayo,
}

impl Equipo {
    pub fn de(aeronave: Aeronave) -> Self {
        let ficha = aeronave.ficha();
        Self {
            aeronave,
            lanzamisiles: Lanzamisiles::con(ficha.lanzaderas),
            misiles: Misiles::default(),
            drones: Drones::con(ficha.drones),
            rayo: Rayo::default(),
        }
    }

    pub fn ficha(&self) -> &'static Ficha {
        self.aeronave.ficha()
    }

    pub fn canion(&self) -> TipoDeCanion {
        self.ficha().canion
    }

    pub fn actualizar(&mut self, mando: &Mando, sucesos: &mut Vec<Suceso>) {
        let pide = |tecla| mando.puede_actuar && mando.entrada.fue_pulsada(tecla);
        self.lanzamisiles.actualizar(
            pide(TECLA_DE_MISILES),
            mando.nave,
            mando.linea,
            mando.blancos,
            mando.delta,
        );
        self.lanzamisiles
            .soltar(mando.nave, &mut self.misiles, mando.delta, sucesos);
        self.drones.actualizar(
            pide(TECLA_DE_DRONES),
            mando.nave,
            mando.blancos,
            mando.delta,
            sucesos,
        );
        if self.canion() == TipoDeCanion::Rayo {
            let destino = mando
                .destino
                .unwrap_or_else(|| mando.linea.punto_a(CONVERGENCIA));
            let boca = self.ficha().bocas.first().copied().unwrap_or(Vec3::Z * 0.5);
            self.rayo.actualizar(mando.nave, boca, destino, mando.delta);
        }
    }

    pub fn mover_los_misiles(&mut self, blancos: &[Blanco], avance: f32, delta: f32) {
        self.misiles.actualizar(blancos, avance, delta);
    }

    pub fn reventar(&mut self, blancos: &[Blanco]) -> Vec<Reventon> {
        self.misiles.reventar(blancos)
    }

    pub fn pulsar_el_rayo(&mut self) {
        self.rayo.pulsar();
    }

    pub fn tomar_el_pulso(&mut self) -> Option<Trayecto> {
        self.rayo.tomar_el_pulso()
    }

    pub fn drones_mut(&mut self) -> &mut Drones {
        &mut self.drones
    }

    pub fn recargar(&mut self) {
        self.lanzamisiles.recargar();
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        self.lanzamisiles.trasladar(traslado);
        self.misiles.trasladar(traslado);
        self.drones.trasladar(traslado);
    }
}
