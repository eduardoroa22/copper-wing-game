use std::sync::Arc;
use std::time::Duration;

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::{AudioManager, AudioManagerSettings, DefaultBackend, Frame, Tween};

use super::recursos::ruta_de_musica;
use crate::utilidades::FRECUENCIA_DE_MUESTREO;

const VOLUMEN_DE_LA_MUSICA_EN_DECIBELIOS: f32 = -11.0;
const TRANSICION_DE_UN_BUCLE: f32 = 0.2;

#[derive(Clone, Copy)]
pub struct IdSonido(usize);

#[derive(Clone, Copy)]
pub struct IdBucle(usize);

pub struct Altavoz {
    salida: Option<AudioManager<DefaultBackend>>,
    sonidos: Vec<StaticSoundData>,
    bucles: Vec<StaticSoundHandle>,
}

impl Altavoz {
    pub fn abrir() -> Self {
        Self {
            salida: AudioManager::new(AudioManagerSettings::default()).ok(),
            sonidos: Vec::new(),
            bucles: Vec::new(),
        }
    }

    pub fn registrar(&mut self, onda: &[f32]) -> IdSonido {
        self.guardar(onda, StaticSoundSettings::new())
    }

    pub fn registrar_bucle(&mut self, onda: &[f32]) -> IdSonido {
        self.guardar(onda, StaticSoundSettings::new().loop_region(..))
    }

    pub fn iniciar_bucle(&mut self, sonido: IdSonido, volumen: f32) -> Option<IdBucle> {
        let (Some(salida), Some(datos)) = (&mut self.salida, self.sonidos.get(sonido.0)) else {
            return None;
        };
        let manejo = salida.play(datos.volume(volumen)).ok()?;
        self.bucles.push(manejo);
        Some(IdBucle(self.bucles.len() - 1))
    }

    pub fn ajustar_bucle(&mut self, bucle: IdBucle, volumen: f32, ritmo: f64) {
        let Some(manejo) = self.bucles.get_mut(bucle.0) else {
            return;
        };
        let suave = Tween {
            duration: Duration::from_secs_f32(TRANSICION_DE_UN_BUCLE),
            ..Default::default()
        };
        manejo.set_volume(volumen, suave);
        manejo.set_playback_rate(ritmo, suave);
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
