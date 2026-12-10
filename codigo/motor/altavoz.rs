use std::sync::Arc;

use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};
use kira::{AudioManager, AudioManagerSettings, DefaultBackend, Frame};

use super::recursos::ruta_de_musica;
use crate::utilidades::FRECUENCIA_DE_MUESTREO;

const VOLUMEN_DE_LA_MUSICA_EN_DECIBELIOS: f32 = -11.0;

#[derive(Clone, Copy)]
pub struct IdSonido(usize);

pub struct Altavoz {
    salida: Option<AudioManager<DefaultBackend>>,
    sonidos: Vec<StaticSoundData>,
}

impl Altavoz {
    pub fn abrir() -> Self {
        Self {
            salida: AudioManager::new(AudioManagerSettings::default()).ok(),
            sonidos: Vec::new(),
        }
    }

    pub fn registrar(&mut self, onda: &[f32]) -> IdSonido {
        self.guardar(onda, StaticSoundSettings::new())
    }

    pub fn registrar_bucle(&mut self, onda: &[f32]) -> IdSonido {
        self.guardar(onda, StaticSoundSettings::new().loop_region(..))
    }

    pub fn reproducir(&mut self, sonido: IdSonido) {
        let (Some(salida), Some(datos)) = (&mut self.salida, self.sonidos.get(sonido.0)) else {
            return;
        };
        let _ = salida.play(datos.clone());
    }

    pub fn sonar_musica(&mut self, nombre: &str) -> bool {
        let (Some(salida), Ok(musica)) = (
            &mut self.salida,
            StaticSoundData::from_file(ruta_de_musica(nombre)),
        ) else {
            return false;
        };
        let en_bucle = musica
            .loop_region(..)
            .volume(VOLUMEN_DE_LA_MUSICA_EN_DECIBELIOS);
        salida.play(en_bucle).is_ok()
    }

    fn guardar(&mut self, onda: &[f32], ajustes: StaticSoundSettings) -> IdSonido {
        let cuadros: Arc<[Frame]> = onda.iter().map(|valor| Frame::from_mono(*valor)).collect();
        self.sonidos.push(StaticSoundData {
            sample_rate: FRECUENCIA_DE_MUESTREO,
            frames: cuadros,
            settings: ajustes,
            slice: None,
        });
        IdSonido(self.sonidos.len() - 1)
    }
}
