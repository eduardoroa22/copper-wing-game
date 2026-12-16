use super::Aeronave;
use crate::juego::armas::TipoDeCanion;

#[test]
fn cada_nave_tiene_su_propio_armamento() {
    let mut vistos = Vec::new();
    for aeronave in Aeronave::TODAS {
        let ficha = aeronave.ficha();
        let equipo = (
            ficha.canion,
            ficha
                .lanzaderas
                .iter()
                .map(|lanzadera| (lanzadera.misil, lanzadera.puestos.len()))
                .collect::<Vec<_>>(),
            ficha.drones,
        );
        assert!(!vistos.contains(&equipo), "{}", ficha.nombre);
        assert!(!ficha.lanzaderas.is_empty(), "{}", ficha.nombre);
        vistos.push(equipo);
    }
}

#[test]
fn los_misiles_salen_por_parejas_desde_las_alas() {
    for aeronave in Aeronave::TODAS {
        for lanzadera in aeronave.ficha().lanzaderas {
            for pareja in lanzadera.puestos.chunks(2) {
                assert_eq!(pareja[0].x, -pareja[1].x);
                assert!(pareja[0].x > 0.1, "{}", aeronave.ficha().nombre);
            }
        }
    }
}

#[test]
fn las_bocas_miran_adelante_y_solo_cobre_usa_las_suyas() {
    for aeronave in Aeronave::TODAS {
        let ficha = aeronave.ficha();
        assert_eq!(
            ficha.bocas.is_empty(),
            ficha.canion == TipoDeCanion::Laser,
            "{}",
            ficha.nombre
        );
        assert!(ficha.bocas.iter().all(|boca| boca.z > 0.1));
    }
}

#[test]
fn las_naves_de_mas_nivel_aguantan_mas_en_conjunto() {
    let mut niveles = [(0, 0); 4];
    for aeronave in Aeronave::TODAS {
        let ficha = aeronave.ficha();
        let nivel = &mut niveles[ficha.nivel as usize];
        nivel.0 += ficha.casco;
        nivel.1 += 1;
    }
    let media = |nivel: usize| niveles[nivel].0 as f32 / niveles[nivel].1 as f32;
    assert!(media(1) <= media(0) && media(0) < media(3) && media(1) < media(2));
}

#[test]
fn recorrer_el_hangar_da_la_vuelta() {
    assert_eq!(Aeronave::Cobre.a_un_paso(-1), Aeronave::Condor);
    assert_eq!(Aeronave::Condor.a_un_paso(1), Aeronave::Cobre);
    for (clave, aeronave) in Aeronave::TODAS.into_iter().enumerate() {
        assert_eq!(Aeronave::desde_clave(clave as u32), Some(aeronave));
    }
    assert_eq!(Aeronave::desde_clave(99), None);
}
