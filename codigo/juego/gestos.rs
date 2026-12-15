use super::transmisiones::Hablante;

pub const COLOR_DE_RO: [f32; 3] = [0.35, 0.9, 0.82];
pub const COLOR_DE_MATEO: [f32; 3] = [0.84, 0.95, 0.42];
pub const COLOR_DE_BRUJULA: [f32; 3] = [1.0, 0.75, 0.25];
pub const COLOR_DE_BRUJULA_CONTENTA: [f32; 3] = [0.4, 1.0, 0.45];
pub const COLOR_DE_BRUJULA_EN_ALARMA: [f32; 3] = [1.0, 0.2, 0.12];
pub const COLOR_DE_BRUJULA_PENSANDO: [f32; 3] = [0.38, 0.62, 1.0];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GestoDeRo {
    #[default]
    Seria,
    Decidida,
    Sonrisa,
    Alerta,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GestoDeBrujula {
    #[default]
    Ambar,
    Verde,
    Roja,
    Azul,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GestoDeMateo {
    #[default]
    Sereno,
    Apurado,
    Risa,
    Herido,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesto {
    Ro(GestoDeRo),
    Brujula(GestoDeBrujula),
    Mateo(GestoDeMateo),
}

impl GestoDeRo {
    pub const TODOS: [Self; 4] = [Self::Seria, Self::Decidida, Self::Sonrisa, Self::Alerta];
}

impl GestoDeMateo {
    pub const TODOS: [Self; 4] = [Self::Sereno, Self::Apurado, Self::Risa, Self::Herido];
}

impl GestoDeBrujula {
    pub const TODOS: [Self; 4] = [Self::Ambar, Self::Verde, Self::Roja, Self::Azul];

    pub const fn color(self) -> [f32; 3] {
        match self {
            Self::Ambar => COLOR_DE_BRUJULA,
            Self::Verde => COLOR_DE_BRUJULA_CONTENTA,
            Self::Roja => COLOR_DE_BRUJULA_EN_ALARMA,
            Self::Azul => COLOR_DE_BRUJULA_PENSANDO,
        }
    }

    pub fn del_animo(animo: [f32; 3]) -> Self {
        let distancia = |gesto: &Self| {
            gesto
                .color()
                .iter()
                .zip(animo)
                .map(|(una, otra)| (una - otra).powi(2))
                .sum::<f32>()
        };
        Self::TODOS
            .into_iter()
            .min_by(|uno, otro| distancia(uno).total_cmp(&distancia(otro)))
            .unwrap_or_default()
    }
}

impl Gesto {
    pub const fn por_defecto(hablante: Hablante) -> Self {
        match hablante {
            Hablante::Ro => Self::Ro(GestoDeRo::Seria),
            Hablante::Brujula => Self::Brujula(GestoDeBrujula::Ambar),
            Hablante::Mateo => Self::Mateo(GestoDeMateo::Sereno),
        }
    }

    pub const fn hablante(self) -> Hablante {
        match self {
            Self::Ro(_) => Hablante::Ro,
            Self::Brujula(_) => Hablante::Brujula,
            Self::Mateo(_) => Hablante::Mateo,
        }
    }

    pub const fn color(self) -> [f32; 3] {
        match self {
            Self::Ro(_) => COLOR_DE_RO,
            Self::Brujula(gesto) => gesto.color(),
            Self::Mateo(_) => COLOR_DE_MATEO,
        }
    }

    pub fn nombre_del_hablante(self) -> &'static str {
        match self.hablante() {
            Hablante::Ro => "ro",
            Hablante::Brujula => "brujula",
            Hablante::Mateo => "mateo",
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Ro(GestoDeRo::Seria) => "seria",
            Self::Ro(GestoDeRo::Decidida) => "decidida",
            Self::Ro(GestoDeRo::Sonrisa) => "sonrisa",
            Self::Ro(GestoDeRo::Alerta) => "alerta",
            Self::Brujula(GestoDeBrujula::Ambar) => "ambar",
            Self::Brujula(GestoDeBrujula::Verde) => "verde",
            Self::Brujula(GestoDeBrujula::Roja) => "roja",
            Self::Brujula(GestoDeBrujula::Azul) => "azul",
            Self::Mateo(GestoDeMateo::Sereno) => "sereno",
            Self::Mateo(GestoDeMateo::Apurado) => "apurado",
            Self::Mateo(GestoDeMateo::Risa) => "risa",
            Self::Mateo(GestoDeMateo::Herido) => "herido",
        }
    }

    pub fn todos() -> impl Iterator<Item = Self> {
        GestoDeRo::TODOS
            .into_iter()
            .map(Self::Ro)
            .chain(GestoDeBrujula::TODOS.into_iter().map(Self::Brujula))
            .chain(GestoDeMateo::TODOS.into_iter().map(Self::Mateo))
    }
}

#[cfg(test)]
mod pruebas {
    use super::{
        COLOR_DE_BRUJULA, COLOR_DE_BRUJULA_CONTENTA, COLOR_DE_BRUJULA_EN_ALARMA,
        COLOR_DE_BRUJULA_PENSANDO, COLOR_DE_RO, Gesto, GestoDeBrujula, GestoDeRo,
    };
    use crate::juego::transmisiones::Hablante;

    #[test]
    fn cada_color_de_animo_da_su_gesto_de_brujula() {
        let pares = [
            (COLOR_DE_BRUJULA, GestoDeBrujula::Ambar),
            (COLOR_DE_BRUJULA_CONTENTA, GestoDeBrujula::Verde),
            (COLOR_DE_BRUJULA_EN_ALARMA, GestoDeBrujula::Roja),
            (COLOR_DE_BRUJULA_PENSANDO, GestoDeBrujula::Azul),
        ];
        for (color, gesto) in pares {
            assert_eq!(GestoDeBrujula::del_animo(color), gesto);
            assert_eq!(gesto.color(), color);
        }
        assert_eq!(
            GestoDeBrujula::del_animo([0.9, 0.25, 0.2]),
            GestoDeBrujula::Roja
        );
    }

    #[test]
    fn el_gesto_sabe_quien_habla_y_de_que_color_va() {
        assert_eq!(Gesto::Ro(GestoDeRo::Alerta).hablante(), Hablante::Ro);
        assert_eq!(Gesto::Ro(GestoDeRo::Sonrisa).color(), COLOR_DE_RO);
        assert_eq!(
            Gesto::por_defecto(Hablante::Brujula),
            Gesto::Brujula(GestoDeBrujula::Ambar)
        );
        assert_eq!(
            Gesto::por_defecto(Hablante::Ro),
            Gesto::Ro(GestoDeRo::Seria)
        );
        let nombres: Vec<_> = Gesto::todos().map(Gesto::nombre).collect();
        assert_eq!(nombres.len(), 12);
        assert!(
            nombres
                .iter()
                .all(|nombre| nombres.iter().filter(|otro| *otro == nombre).count() == 1)
        );
    }
}
