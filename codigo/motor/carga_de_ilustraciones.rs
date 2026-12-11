use std::path::Path;

use image::imageops::FilterType;

use crate::utilidades::ImagenColor;

const ALFA_OPACO: u8 = 250;

pub struct ImagenCargada {
    pub imagen: ImagenColor,
    pub tiene_transparencia: bool,
}

pub fn cargar_imagen(ruta: &Path, lado_maximo: u32) -> Option<ImagenCargada> {
    if !ruta.is_file() {
        eprintln!("copper-wing: sin lamina {}", ruta.display());
        return None;
    }
    let decodificada = image::ImageReader::open(ruta)
        .ok()
        .and_then(|lector| lector.with_guessed_format().ok())
        .and_then(|lector| lector.decode().ok());
    let Some(decodificada) = decodificada else {
        eprintln!("copper-wing: no se pudo leer la lamina {}", ruta.display());
        return None;
    };
    let (ancho, alto) = medidas_reducidas(decodificada.width(), decodificada.height(), lado_maximo);
    let ajustada = if (ancho, alto) == (decodificada.width(), decodificada.height()) {
        decodificada
    } else {
        decodificada.resize_exact(ancho, alto, FilterType::Triangle)
    };
    let mut pixeles = ajustada.into_rgba8().into_raw();
    let tiene_transparencia = pixeles
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[3] < ALFA_OPACO);
    premultiplicar(&mut pixeles);
    Some(ImagenCargada {
        imagen: ImagenColor {
            ancho,
            alto,
            pixeles,
        },
        tiene_transparencia,
    })
}

pub fn medidas_reducidas(ancho: u32, alto: u32, lado_maximo: u32) -> (u32, u32) {
    let (ancho, alto) = (ancho.max(1), alto.max(1));
    let mayor = ancho.max(alto);
    if mayor <= lado_maximo.max(1) {
        return (ancho, alto);
    }
    let escala = lado_maximo.max(1) as f64 / mayor as f64;
    let escalar = |lado: u32| ((lado as f64 * escala).round() as u32).max(1);
    (escalar(ancho), escalar(alto))
}

pub fn premultiplicar(pixeles: &mut [u8]) {
    for pixel in pixeles.as_chunks_mut::<4>().0 {
        let alfa = u16::from(pixel[3]);
        for canal in &mut pixel[..3] {
            *canal = ((u16::from(*canal) * alfa + 127) / 255) as u8;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use std::path::PathBuf;

    use super::{cargar_imagen, medidas_reducidas, premultiplicar};

    fn ruta_temporal(nombre: &str) -> PathBuf {
        std::env::temp_dir().join(format!("copper_wing_{}_{nombre}", std::process::id()))
    }

    #[test]
    fn una_lamina_que_no_existe_no_rompe_nada() {
        let ruta = ruta_temporal("lamina_que_no_existe.png");
        assert!(cargar_imagen(&ruta, 1024).is_none());
    }

    #[test]
    fn un_archivo_que_no_es_imagen_tampoco_rompe_nada() {
        let ruta = ruta_temporal("lamina_rota.png");
        std::fs::write(&ruta, b"esto no es un png").expect("escribir el archivo roto");
        assert!(cargar_imagen(&ruta, 1024).is_none());
        let _ = std::fs::remove_file(ruta);
    }

    #[test]
    fn el_lado_mayor_baja_al_maximo_sin_deformar() {
        assert_eq!(medidas_reducidas(1920, 1080, 1024), (1024, 576));
        assert_eq!(medidas_reducidas(1920, 1080, 2048), (1920, 1080));
        assert_eq!(medidas_reducidas(2048, 2048, 1024), (1024, 1024));
        assert_eq!(medidas_reducidas(1080, 1920, 1536), (864, 1536));
        assert_eq!(medidas_reducidas(0, 0, 1024), (1, 1));
    }

    #[test]
    fn una_imagen_real_se_reduce_y_avisa_si_tiene_alfa() {
        let ruta = ruta_temporal("lamina_de_prueba.png");
        let mut lienzo = image::RgbaImage::from_pixel(1500, 100, image::Rgba([200, 100, 50, 255]));
        lienzo.put_pixel(0, 0, image::Rgba([200, 100, 50, 0]));
        lienzo.save(&ruta).expect("guardar la imagen de prueba");
        let cargada = cargar_imagen(&ruta, 1024).expect("leer la imagen de prueba");
        let _ = std::fs::remove_file(ruta);
        assert_eq!((cargada.imagen.ancho, cargada.imagen.alto), (1024, 68));
        assert_eq!(cargada.imagen.pixeles.len(), 1024 * 68 * 4);
        assert!(cargada.tiene_transparencia);
    }

    #[test]
    fn premultiplicar_apaga_el_color_con_el_alfa() {
        let mut pixeles = vec![200, 100, 50, 0, 200, 100, 50, 255, 200, 100, 50, 128];
        premultiplicar(&mut pixeles);
        assert_eq!(&pixeles[..4], &[0, 0, 0, 0]);
        assert_eq!(&pixeles[4..8], &[200, 100, 50, 255]);
        assert_eq!(&pixeles[8..], &[100, 50, 25, 128]);
    }
}
