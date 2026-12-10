use glam::{Mat4, Vec2, Vec3};

use super::campo_de_silos::CampoDeSilos;
use super::nave::{CASCO_COMPLETO, Nave, RADIO_DE_CHOQUE};
use crate::motor::{Almacen, Ambiente, Camara, Entrada, Escena, IdModelo, Interfaz, Juego, Tecla};
use crate::utilidades::{Resultado, factor_de_suavizado};

const VELOCIDAD_DE_CRUCERO: f32 = 70.0;
const VELOCIDAD_DE_TURBO: f32 = 150.0;
const RAPIDEZ_DEL_TURBO: f32 = 3.0;
const SEGUIMIENTO_DE_CAMARA: f32 = 0.88;
const RAPIDEZ_DE_CAMARA: f32 = 3.2;
const DISTANCIA_DE_CAMARA: f32 = 9.0;
const ALTURA_DE_CAMARA: f32 = 2.0;
const DISTANCIA_DE_MIRA: f32 = 30.0;
const CAMPO_VISUAL_EN_GRADOS: f32 = 60.0;
const CAMPO_VISUAL_EXTRA_DEL_TURBO: f32 = 16.0;
const DISTANCIA_DE_NIEBLA: f32 = 470.0;
const COLOR_DE_NIEBLA: Vec3 = Vec3::new(0.86, 0.33, 0.10);
const DIRECCION_DE_LUZ: Vec3 = Vec3::new(0.25, 0.55, -0.8);
const LUGAR_DE_LA_COSECHADORA: Vec3 = Vec3::new(40.0, 38.0, -400.0);
const TAMANIO_DE_LA_COSECHADORA: f32 = 250.0;
const FUERZA_DE_SACUDIDA: f32 = 0.7;
const RAPIDEZ_DE_CALMA: f32 = 3.5;
const RITMO_DE_SACUDIDA: Vec2 = Vec2::new(61.0, 47.0);

pub struct Partida {
    nave: Nave,
    silos: CampoDeSilos,
    centro_de_camara: Vec2,
    turbo: f32,
    sacudida: f32,
    destello: f32,
    tiempo: f32,
    modelo_de_nave: IdModelo,
    modelo_de_silo: IdModelo,
    modelo_de_cosechadora: IdModelo,
}

impl Partida {
    fn reiniciar(&mut self) {
        self.nave = Nave::default();
        self.silos = CampoDeSilos::nuevo();
        self.centro_de_camara = Vec2::ZERO;
        self.turbo = 0.0;
    }

    fn velocidad_de_avance(&self) -> f32 {
        VELOCIDAD_DE_CRUCERO + (VELOCIDAD_DE_TURBO - VELOCIDAD_DE_CRUCERO) * self.turbo
    }

    fn regular_turbo(&mut self, entrada: &Entrada, delta: f32) {
        let quiere_turbo = entrada.esta_pulsada(Tecla::Space) && !self.nave.esta_derribada();
        let objetivo = if quiere_turbo { 1.0 } else { 0.0 };
        self.turbo += (objetivo - self.turbo) * factor_de_suavizado(RAPIDEZ_DEL_TURBO, delta);
    }

    fn resolver_choques(&mut self) {
        let lugar = self.nave.posicion().extend(0.0);
        let Some(alejamiento) = self.silos.chocar_con(lugar, RADIO_DE_CHOQUE) else {
            return;
        };
        if self.nave.recibir_golpe(alejamiento.truncate()) {
            self.sacudida = 1.0;
            self.destello = 1.0;
        }
    }

    fn calmar_efectos(&mut self, delta: f32) {
        let calma = factor_de_suavizado(RAPIDEZ_DE_CALMA, delta);
        self.sacudida -= self.sacudida * calma;
        self.destello -= self.destello * calma;
    }

    fn seguir_con_la_camara(&mut self, delta: f32) {
        let destino = self.nave.posicion() * SEGUIMIENTO_DE_CAMARA;
        let avance = factor_de_suavizado(RAPIDEZ_DE_CAMARA, delta);
        self.centro_de_camara = self.centro_de_camara.lerp(destino, avance);
    }

    fn camara(&self) -> Camara {
        let temblor = Vec2::new(
            (self.tiempo * RITMO_DE_SACUDIDA.x).sin(),
            (self.tiempo * RITMO_DE_SACUDIDA.y).cos(),
        ) * self.sacudida
            * FUERZA_DE_SACUDIDA;
        let centro = (self.centro_de_camara + temblor).extend(0.0);
        let campo_visual = CAMPO_VISUAL_EN_GRADOS + CAMPO_VISUAL_EXTRA_DEL_TURBO * self.turbo;
        Camara {
            posicion: centro + Vec3::new(0.0, ALTURA_DE_CAMARA, DISTANCIA_DE_CAMARA),
            objetivo: centro + Vec3::new(0.0, 0.0, -DISTANCIA_DE_MIRA),
            campo_visual: campo_visual.to_radians(),
            plano_cercano: 0.2,
            plano_lejano: 1200.0,
        }
    }

    fn interfaz(&self) -> Interfaz {
        Interfaz {
            avisos_de_borde: self.nave.avisos_de_borde(),
            destello: self.destello,
            barra: self.nave.casco_restante(),
            segmentos_de_barra: CASCO_COMPLETO,
        }
    }

    fn transformacion_de_la_cosechadora(&self) -> Mat4 {
        let lugar = LUGAR_DE_LA_COSECHADORA + self.centro_de_camara.extend(0.0);
        Mat4::from_translation(lugar) * Mat4::from_scale(Vec3::splat(TAMANIO_DE_LA_COSECHADORA))
    }
}

impl Juego for Partida {
    fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            nave: Nave::default(),
            silos: CampoDeSilos::nuevo(),
            centro_de_camara: Vec2::ZERO,
            turbo: 0.0,
            sacudida: 0.0,
            destello: 0.0,
            tiempo: 0.0,
            modelo_de_nave: almacen.cargar_modelo("nave_cobre.glb")?,
            modelo_de_silo: almacen.cargar_modelo("silo_flotante.glb")?,
            modelo_de_cosechadora: almacen.cargar_modelo("cosechadora.glb")?,
        })
    }

    fn actualizar(&mut self, entrada: &Entrada, delta: f32) {
        self.tiempo += delta;
        self.regular_turbo(entrada, delta);
        self.nave.actualizar(entrada.direccion(), delta);
        self.silos.actualizar(self.velocidad_de_avance(), delta);
        self.resolver_choques();
        self.calmar_efectos(delta);
        self.seguir_con_la_camara(delta);
        if self.nave.termino_de_caer() {
            self.reiniciar();
        }
    }

    fn componer(&self, escena: &mut Escena) {
        escena.camara = self.camara();
        escena.interfaz = self.interfaz();
        escena.ambiente = Ambiente {
            direccion_de_luz: DIRECCION_DE_LUZ,
            color_de_niebla: COLOR_DE_NIEBLA,
            distancia_de_niebla: DISTANCIA_DE_NIEBLA,
        };
        if self.nave.es_visible() {
            escena.agregar(self.modelo_de_nave, self.nave.transformacion());
        }
        escena.agregar(
            self.modelo_de_cosechadora,
            self.transformacion_de_la_cosechadora(),
        );
        for transformacion in self.silos.transformaciones() {
            escena.agregar(self.modelo_de_silo, transformacion);
        }
    }
}
