use glam::{Mat4, Vec2, Vec3};

use super::proyectiles::Impacto;
use crate::utilidades::factor_de_suavizado;

const TAMANIO: f32 = 24.0;
const RADIO_DE_CHOQUE: f32 = 7.5;
const GIRO_DEL_MODELO: f32 = 0.0;
const PROFUNDIDAD_DE_ENTRADA: f32 = -430.0;
const DISTANCIA_DE_ACECHO: f32 = -80.0;
const LIMITE_TRASERO: f32 = 35.0;
const VELOCIDAD_DE_ENTRADA: f32 = 190.0;
const VELOCIDAD_DE_EMBESTIDA: f32 = 165.0;
const DURACION_DEL_ACECHO: f32 = 2.8;
const TIEMPO_DE_PUNTERIA_FIJA: f32 = 0.95;
const RAPIDEZ_DE_PUNTERIA: f32 = 2.4;
const GIRO_EN_CALMA: f32 = 1.5;
const GIRO_AL_EMBESTIR: f32 = 18.0;
const ZONA_DE_VUELO: Vec2 = Vec2::new(30.0, 17.0);
const DURACION_DEL_DESTELLO: f32 = 0.045;
const PAUSA_ENTRE_DESTELLOS: f32 = 0.333;
const FUERZA_DEL_DESTELLO: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fase {
    Entrada,
    Acecho,
    Embestida,
}

pub struct Trillador {
    fase: Fase,
    posicion: Vec3,
    tiempo_en_fase: f32,
    giro: f32,
    vida: u32,
    vida_inicial: u32,
    destello: f32,
    pausa_del_destello: f32,
}

impl Trillador {
    pub fn nuevo(vida: u32, objetivo: Vec2) -> Self {
        Self {
            fase: Fase::Entrada,
            posicion: objetivo.extend(PROFUNDIDAD_DE_ENTRADA),
            tiempo_en_fase: 0.0,
            giro: 0.0,
            vida,
            vida_inicial: vida,
            destello: 0.0,
            pausa_del_destello: 0.0,
        }
    }

