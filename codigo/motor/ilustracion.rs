use glam::{Vec2, Vec3};

use super::Camara;
use super::tablero::Recuadro;

const PANTALLA_COMPLETA: [f32; 4] = [-1.0, -1.0, 1.0, 1.0];
const IMAGEN_ENTERA: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const DISTANCIA_DE_REFERENCIA: f32 = 30.0;
const DESPLAZAMIENTO_MAXIMO: f32 = 0.08;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IdIlustracion(pub(super) usize);

#[cfg(test)]
impl IdIlustracion {
    pub fn de_prueba(indice: usize) -> Self {
        Self(indice)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ilustracion {
    pub id: IdIlustracion,
    pub destino: [f32; 4],
    pub recorte: [f32; 4],
    pub zoom: f32,
    pub desplazamiento: Vec2,
    pub opacidad: f32,
    pub marco: Option<Recuadro>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Astro {
    pub id: IdIlustracion,
    pub centro: Vec2,
    pub radio: f32,
    pub paralaje: f32,
    pub visibilidad: f32,
}

impl Ilustracion {
    pub fn a_pantalla_completa(id: IdIlustracion) -> Self {
        Self {
            id,
            destino: PANTALLA_COMPLETA,
            recorte: IMAGEN_ENTERA,
            zoom: 1.0,
            desplazamiento: Vec2::ZERO,
            opacidad: 1.0,
            marco: None,
        }
    }

    pub fn en_recuadro(id: IdIlustracion, marco: Recuadro) -> Self {
        Self {
            marco: Some(marco),
            ..Self::a_pantalla_completa(id)
        }
    }

    pub fn destino_en_pantalla(&self, aspecto_de_pantalla: f32) -> [f32; 4] {
        self.marco
            .map_or(self.destino, |marco| marco.en_pantalla(aspecto_de_pantalla))
    }

    pub fn con_acercamiento(self, avance: f32, zoom_final: f32, deriva: Vec2) -> Self {
        let avance = avance.clamp(0.0, 1.0);
        let suave = avance * avance * (3.0 - 2.0 * avance);
        let lineal = 0.35 * avance + 0.65 * suave;
        Self {
            zoom: 1.0 + (zoom_final - 1.0) * lineal,
            desplazamiento: deriva * lineal,
            ..self
        }
    }

    pub fn aspecto_del_destino(&self, aspecto_de_pantalla: f32) -> f32 {
        let [izquierda, abajo, derecha, arriba] = self.destino_en_pantalla(aspecto_de_pantalla);
        let alto = (arriba - abajo).abs().max(f32::EPSILON);
        (derecha - izquierda).abs() / alto * aspecto_de_pantalla
    }
}

pub fn ventana_de_uv(
    ilustracion: &Ilustracion,
    aspecto_imagen: f32,
    aspecto_destino: f32,
) -> [f32; 4] {
    let [desde_u, desde_v, hasta_u, hasta_v] = ilustracion.recorte;
    let tamanio = Vec2::new(hasta_u - desde_u, hasta_v - desde_v)
        .abs()
        .max(Vec2::splat(1e-6));
    let aspecto_del_recorte = aspecto_imagen * tamanio.x / tamanio.y;
    let cubierto = if aspecto_del_recorte > aspecto_destino {
        Vec2::new(tamanio.x * aspecto_destino / aspecto_del_recorte, tamanio.y)
    } else {
        Vec2::new(tamanio.x, tamanio.y * aspecto_del_recorte / aspecto_destino)
    };
    let ventana = cubierto / ilustracion.zoom.max(1.0);
    let origen = Vec2::new(desde_u, desde_v).min(Vec2::new(hasta_u, hasta_v));
    let holgura = (tamanio - ventana) * 0.5;
    let centro_del_recorte = origen + tamanio * 0.5;
    let centro =
        centro_del_recorte + (ilustracion.desplazamiento * tamanio).clamp(-holgura, holgura);
    let esquina = centro - ventana * 0.5;
    [
        esquina.x,
        esquina.y,
        esquina.x + ventana.x,
        esquina.y + ventana.y,
    ]
}

pub fn desplazamiento_por_paralaje(camara: &Camara, aspecto: f32, fuerza: f32) -> Vec2 {
    let direccion = (camara.objetivo - camara.posicion).normalize_or(Vec3::NEG_Z);
    let guiniada = direccion.x.atan2(-direccion.z);
    let cabeceo = direccion.y.clamp(-1.0, 1.0).asin();
    let tangente = (camara.campo_visual * 0.5).tan().max(0.01);
    let escala = Vec2::new(1.0 / (tangente * aspecto.max(0.01)), 1.0 / tangente);
    let giro = Vec2::new(guiniada, cabeceo) * escala;
    let traslado = camara.posicion.truncate() * escala / DISTANCIA_DE_REFERENCIA;
    (-(giro + traslado) * fuerza).clamp(
        Vec2::splat(-DESPLAZAMIENTO_MAXIMO),
        Vec2::splat(DESPLAZAMIENTO_MAXIMO),
    )
}

pub fn destino_del_astro(astro: &Astro, camara: &Camara, aspecto: f32) -> [f32; 4] {
    let centro = astro.centro + desplazamiento_por_paralaje(camara, aspecto, astro.paralaje);
    let medio = Vec2::new(astro.radio / aspecto.max(0.01), astro.radio);
    [
        centro.x - medio.x,
        centro.y - medio.y,
        centro.x + medio.x,
        centro.y + medio.y,
    ]
}

#[cfg(test)]
#[path = "pruebas_de_ilustraciones.rs"]
mod pruebas;
