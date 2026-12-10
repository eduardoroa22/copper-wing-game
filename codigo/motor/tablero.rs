use glam::Vec2;

const ASPECTO_DE_REFERENCIA: f32 = 16.0 / 9.0;
const ESCALA_MINIMA: f32 = 0.5;

pub const ABAJO_AL_CENTRO: Vec2 = Vec2::new(0.0, -1.0);
pub const ARRIBA_AL_CENTRO: Vec2 = Vec2::new(0.0, 1.0);

pub fn escala_del_tablero(aspecto: f32) -> f32 {
    (aspecto / ASPECTO_DE_REFERENCIA).clamp(ESCALA_MINIMA, 1.0)
}

pub fn punto_del_tablero(ancla: Vec2, desplazamiento: Vec2, aspecto: f32) -> Vec2 {
    let escala = escala_del_tablero(aspecto);
    ancla + desplazamiento * Vec2::new(escala / aspecto, escala)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Recuadro {
    pub ancla: Vec2,
    pub esquina: Vec2,
    pub tamanio: Vec2,
}

impl Recuadro {
    pub fn en_pantalla(&self, aspecto: f32) -> [f32; 4] {
        let desde = punto_del_tablero(self.ancla, self.esquina, aspecto);
        let hasta = punto_del_tablero(self.ancla, self.esquina + self.tamanio, aspecto);
        [desde.x, desde.y, hasta.x, hasta.y]
    }

    pub fn en_pixeles(&self, ancho: f32, alto: f32) -> [f32; 4] {
        let [izquierda, abajo, derecha, arriba] = self.en_pantalla(ancho / alto);
        [
            (izquierda + 1.0) * 0.5 * ancho,
            (1.0 - arriba) * 0.5 * alto,
            (derecha - izquierda) * 0.5 * ancho,
            (arriba - abajo) * 0.5 * alto,
        ]
    }
}

#[cfg(test)]
mod pruebas {
    use super::{ABAJO_AL_CENTRO, Recuadro, escala_del_tablero};
    use glam::Vec2;

    #[test]
    fn en_pantalla_ancha_no_se_encoge_y_en_estrecha_si() {
        assert_eq!(escala_del_tablero(16.0 / 9.0), 1.0);
        assert_eq!(escala_del_tablero(21.0 / 9.0), 1.0);
        assert!((escala_del_tablero(4.0 / 3.0) - 0.75).abs() < 1e-5);
        assert_eq!(escala_del_tablero(0.5), 0.5);
    }

    #[test]
    fn un_recuadro_abajo_al_centro_cae_en_sus_pixeles() {
        let recuadro = Recuadro {
            ancla: ABAJO_AL_CENTRO,
            esquina: Vec2::new(-0.5, 0.0),
            tamanio: Vec2::new(1.0, 0.5),
        };
        let [izquierda, arriba, ancho, alto] = recuadro.en_pixeles(1280.0, 720.0);
        assert!((izquierda - 460.0).abs() < 1e-3);
        assert!((arriba - 540.0).abs() < 1e-3);
        assert!((ancho - 360.0).abs() < 1e-3);
        assert!((alto - 180.0).abs() < 1e-3);
    }
}
