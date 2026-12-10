use super::piezas::Pieza;
use crate::motor::Resalte;

pub const RESALTE_ALIADO: Resalte = Resalte::de_borde([0.3, 0.95, 0.88], 0.45);
pub const RESALTE_ENEMIGO: Resalte = Resalte::de_borde([1.0, 0.16, 0.05], 1.25);
pub const RESALTE_DE_SILO: Resalte = Resalte::de_borde([1.0, 0.8, 0.55], 0.16);
pub const RESALTE_DEL_CAMPO: Resalte = Resalte::de_borde([1.0, 0.85, 0.6], 0.08);

const COLOR_DEL_GOLPE_RECIENTE: [f32; 3] = [1.0, 1.0, 0.96];
const COLOR_DEL_GOLPE_QUE_SE_APAGA: [f32; 3] = [1.0, 0.5, 0.14];
const FUERZA_MAXIMA_DEL_GOLPE: f32 = 0.7;

pub fn resalte_de_cobre(marca_del_golpe: f32) -> Resalte {
    if marca_del_golpe <= 0.0 {
        return RESALTE_ALIADO;
    }
    let color = std::array::from_fn(|canal| {
        let apagado = COLOR_DEL_GOLPE_QUE_SE_APAGA[canal];
        apagado + (COLOR_DEL_GOLPE_RECIENTE[canal] - apagado) * marca_del_golpe
    });
    RESALTE_ALIADO.con_destello(color, marca_del_golpe * FUERZA_MAXIMA_DEL_GOLPE)
}

pub fn resalte_de_pieza(pieza: Pieza) -> Resalte {
    match pieza {
        Pieza::Acero
        | Pieza::Naranja
        | Pieza::Madera
        | Pieza::Espantapajaros
        | Pieza::Fumigador => RESALTE_ENEMIGO,
        Pieza::TerrazaDeTrigo | Pieza::TerrazaDeHuerto => RESALTE_DEL_CAMPO,
        Pieza::Toxico | Pieza::Nube | Pieza::Ojo => Resalte::NEUTRO,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{
        RESALTE_ALIADO, RESALTE_DEL_CAMPO, RESALTE_ENEMIGO, resalte_de_cobre, resalte_de_pieza,
    };
    use crate::juego::piezas::Pieza;
    use crate::motor::Resalte;

    #[test]
    fn cobre_sin_golpes_solo_lleva_su_borde_aliado() {
        assert_eq!(resalte_de_cobre(0.0), RESALTE_ALIADO);
        assert_ne!(resalte_de_cobre(1.0), RESALTE_ALIADO);
    }

    #[test]
    fn el_cuerpo_de_los_enemigos_resalta_y_el_campo_apenas() {
        assert_eq!(resalte_de_pieza(Pieza::Acero), RESALTE_ENEMIGO);
        assert_eq!(resalte_de_pieza(Pieza::Espantapajaros), RESALTE_ENEMIGO);
        assert_eq!(resalte_de_pieza(Pieza::Fumigador), RESALTE_ENEMIGO);
        assert_eq!(resalte_de_pieza(Pieza::TerrazaDeTrigo), RESALTE_DEL_CAMPO);
        assert_eq!(resalte_de_pieza(Pieza::Toxico), Resalte::NEUTRO);
    }
}
