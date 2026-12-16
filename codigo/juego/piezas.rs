use glam::Mat4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pieza {
    TerrazaFlotante,
    Espantapajaros,
    Fumigador,
    Desgranadora,
    Empacadora,
    Tolva,
    Paca,
    Escudo,
    Mina,
    Tallo,
    Trasplantadora,
    Achicadora,
}

pub const TODAS_LAS_PIEZAS: [Pieza; 12] = [
    Pieza::TerrazaFlotante,
    Pieza::Espantapajaros,
    Pieza::Fumigador,
    Pieza::Desgranadora,
    Pieza::Empacadora,
    Pieza::Tolva,
    Pieza::Paca,
    Pieza::Escudo,
    Pieza::Mina,
    Pieza::Tallo,
    Pieza::Trasplantadora,
    Pieza::Achicadora,
];

pub const DURACION_DEL_DESTELLO: f32 = 0.07;
const FINAL_DEL_DESTELLO: f32 = 0.03;
const FUERZA_DEL_DESTELLO: f32 = 0.9;
const FUERZA_AL_APAGARSE: f32 = 0.45;

pub type Piezas = Vec<(Pieza, Mat4, f32)>;

pub fn fuerza_del_destello(restante: f32) -> f32 {
    if restante > FINAL_DEL_DESTELLO {
        FUERZA_DEL_DESTELLO
    } else if restante > 0.0 {
        FUERZA_AL_APAGARSE
    } else {
        0.0
    }
}

pub fn apagar_destello(restante: &mut f32, delta: f32) {
    *restante = (*restante - delta).max(0.0);
}

#[cfg(test)]
mod pruebas {
    use super::{DURACION_DEL_DESTELLO, apagar_destello, fuerza_del_destello};

    #[test]
    fn el_destello_es_fuerte_y_se_apaga_en_setenta_milisegundos() {
        let mut restante = DURACION_DEL_DESTELLO;
        assert_eq!(fuerza_del_destello(restante), 0.9);
        apagar_destello(&mut restante, 0.05);
        assert_eq!(fuerza_del_destello(restante), 0.45);
        apagar_destello(&mut restante, 0.05);
        assert_eq!(fuerza_del_destello(restante), 0.0);
    }
}
