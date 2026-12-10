use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq, Debug, Default)]
pub struct Resalte {
    borde: [f32; 4],
    destello: [f32; 4],
}

impl Resalte {
    pub const NEUTRO: Self = Self {
        borde: [0.0; 4],
        destello: [0.0; 4],
    };

    pub const fn de_borde(color: [f32; 3], intensidad: f32) -> Self {
        Self {
            borde: [color[0], color[1], color[2], intensidad],
            destello: [0.0; 4],
        }
    }

    pub const fn con_destello(self, color: [f32; 3], fuerza: f32) -> Self {
        Self {
            borde: self.borde,
            destello: [color[0], color[1], color[2], fuerza],
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::Resalte;

    #[test]
    fn el_resalte_neutro_no_cambia_el_modelo() {
        assert_eq!(Resalte::default(), Resalte::NEUTRO);
        assert_eq!(Resalte::NEUTRO.destello[3], 0.0);
    }

    #[test]
    fn el_destello_conserva_el_borde() {
        let borde = Resalte::de_borde([1.0, 0.3, 0.1], 0.8);
        let con_destello = borde.con_destello([1.0, 1.0, 1.0], 0.5);
        assert_eq!(con_destello.borde, borde.borde);
        assert_eq!(con_destello.destello[3], 0.5);
    }
}
