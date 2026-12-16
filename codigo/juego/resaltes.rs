use super::piezas::Pieza;
use crate::motor::Resalte;

pub const RESALTE_ALIADO: Resalte = Resalte::de_borde([0.3, 0.95, 0.88], 0.45);
const RESALTE_ENEMIGO_COLOR: [f32; 3] = [1.0, 0.16, 0.05];
const RESALTE_ENEMIGO_INTENSIDAD: f32 = 1.25;
pub const RESALTE_ENEMIGO: Resalte =
    Resalte::de_borde(RESALTE_ENEMIGO_COLOR, RESALTE_ENEMIGO_INTENSIDAD);
pub const RESALTE_DE_SILO: Resalte = Resalte::de_borde([1.0, 0.8, 0.55], 0.16);
pub const RESALTE_DEL_CAMPO: Resalte = Resalte::de_borde([1.0, 0.85, 0.6], 0.08);
pub const RESALTE_DE_SEMILLA: Resalte =
    Resalte::de_borde([1.0, 0.55, 0.05], 0.6).con_destello([1.0, 0.55, 0.02], 0.85);

const COLOR_DEL_GOLPE_RECIENTE: [f32; 3] = [1.0, 1.0, 0.96];
const COLOR_DEL_GOLPE_QUE_SE_APAGA: [f32; 3] = [1.0, 0.5, 0.14];
const FUERZA_MAXIMA_DEL_GOLPE: f32 = 0.7;
const COLOR_DEL_IMPACTO: [f32; 3] = [1.0, 0.97, 0.92];
const BORDE_DE_ACERO: [f32; 3] = [0.42, 0.48, 0.6];
const INTENSIDAD_DEL_BORDE_DE_ACERO: f32 = 0.3;
const SOMBRA_DE_ACERO: [f32; 3] = [0.035, 0.04, 0.055];
const OSCURIDAD_A_LO_LEJOS: f32 = 0.55;

pub fn resalte_con_impacto(resalte: Resalte, fuerza: f32) -> Resalte {
    if fuerza <= 0.0 {
        return resalte;
    }
    resalte.con_destello(COLOR_DEL_IMPACTO, fuerza)
}

pub fn resalte_de_la_cosechadora(lejania: f32) -> Resalte {
    if lejania <= 0.0 {
        return RESALTE_ENEMIGO;
    }
    let cercania = 1.0 - lejania;
    let [rojo, verde, azul] = std::array::from_fn(|canal| {
        BORDE_DE_ACERO[canal] + (RESALTE_ENEMIGO_COLOR[canal] - BORDE_DE_ACERO[canal]) * cercania
    });
    let intensidad = INTENSIDAD_DEL_BORDE_DE_ACERO
        + (RESALTE_ENEMIGO_INTENSIDAD - INTENSIDAD_DEL_BORDE_DE_ACERO) * cercania;
    Resalte::de_borde([rojo, verde, azul], intensidad)
        .con_destello(SOMBRA_DE_ACERO, OSCURIDAD_A_LO_LEJOS * lejania)
}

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
        Pieza::Espantapajaros
        | Pieza::Fumigador
        | Pieza::Desgranadora
        | Pieza::Empacadora
        | Pieza::Tolva
        | Pieza::Escudo
        | Pieza::Mina
        | Pieza::Trasplantadora
        | Pieza::Achicadora => RESALTE_ENEMIGO,
        Pieza::TerrazaFlotante | Pieza::Paca | Pieza::Tallo => RESALTE_DEL_CAMPO,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{
        RESALTE_ALIADO, RESALTE_DEL_CAMPO, RESALTE_ENEMIGO, resalte_con_impacto, resalte_de_cobre,
        resalte_de_la_cosechadora, resalte_de_pieza,
    };
    use crate::juego::piezas::Pieza;

    #[test]
    fn cobre_sin_golpes_solo_lleva_su_borde_aliado() {
        assert_eq!(resalte_de_cobre(0.0), RESALTE_ALIADO);
        assert_ne!(resalte_de_cobre(1.0), RESALTE_ALIADO);
    }

    #[test]
    fn el_cuerpo_de_los_enemigos_resalta_y_el_campo_apenas() {
        assert_eq!(resalte_de_pieza(Pieza::Espantapajaros), RESALTE_ENEMIGO);
        assert_eq!(resalte_de_pieza(Pieza::Fumigador), RESALTE_ENEMIGO);
        assert_eq!(resalte_de_pieza(Pieza::TerrazaFlotante), RESALTE_DEL_CAMPO);
    }

    #[test]
    fn el_impacto_solo_destella_mientras_dura() {
        assert_eq!(resalte_con_impacto(RESALTE_ENEMIGO, 0.0), RESALTE_ENEMIGO);
        assert_ne!(resalte_con_impacto(RESALTE_ENEMIGO, 0.9), RESALTE_ENEMIGO);
    }

    #[test]
    fn la_cosechadora_lejana_es_acero_oscuro_y_de_cerca_enemiga() {
        assert_eq!(resalte_de_la_cosechadora(0.0), RESALTE_ENEMIGO);
        assert_ne!(resalte_de_la_cosechadora(1.0), RESALTE_ENEMIGO);
        assert_ne!(
            resalte_de_la_cosechadora(1.0),
            resalte_de_la_cosechadora(0.5)
        );
    }
}
