const CANALES: usize = 4;

#[derive(Clone)]
pub struct ImagenColor {
    pub ancho: u32,
    pub alto: u32,
    pub pixeles: Vec<u8>,
}

impl ImagenColor {
    pub fn lisa(color: [u8; CANALES]) -> Self {
        Self {
            ancho: 1,
            alto: 1,
            pixeles: color.to_vec(),
        }
    }

    pub fn reducida_a_la_mitad(&self) -> Self {
        let ancho = (self.ancho / 2).max(1);
        let alto = (self.alto / 2).max(1);
        let mut pixeles = Vec::with_capacity(ancho as usize * alto as usize * CANALES);
        for fila in 0..alto {
            for columna in 0..ancho {
                pixeles.extend_from_slice(&self.promedio_del_bloque(columna * 2, fila * 2));
            }
        }
        Self {
            ancho,
            alto,
            pixeles,
        }
    }

    fn promedio_del_bloque(&self, columna: u32, fila: u32) -> [u8; CANALES] {
        let mut suma = [0u32; CANALES];
        for (salto_columna, salto_fila) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let pixel = self.pixel(columna + salto_columna, fila + salto_fila);
            for canal in 0..CANALES {
                suma[canal] += u32::from(pixel[canal]);
            }
        }
        suma.map(|total| (total / 4) as u8)
    }

    fn pixel(&self, columna: u32, fila: u32) -> &[u8] {
        let columna = columna.min(self.ancho - 1) as usize;
        let fila = fila.min(self.alto - 1) as usize;
        let inicio = (fila * self.ancho as usize + columna) * CANALES;
        &self.pixeles[inicio..inicio + CANALES]
    }
}

pub fn cadena_de_reducciones(original: ImagenColor) -> Vec<ImagenColor> {
    let mut niveles = vec![original];
    while niveles
        .last()
        .is_some_and(|nivel| nivel.ancho > 1 || nivel.alto > 1)
    {
        let siguiente = niveles[niveles.len() - 1].reducida_a_la_mitad();
        niveles.push(siguiente);
    }
    niveles
}

#[cfg(test)]
mod pruebas {
    use super::{ImagenColor, cadena_de_reducciones};

    #[test]
    fn reducir_promedia_los_cuatro_pixeles() {
        let imagen = ImagenColor {
            ancho: 2,
            alto: 2,
            pixeles: vec![0, 0, 0, 255, 40, 0, 0, 255, 80, 0, 0, 255, 120, 0, 0, 255],
        };
        let reducida = imagen.reducida_a_la_mitad();
        assert_eq!(reducida.pixeles, vec![60, 0, 0, 255]);
    }

    #[test]
    fn la_cadena_termina_en_un_pixel() {
        let imagen = ImagenColor {
            ancho: 8,
            alto: 4,
            pixeles: vec![255; 8 * 4 * 4],
        };
        let niveles = cadena_de_reducciones(imagen);
        assert_eq!(niveles.len(), 4);
        assert_eq!(niveles[3].ancho, 1);
        assert_eq!(niveles[3].alto, 1);
    }
}
