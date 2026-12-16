use glam::{Mat4, Quat, Vec2, Vec3};

use super::amenazas::{Baja, Blanco};
use super::piezas::{Pieza, Piezas};
use super::sucesos::Suceso;
use crate::motor::Resplandor;
use crate::utilidades::Azar;

pub const RADIO_DEL_ESTALLIDO_DE_MINA: f32 = 15.0;
const RADIO: f32 = 2.6;
const MECHA: f32 = 0.14;
const ENTRADA: f32 = -430.0;
const LIMITE_TRASERO: f32 = 18.0;
const ESPERA_ENTRE_RACIMOS: f32 = 6.5;
const MINAS_POR_RACIMO: usize = 4;
const PASO_DEL_RACIMO: Vec3 = Vec3::new(8.0, 4.0, -8.0);
const ZONA: Vec2 = Vec2::new(17.0, 9.0);
const GIRO: f32 = 0.9;
const SEMILLA: u32 = 5150;
const ROJO: [f32; 4] = [1.4, 0.15, 0.05, 0.5];
const RITMO_DEL_LATIDO: f32 = 7.0;
const GROSOR_DEL_TALLO: f32 = 0.45;
const HONDURA_DEL_TALLO: f32 = 12.0;
const DESTELLO_DE_LA_MECHA: f32 = 0.9;

struct Mina {
    lugar: Vec3,
    fase: f32,
    mecha: Option<f32>,
    raiz: Option<f32>,
}

pub struct Minas {
    lista: Vec<Mina>,
    estallidos: Vec<Vec3>,
    espera: f32,
    tiempo: f32,
    azar: Azar,
}

impl Minas {
    pub fn nuevas() -> Self {
        Self {
            lista: Vec::new(),
            estallidos: Vec::new(),
            espera: 0.0,
            tiempo: 0.0,
            azar: Azar::nuevo(SEMILLA),
        }
    }

    pub fn vaciar(&mut self) {
        self.lista.clear();
        self.estallidos.clear();
    }

    pub fn actualizar(
        &mut self,
        delta: f32,
        avance: f32,
        hay_siembra: bool,
        sucesos: &mut Vec<Suceso>,
    ) {
        self.tiempo += delta;
        for mina in &mut self.lista {
            mina.lugar.z += avance * delta;
            if let Some(mecha) = &mut mina.mecha {
                *mecha -= delta;
            }
        }
        let agotada = |mina: &Mina| mina.mecha.is_some_and(|mecha| mecha <= 0.0);
        self.estallidos.extend(
            self.lista
                .iter()
                .filter(|mina| agotada(mina))
                .map(|mina| mina.lugar),
        );
        self.lista
            .retain(|mina| !agotada(mina) && mina.lugar.z <= LIMITE_TRASERO);
        self.espera -= delta;
        if hay_siembra && self.espera <= 0.0 {
            self.espera = ESPERA_ENTRE_RACIMOS;
            self.sembrar();
            sucesos.push(Suceso::MinasALaVista);
        }
    }

    pub fn plantar(&mut self, lugar: Vec3, raiz: f32) {
        self.lista.push(Mina {
            lugar,
            fase: lugar.x * 0.3,
            mecha: None,
            raiz: Some(raiz),
        });
    }

    pub fn tomar_los_estallidos(&mut self) -> Vec<Vec3> {
        std::mem::take(&mut self.estallidos)
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let mina = self
            .lista
            .iter_mut()
            .find(|mina| mina.mecha.is_none() && mina.lugar.distance(punto) <= RADIO + radio)?;
        mina.mecha = Some(MECHA);
        Some(Baja {
            lugar: mina.lugar,
            suceso: Suceso::MinaEncendida,
        })
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self
            .lista
            .iter()
            .position(|mina| mina.lugar.distance(lugar) <= RADIO + radio)?;
        let centro = self.lista.swap_remove(indice).lugar;
        self.estallidos.push(centro);
        Some(centro)
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        piezas.extend(self.lista.iter().map(|mina| {
            let giro = self.tiempo * GIRO + mina.fase;
            let forma = Mat4::from_rotation_translation(
                Quat::from_rotation_y(giro) * Quat::from_rotation_x(giro * 0.6),
                mina.lugar,
            );
            let fuerza = if mina.mecha.is_some() {
                DESTELLO_DE_LA_MECHA
            } else {
                0.0
            };
            (Pieza::Mina, forma, fuerza)
        }));
        piezas.extend(self.lista.iter().filter_map(|mina| {
            let raiz = mina.raiz? - HONDURA_DEL_TALLO;
            let largo = mina.lugar.y - raiz;
            let forma = Mat4::from_scale_rotation_translation(
                Vec3::new(GROSOR_DEL_TALLO, largo, GROSOR_DEL_TALLO),
                Quat::IDENTITY,
                mina.lugar - Vec3::Y * largo * 0.5,
            );
            Some((Pieza::Tallo, forma, 0.0))
        }));
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.lista.iter().map(|mina| {
            let latido = 0.55 + 0.45 * (self.tiempo * RITMO_DEL_LATIDO + mina.fase).sin();
            Resplandor::redondo(mina.lugar, RADIO * 1.9, ROJO).atenuado(latido)
        })
    }

    pub fn blancos(&self, avance: f32) -> impl Iterator<Item = Blanco> + '_ {
        self.lista.iter().map(move |mina| Blanco {
            centro: mina.lugar,
            velocidad: Vec3::Z * avance,
            radio: RADIO,
        })
    }

    #[cfg(test)]
    pub fn lugares(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.lista.iter().map(|mina| mina.lugar)
    }

    fn sembrar(&mut self) {
        let lado = if self.azar.fraccion() < 0.5 {
            -1.0
        } else {
            1.0
        };
        let paso = PASO_DEL_RACIMO * Vec3::new(lado, self.azar.entre(-1.0, 1.0), 1.0);
        let centro = Vec3::new(
            self.azar.entre(-ZONA.x, ZONA.x),
            self.azar.entre(-ZONA.y, ZONA.y),
            ENTRADA,
        );
        for puesto in 0..MINAS_POR_RACIMO {
            let desde_el_medio = puesto as f32 - (MINAS_POR_RACIMO - 1) as f32 * 0.5;
            self.lista.push(Mina {
                lugar: centro + paso * desde_el_medio,
                fase: puesto as f32 * 1.7,
                mecha: None,
                raiz: None,
            });
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::{MINAS_POR_RACIMO, Minas, RADIO_DEL_ESTALLIDO_DE_MINA};
    use crate::juego::sucesos::Suceso;

    #[test]
    fn una_mina_encendida_hace_estallar_todo_su_racimo() {
        let mut minas = Minas::nuevas();
        minas.actualizar(0.02, 70.0, true, &mut Vec::new());
        assert_eq!(minas.lugares().count(), MINAS_POR_RACIMO);
        let primera = minas.lugares().next().unwrap_or_default();
        let baja = minas.recibir_disparo(primera, 0.5);
        assert_eq!(baja.map(|baja| baja.suceso), Some(Suceso::MinaEncendida));
        let mut estallidos = 0;
        for _ in 0..90 {
            minas.actualizar(0.02, 70.0, false, &mut Vec::new());
            for centro in minas.tomar_los_estallidos() {
                estallidos += 1;
                while minas
                    .recibir_disparo(centro, RADIO_DEL_ESTALLIDO_DE_MINA)
                    .is_some()
                {}
            }
        }
        assert_eq!(estallidos, MINAS_POR_RACIMO);
        assert_eq!(minas.lugares().count(), 0);
    }
}
