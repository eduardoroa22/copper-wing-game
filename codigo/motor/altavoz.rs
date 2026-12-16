use std::sync::Arc;
use std::time::Duration;

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::{AudioManager, AudioManagerSettings, DefaultBackend, Frame, Tween};

use super::recursos::{ruta_de_musica, ruta_de_sonido};

const VOLUMEN_DE_LA_MUSICA_EN_DECIBELIOS: f32 = -11.0;
const TRANSICION_DE_UN_BUCLE: f32 = 0.2;
const SILENCIO_EN_DECIBELIOS: f32 = -60.0;
const RITMO_DEL_SILENCIO: u32 = 44_100;
const VARIACIONES: [f64; 7] = [1.0, 0.97, 1.03, 0.985, 1.02, 0.96, 1.01];
const NIVEL_INAUDIBLE: f32 = 0.001;

#[derive(Clone, Copy)]
pub struct IdSonido(usize);

#[derive(Clone, Copy)]
pub struct IdBucle(usize);

pub struct Altavoz {
    salida: Option<AudioManager<DefaultBackend>>,
    sonidos: Vec<StaticSoundData>,
    bucles: Vec<StaticSoundHandle>,
    musica: Option<StaticSoundHandle>,
    nivel_de_musica: f32,
    nivel_de_efectos: f32,
    turno: usize,
}

impl Altavoz {
    pub fn abrir() -> Self {
        Self {
            salida: AudioManager::new(AudioManagerSettings::default()).ok(),
            sonidos: Vec::new(),
            bucles: Vec::new(),
            musica: None,
            nivel_de_musica: 1.0,
            nivel_de_efectos: 1.0,
            turno: 0,
        }
    }

    pub fn cargar(&mut self, nombre: &str) -> IdSonido {
        self.cargar_con(nombre, StaticSoundSettings::new())
    }

    pub fn cargar_bucle(&mut self, nombre: &str) -> IdSonido {
        self.cargar_con(nombre, StaticSoundSettings::new().loop_region(..))
    }

    fn cargar_con(&mut self, nombre: &str, ajustes: StaticSoundSettings) -> IdSonido {
        let Ok(leido) = StaticSoundData::from_file(ruta_de_sonido(nombre)) else {
            return self.guardar_silencio();
        };
        self.sonidos.push(leido.with_settings(ajustes));
        IdSonido(self.sonidos.len() - 1)
    }

    pub fn fijar_niveles(&mut self, musica: f32, efectos: f32) {
        self.nivel_de_musica = musica;
        self.nivel_de_efectos = efectos;
        let volumen = VOLUMEN_DE_LA_MUSICA_EN_DECIBELIOS + decibelios(musica);
        if let Some(manejo) = &mut self.musica {
            manejo.set_volume(volumen, transicion());
        }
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
        let volumen = volumen + decibelios(self.nivel_de_efectos);
        manejo.set_volume(volumen, transicion());
        manejo.set_playback_rate(ritmo, transicion());
    }

    pub fn reproducir(&mut self, sonido: IdSonido) {
        let (Some(salida), Some(datos)) = (&mut self.salida, self.sonidos.get(sonido.0)) else {
            return;
        };
        self.turno = (self.turno + 1) % VARIACIONES.len();
        let variado = datos
            .volume(decibelios(self.nivel_de_efectos))
            .playback_rate(VARIACIONES[self.turno]);
        let _ = salida.play(variado);
    }

    pub fn sonar_musica(&mut self, nombre: &str) -> bool {
        let (Some(salida), Ok(musica)) = (
            &mut self.salida,
            StaticSoundData::from_file(ruta_de_musica(nombre)),
        ) else {
            return false;
        };
        let volumen = VOLUMEN_DE_LA_MUSICA_EN_DECIBELIOS + decibelios(self.nivel_de_musica);
        let Ok(manejo) = salida.play(musica.loop_region(..).volume(volumen)) else {
            return false;
        };
        self.musica = Some(manejo);
        true
    }

    fn guardar_silencio(&mut self) -> IdSonido {
        self.sonidos.push(StaticSoundData {
            sample_rate: RITMO_DEL_SILENCIO,
            frames: Arc::from([Frame::ZERO]),
            settings: StaticSoundSettings::new(),
            slice: None,
        });
        IdSonido(self.sonidos.len() - 1)
    }
}

fn transicion() -> Tween {
    Tween {
        duration: Duration::from_secs_f32(TRANSICION_DE_UN_BUCLE),
        ..Default::default()
    }
}

fn decibelios(nivel: f32) -> f32 {
    if nivel <= NIVEL_INAUDIBLE {
        SILENCIO_EN_DECIBELIOS
    } else {
        20.0 * nivel.log10()
    }
}

#[cfg(test)]
mod pruebas {
    use super::{SILENCIO_EN_DECIBELIOS, decibelios};

    #[test]
    fn el_nivel_completo_no_cambia_y_el_cero_calla() {
        assert_eq!(decibelios(1.0), 0.0);
        assert!((decibelios(0.5) + 6.02).abs() < 0.01);
        assert_eq!(decibelios(0.0), SILENCIO_EN_DECIBELIOS);
    }
}
