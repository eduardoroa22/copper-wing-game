use glam::{Mat4, Vec2, Vec3};

use super::actitud::Actitud;
use super::curva::Recorrido;
use super::formaciones::{Formacion, Puesto};
use super::holgura::apartar_de_la_nave;
use super::maniobras::retirarse;
use crate::utilidades::avance_entre;

const ENTRADA_AL_COMBATE: f32 = 1.5;
const AVISO_HASTA: f32 = 0.0;
const DURACION_DE_LA_RETIRADA: f32 = 5.0;
const FONDO_DE_LA_RETIRADA: f32 = -650.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Estilo {
    pub distancia: f32,
    pub fraccion_lejos: f32,
    pub fraccion_cerca: f32,
    pub amplitud: Vec2,
    pub ritmo: Vec2,
    pub alabeo: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cuerpo {
    pub tamanio: f32,
    pub medio: Vec3,
    pub radio: f32,
}

#[derive(Clone, Debug)]
pub struct Guion {
    pub recorrido: Recorrido,
    pub ancla: Vec2,
    pub puesto: Puesto,
    pub formacion: Formacion,
    pub lado: Option<Vec2>,
    pub sale_al_terminar: bool,
    pub espera: f32,
}

#[derive(Clone, Copy, Debug)]
struct Combate {
    ancla: Vec3,
    tiempo: f32,
}

#[derive(Clone, Debug)]
pub struct Vuelo {
    guion: Guion,
    estilo: Estilo,
    cuerpo: Cuerpo,
    fase: f32,
    reloj: f32,
    combate: Option<Combate>,
    termino: bool,
    posicion: Vec3,
    velocidad: Vec3,
    peligroso: bool,
    actitud: Actitud,
}

impl Vuelo {
    pub fn de_frente(ancla: Vec3, fase: f32, estilo: Estilo, cuerpo: Cuerpo) -> Self {
        let guion = Guion {
            recorrido: Recorrido::default(),
            ancla: Vec2::ZERO,
            puesto: Puesto {
                desplazamiento: Vec3::ZERO,
                retraso: 0.0,
            },
            formacion: super::formaciones::EN_FILA,
            lado: None,
            sale_al_terminar: false,
            espera: 0.0,
        };
        let mut vuelo = Self::coreografiado(guion, fase, estilo, cuerpo);
        vuelo.combate = Some(Combate { ancla, tiempo: 0.0 });
        vuelo.posicion = ancla;
        vuelo
    }

    pub fn coreografiado(guion: Guion, fase: f32, estilo: Estilo, cuerpo: Cuerpo) -> Self {
        let inicio = guion
            .recorrido
            .muestra(0.0)
            .map_or(Vec3::ZERO, |muestra| muestra.posicion);
        let posicion = inicio + guion.ancla.extend(0.0) + guion.puesto.desplazamiento;
        let velocidad = guion
            .recorrido
            .muestra(0.0)
            .map_or(Vec3::Z, |muestra| muestra.velocidad);
        Self {
            guion,
            estilo,
            cuerpo,
            fase,
            reloj: 0.0,
            combate: None,
            termino: false,
            posicion,
            velocidad,
            peligroso: false,
            actitud: Actitud::hacia(velocidad),
        }
    }

    pub fn actualizar(&mut self, delta: f32, avance: f32, nave: Vec2) {
        self.reloj += delta;
        let alabeo = match self.combate {
            Some(_) => self.combatir(delta, avance),
            None => {
                self.recorrer(nave);
                0.0
            }
        };
        let rumbo = if self.combate.is_some() {
            Vec3::Z
        } else {
            self.velocidad
        };
        if self.esta_activo() {
            self.actitud.seguir(rumbo, alabeo, delta);
        }
    }

    fn tiempo_en_el_recorrido(&self) -> f32 {
        self.reloj - self.guion.espera - self.guion.puesto.retraso
    }

    fn recorrer(&mut self, nave: Vec2) {
        let tiempo = self.tiempo_en_el_recorrido().max(0.0);
        let desplazamiento = self
            .guion
            .formacion
            .desplazamiento(&self.guion.puesto, tiempo);
        let ancla = self.guion.ancla.extend(0.0);
        let Some(muestra) = self.guion.recorrido.muestra(tiempo) else {
            if self.guion.sale_al_terminar {
                self.termino = true;
                return;
            }
            let final_ = self.guion.recorrido.final_().unwrap_or(Vec3::ZERO);
            self.combate = Some(Combate {
                ancla: final_ + ancla + desplazamiento,
                tiempo: 0.0,
            });
            return;
        };
        let mut posicion = muestra.posicion + ancla + desplazamiento;
        if let Some(lado) = self.guion.lado.filter(|_| !muestra.es_peligroso) {
            posicion = apartar_de_la_nave(posicion, nave, self.cuerpo.medio, lado);
        }
        self.posicion = posicion;
        self.velocidad = muestra.velocidad;
        self.peligroso = muestra.es_peligroso;
    }

    fn combatir(&mut self, delta: f32, avance: f32) -> f32 {
        let estilo = self.estilo;
        let Some(combate) = &mut self.combate else {
            return 0.0;
        };
        combate.tiempo += delta;
        let fraccion = if combate.ancla.z > estilo.distancia {
            estilo.fraccion_cerca
        } else {
            estilo.fraccion_lejos
        };
        combate.ancla.z += avance * fraccion * delta;
        let angulo = estilo.ritmo * combate.tiempo + Vec2::splat(self.fase);
        let entrada = avance_entre(combate.tiempo, 0.0, ENTRADA_AL_COMBATE);
        let vaiven = Vec2::new(angulo.x.sin(), angulo.y.cos());
        let ritmo = Vec2::new(angulo.x.cos(), -angulo.y.sin()) * estilo.ritmo;
        self.posicion = combate.ancla + (vaiven * estilo.amplitud * entrada).extend(0.0);
        self.velocidad = (ritmo * estilo.amplitud * entrada).extend(avance * fraccion);
        self.peligroso = true;
        -angulo.x.cos() * estilo.alabeo
    }

    pub fn retirarse(&mut self, altura: f32) {
        if self.combate.take().is_none() {
            return;
        }
        let desde = self.posicion;
        let salida = Vec3::new(desde.x, desde.y + altura, FONDO_DE_LA_RETIRADA);
        self.guion.recorrido = retirarse(desde, salida, DURACION_DE_LA_RETIRADA);
        self.guion.ancla = Vec2::ZERO;
        self.guion.puesto = Puesto {
            desplazamiento: Vec3::ZERO,
            retraso: 0.0,
        };
        self.guion.lado = None;
        self.guion.sale_al_terminar = true;
        self.guion.espera = 0.0;
        self.reloj = 0.0;
        self.peligroso = false;
    }

    pub fn acercar_el_ancla(&mut self, objetivo: Vec2, rapidez: f32, delta: f32) {
        if let Some(combate) = &mut self.combate {
            let lateral = combate.ancla.truncate();
            let paso = (objetivo - lateral).clamp_length_max(rapidez * delta);
            combate.ancla += paso.extend(0.0);
        }
    }

    pub fn esta_activo(&self) -> bool {
        !self.termino && (self.combate.is_some() || self.tiempo_en_el_recorrido() >= 0.0)
    }

    pub fn ha_terminado(&self, limite_trasero: f32) -> bool {
        self.termino || (self.combate.is_some() && self.posicion.z > limite_trasero)
    }

    pub fn es_peligroso(&self) -> bool {
        self.esta_activo() && self.peligroso
    }

    pub fn tiempo_en_combate(&self) -> Option<f32> {
        self.combate.map(|combate| combate.tiempo)
    }

    pub fn ancla_de_combate(&self) -> Option<Vec3> {
        self.combate.map(|combate| combate.ancla)
    }

    pub fn avisa_por_detras(&self) -> bool {
        let viene_de_atras = self.guion.lado.is_some();
        let aun_detras = !self.esta_activo() || self.posicion.z > AVISO_HASTA;
        viene_de_atras && self.combate.is_none() && !self.termino && aun_detras
    }

    pub fn posicion(&self) -> Vec3 {
        self.posicion
    }

    pub fn velocidad(&self) -> Vec3 {
        self.velocidad
    }

    #[cfg(test)]
    pub fn cuerpo(&self) -> Cuerpo {
        self.cuerpo
    }

    pub fn transformacion(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            Vec3::splat(self.cuerpo.tamanio),
            self.actitud.rotacion(),
            self.posicion,
        )
    }

    pub fn toca(&self, punto: Vec3, radio: f32) -> bool {
        let alcance = self.cuerpo.radio + radio;
        self.esta_activo() && self.posicion.distance_squared(punto) <= alcance * alcance
    }
}
