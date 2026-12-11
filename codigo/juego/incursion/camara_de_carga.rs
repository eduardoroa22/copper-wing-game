use glam::{Vec2, Vec3};

use super::contrato::PasoDeIncursion;
use super::escoltas::Escuadrilla;
use super::regulador::{RADIO_DEL_REGULADOR, Regulador, VELOCIDAD_DEL_TIRO, VIDA_DEL_REGULADOR};
use crate::juego::amenazas::{Baja, Blanco};
use crate::juego::sucesos::Suceso;

const PROFUNDIDAD_DE_LOS_REGULADORES: f32 = -105.0;
const LUGARES: [Vec2; 3] = [
    Vec2::new(-20.0, 9.0),
    Vec2::new(20.0, 9.0),
    Vec2::new(0.0, -9.0),
];
const PRIMERAS_ESPERAS: [f32; 3] = [1.6, 2.7, 3.8];
const SEMILLA_DE_LA_DEFENSA: u32 = 5151;
const PROFUNDIDAD_DE_LA_DEFENSA: f32 = -82.0;
const PRIMERA_OLEADA: f32 = 2.5;
const ESPERA_ENTRE_OLEADAS: f32 = 6.5;
const SEGADORES_POR_OLEADA: usize = 3;
const SEGADORES_MAXIMOS: usize = 5;
const SALIDA_POR_EL_FLANCO: Vec2 = Vec2::new(46.0, 4.0);
const PUESTOS_DE_LA_DEFENSA: [Vec2; 3] = [
    Vec2::new(16.0, 12.0),
    Vec2::new(10.0, 0.0),
    Vec2::new(16.0, -10.0),
];
const ESPERA_DEL_BIDON: f32 = 10.0;
const LUGAR_DEL_BIDON: Vec3 = Vec3::new(12.0, -4.0, -75.0);
const SEGADORES_DEL_ENJAMBRE_DESDE: f32 = 3.0;
const ROTURA_PARA_CAPTURAS: f32 = 1.0;

pub struct CamaraDeCarga {
    pub(super) reguladores: [Regulador; 3],
    pub(super) defensa: Escuadrilla,
    tiempo: f32,
    esta_activa: bool,
    esta_despejada: bool,
    espera_de_oleada: f32,
    espera_de_bidon: f32,
    oleadas: u32,
    rotura_para_capturas: bool,
}

impl Default for CamaraDeCarga {
    fn default() -> Self {
        Self {
            reguladores: std::array::from_fn(|indice| {
                let lugar = LUGARES[indice].extend(PROFUNDIDAD_DE_LOS_REGULADORES);
                Regulador::nuevo(lugar, PRIMERAS_ESPERAS[indice])
            }),
            defensa: Escuadrilla::nueva(SEMILLA_DE_LA_DEFENSA, PROFUNDIDAD_DE_LA_DEFENSA),
            tiempo: 0.0,
            esta_activa: false,
            esta_despejada: false,
            espera_de_oleada: PRIMERA_OLEADA,
            espera_de_bidon: ESPERA_DEL_BIDON,
            oleadas: 0,
            rotura_para_capturas: super::depuracion_de_sabotaje::romper_un_regulador(),
        }
    }
}

impl CamaraDeCarga {
    pub fn activar(&mut self) {
        *self = Self {
            esta_activa: true,
            ..Self::default()
        };
    }

    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion) {
        if !self.esta_activa || self.esta_despejada {
            return;
        }
        let delta = paso.delta;
        self.tiempo += delta;
        let objetivo = paso.posicion_de_nave.extend(0.0);
        for regulador in &mut self.reguladores {
            if regulador.actualizar(delta) {
                let origen = regulador.boca();
                let rumbo = (objetivo - origen).normalize_or(Vec3::Z);
                paso.disparos.lanzar(origen, rumbo * VELOCIDAD_DEL_TIRO);
            }
        }
        self.lanzar_defensa(delta);
        if self.rotura_para_capturas && self.tiempo > ROTURA_PARA_CAPTURAS {
            self.rotura_para_capturas = false;
            let regulador = &mut self.reguladores[0];
            for _ in 0..VIDA_DEL_REGULADOR {
                regulador.recibir(regulador.nucleo(), RADIO_DEL_REGULADOR);
            }
        }
        self.espera_de_bidon -= delta;
        if self.espera_de_bidon <= 0.0 {
            self.espera_de_bidon = ESPERA_DEL_BIDON;
            let lado = if self.oleadas.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            paso.recolectables
                .soltar_bidon(LUGAR_DEL_BIDON * Vec3::new(lado, 1.0, 1.0));
        }
        self.defensa.actualizar(paso);
        if self.reguladores.iter().all(Regulador::esta_roto) {
            self.esta_despejada = true;
            self.defensa.vaciar();
            paso.sucesos.push(Suceso::AvisoAnexoTres);
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if !self.esta_activa || self.esta_despejada {
            return None;
        }
        if let Some(lugar) = self.defensa.derribar_en(punto, radio) {
            return Some(Baja {
                lugar,
                suceso: Suceso::SegadorDerribado,
            });
        }
        self.reguladores.iter_mut().find_map(|regulador| {
            let rompe = regulador.recibir(punto, radio)?;
            Some(Baja {
                lugar: if rompe { regulador.nucleo() } else { punto },
                suceso: if rompe {
                    Suceso::ReguladorRoto
                } else {
                    Suceso::ImpactoEnJefe
                },
            })
        })
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        let en_combate = self.esta_activa && !self.esta_despejada;
        self.reguladores
            .iter()
            .filter(move |regulador| en_combate && !regulador.esta_roto())
            .map(|regulador| Blanco {
                centro: regulador.nucleo(),
                velocidad: Vec3::ZERO,
                radio: RADIO_DEL_REGULADOR,
            })
            .chain(self.defensa.blancos().filter(move |_| en_combate))
    }

    pub fn fraccion_restante(&self) -> f32 {
        if !self.esta_activa || self.esta_despejada {
            return 0.0;
        }
        let vida: u32 = self.reguladores.iter().map(Regulador::vida).sum();
        vida as f32 / (VIDA_DEL_REGULADOR * self.reguladores.len() as u32) as f32
    }

    pub fn pide_segadores(&self) -> bool {
        self.esta_activa && !self.esta_despejada && self.tiempo >= SEGADORES_DEL_ENJAMBRE_DESDE
    }

    pub fn esta_activa(&self) -> bool {
        self.esta_activa
    }

    pub fn esta_despejada(&self) -> bool {
        self.esta_despejada
    }

    fn lanzar_defensa(&mut self, delta: f32) {
        self.espera_de_oleada -= delta;
        let hay_sitio = self.defensa.cantidad() + SEGADORES_POR_OLEADA <= SEGADORES_MAXIMOS;
        if self.espera_de_oleada > 0.0 || !hay_sitio {
            return;
        }
        self.espera_de_oleada = ESPERA_ENTRE_OLEADAS;
        let lado = if self.oleadas.is_multiple_of(2) {
            -1.0
        } else {
            1.0
        };
        self.oleadas += 1;
        let flanco = Vec2::new(lado, 1.0);
        for puesto in PUESTOS_DE_LA_DEFENSA {
            let salida = SALIDA_POR_EL_FLANCO * flanco + Vec2::Y * puesto.y * 0.5;
            self.defensa.lanzar(
                salida.extend(PROFUNDIDAD_DE_LA_DEFENSA - 25.0),
                puesto * flanco,
            );
        }
    }
}