    pub fn actualizar(&mut self, delta: f32, objetivo: Vec2) -> bool {
        self.tiempo_en_fase += delta;
        self.giro += self.velocidad_de_giro() * delta;
        match self.fase {
            Fase::Entrada => {
                self.apuntar(objetivo, delta);
                self.posicion.z += VELOCIDAD_DE_ENTRADA * delta;
                if self.posicion.z >= DISTANCIA_DE_ACECHO {
                    self.pasar_a(Fase::Acecho);
                }
            }
            Fase::Acecho => {
                if self.tiempo_en_fase < DURACION_DEL_ACECHO - TIEMPO_DE_PUNTERIA_FIJA {
                    self.apuntar(objetivo, delta);
                }
                if self.tiempo_en_fase >= DURACION_DEL_ACECHO {
                    self.pasar_a(Fase::Embestida);
                    return true;
                }
            }
            Fase::Embestida => {
                self.posicion.z += VELOCIDAD_DE_EMBESTIDA * delta;
                if self.posicion.z > LIMITE_TRASERO {
                    self.posicion = objetivo.extend(PROFUNDIDAD_DE_ENTRADA);
                    self.pasar_a(Fase::Entrada);
                }
            }
        }
        false
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Impacto> {
        if !self.toca(punto, radio) {
            return None;
        }
        self.vida = self.vida.saturating_sub(1);
        if self.pausa_del_destello <= 0.0 {
            self.destello = DURACION_DEL_DESTELLO;
            self.pausa_del_destello = PAUSA_ENTRE_DESTELLOS;
        }
        let fue_destruido = self.vida == 0;
        Some(Impacto {
            lugar: if fue_destruido { self.posicion } else { punto },
            fue_destruido,
        })
    }

    pub fn toca(&self, punto: Vec3, radio: f32) -> bool {
        let alcance = RADIO_DE_CHOQUE + radio;
        self.posicion.distance_squared(punto) <= alcance * alcance
    }

    pub fn posicion(&self) -> Vec3 {
        self.posicion
    }

    pub fn apagar_destello(&mut self, delta: f32) {
        self.destello = (self.destello - delta).max(0.0);
        self.pausa_del_destello = (self.pausa_del_destello - delta).max(0.0);
    }

    pub fn destello(&self) -> f32 {
        if self.destello > 0.0 {
            FUERZA_DEL_DESTELLO
        } else {
            0.0
        }
    }

    pub fn radio(&self) -> f32 {
        RADIO_DE_CHOQUE
    }

    pub fn vida_restante(&self) -> f32 {
        self.vida as f32 / self.vida_inicial.max(1) as f32
    }

    pub fn transformacion(&self) -> Mat4 {
        Mat4::from_translation(self.posicion)
            * Mat4::from_rotation_z(self.giro)
            * Mat4::from_rotation_y(GIRO_DEL_MODELO)
            * Mat4::from_scale(Vec3::splat(TAMANIO))
    }

    fn pasar_a(&mut self, fase: Fase) {
        self.fase = fase;
        self.tiempo_en_fase = 0.0;
    }

    fn apuntar(&mut self, objetivo: Vec2, delta: f32) {
        let destino = objetivo.clamp(-ZONA_DE_VUELO, ZONA_DE_VUELO);
        let avance = factor_de_suavizado(RAPIDEZ_DE_PUNTERIA, delta);
        let lugar = self.posicion.truncate().lerp(destino, avance);
        self.posicion = lugar.extend(self.posicion.z);
    }

    fn velocidad_de_giro(&self) -> f32 {
        match self.fase {
            Fase::Entrada => GIRO_EN_CALMA,
            Fase::Embestida => GIRO_AL_EMBESTIR,
            Fase::Acecho => {
                let tension = (self.tiempo_en_fase / DURACION_DEL_ACECHO).clamp(0.0, 1.0);
                GIRO_EN_CALMA + (GIRO_AL_EMBESTIR - GIRO_EN_CALMA) * tension * tension
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DISTANCIA_DE_ACECHO, Fase, PROFUNDIDAD_DE_ENTRADA, Trillador};
    use glam::{Vec2, Vec3};

    const CUADRO: f32 = 1.0 / 60.0;

    fn avanzar_hasta(trillador: &mut Trillador, fase: Fase, objetivo: Vec2) -> bool {
        let mut embistio = false;
        for _ in 0..3000 {
            embistio |= trillador.actualizar(CUADRO, objetivo);
            if trillador.fase == fase {
                return embistio;
            }
        }
        panic!("el trillador nunca llego a la fase {fase:?}");
    }

    #[test]
    fn entra_acecha_embiste_y_vuelve_a_entrar() {
        let mut trillador = Trillador::nuevo(10, Vec2::ZERO);
        assert!(!avanzar_hasta(&mut trillador, Fase::Acecho, Vec2::ZERO));
        assert!(trillador.posicion().z >= DISTANCIA_DE_ACECHO);
        assert!(avanzar_hasta(&mut trillador, Fase::Embestida, Vec2::ZERO));
        avanzar_hasta(&mut trillador, Fase::Entrada, Vec2::ZERO);
        assert!(trillador.posicion().z <= PROFUNDIDAD_DE_ENTRADA + 10.0);
    }

    #[test]
    fn la_embestida_no_sigue_a_la_nave() {
        let mut trillador = Trillador::nuevo(10, Vec2::ZERO);
        avanzar_hasta(&mut trillador, Fase::Embestida, Vec2::ZERO);
        let antes = trillador.posicion().truncate();
        trillador.actualizar(0.2, Vec2::new(25.0, 10.0));
        assert_eq!(trillador.posicion().truncate(), antes);
    }

    #[test]
    fn los_disparos_le_quitan_vida_hasta_destruirlo() {
        let mut trillador = Trillador::nuevo(2, Vec2::ZERO);
        let lugar = trillador.posicion();
        assert!(
            trillador
                .recibir_disparo(lugar + Vec3::X * 500.0, 0.5)
                .is_none()
        );
        let primero = trillador
            .recibir_disparo(lugar, 0.5)
            .map(|impacto| impacto.fue_destruido);
        assert_eq!(primero, Some(false));
        assert_eq!(trillador.vida_restante(), 0.5);
        let segundo = trillador
            .recibir_disparo(lugar, 0.5)
            .map(|impacto| impacto.fue_destruido);
        assert_eq!(segundo, Some(true));
    }

    #[test]
    fn disparando_sin_parar_destella_como_mucho_tres_veces_por_segundo() {
        let mut trillador = Trillador::nuevo(500, Vec2::ZERO);
        let lugar = trillador.posicion();
        let mut encendidos = 0;
        let mut estaba_encendido = false;
        for cuadro in 0..60 {
            if cuadro % 7 == 0 {
                trillador.recibir_disparo(lugar, 0.5);
            }
            let encendido = trillador.destello() > 0.0;
            encendidos += u32::from(encendido && !estaba_encendido);
            estaba_encendido = encendido;
            trillador.apagar_destello(CUADRO);
        }
        assert!((1..=3).contains(&encendidos));
    }
}
