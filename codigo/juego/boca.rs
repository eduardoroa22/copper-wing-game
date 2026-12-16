const CAMBIOS_POR_SEGUNDO: f32 = 10.0;
const SILENCIO_FINAL: f32 = 0.35;
const LETRAS_MINIMAS_POR_SEGUNDO: f32 = 13.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Boca {
    #[default]
    Cerrada,
    Media,
    Abierta,
}

impl Boca {
    pub const TODAS: [Self; 3] = [Self::Cerrada, Self::Media, Self::Abierta];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Cerrada => "cerrada",
            Self::Media => "media",
            Self::Abierta => "abierta",
        }
    }

    pub fn al_decir(texto: &str, tiempo: f32, duracion: f32) -> Self {
        let letras = texto.chars().count() as f32;
        let hablado = (duracion - SILENCIO_FINAL).max(0.1);
        let ritmo = (letras / hablado).max(LETRAS_MINIMAS_POR_SEGUNDO);
        let paso = (tiempo.max(0.0) * CAMBIOS_POR_SEGUNDO).floor();
        let desde = (paso / CAMBIOS_POR_SEGUNDO * ritmo) as usize;
        let hasta = ((paso + 1.0) / CAMBIOS_POR_SEGUNDO * ritmo) as usize;
        texto
            .chars()
            .skip(desde)
            .take((hasta - desde).max(1))
            .filter_map(forma_de)
            .reduce(|una, otra| match (una, otra) {
                (Self::Cerrada, _) | (_, Self::Cerrada) => Self::Cerrada,
                (Self::Abierta, _) | (_, Self::Abierta) => Self::Abierta,
                _ => Self::Media,
            })
            .unwrap_or_default()
    }
}

fn forma_de(letra: char) -> Option<Boca> {
    match letra.to_lowercase().next().unwrap_or(letra) {
        'a' | 'á' | 'o' | 'ó' => Some(Boca::Abierta),
        'b' | 'm' | 'p' | 'v' | '.' | ',' | ':' | ';' | '…' => Some(Boca::Cerrada),
        ' ' | '¡' | '¿' | '!' | '?' => None,
        _ => Some(Boca::Media),
    }
}

#[cfg(test)]
mod pruebas {
    use super::Boca;

    const FRASE: &str = "Vuelvo a mis arrozales. Otro día te cuento la del bagre de seis metros.";
    const DURACION: f32 = 5.0;

    fn recorrer(texto: &str, duracion: f32) -> Vec<Boca> {
        (0..(duracion * 60.0) as u32)
            .map(|cuadro| Boca::al_decir(texto, cuadro as f32 / 60.0, duracion))
            .collect()
    }

    #[test]
    fn al_hablar_pasa_por_las_tres_bocas_sin_parpadear() {
        let bocas = recorrer(FRASE, DURACION);
        for boca in Boca::TODAS {
            assert!(bocas.contains(&boca), "{boca:?}");
        }
        let cambios = bocas.windows(2).filter(|par| par[0] != par[1]).count();
        assert!(cambios > 12 && cambios <= 50, "{cambios}");
    }

    #[test]
    fn calla_al_terminar_la_frase_y_con_el_texto_vacio() {
        assert_eq!(
            Boca::al_decir(FRASE, DURACION - 0.1, DURACION),
            Boca::Cerrada
        );
        assert_eq!(Boca::al_decir("Te veo, Garza.", 1.9, 2.0), Boca::Cerrada);
        assert_eq!(Boca::al_decir("", 0.0, 2.0), Boca::Cerrada);
    }

    #[test]
    fn las_labiales_cierran_y_las_vocales_abren() {
        assert_eq!(Boca::al_decir("a", 0.0, 2.0), Boca::Abierta);
        assert_eq!(Boca::al_decir("e", 0.0, 2.0), Boca::Media);
        assert_eq!(Boca::al_decir("m", 0.0, 2.0), Boca::Cerrada);
    }
}
