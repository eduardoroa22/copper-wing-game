use wgpu::{Backend, DeviceType};

const PIXELES_MAXIMOS_DE_ULTRA: f32 = 3840.0 * 2160.0;
const ESCALA_MAXIMA_DE_ULTRA: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Calidad {
    Bajo,
    Medio,
    Alto,
    Ultra,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Presupuesto {
    pub densidad_de_particulas: f32,
    pub densidad_de_silos: f32,
    pub alcance_de_niebla: f32,
}

impl Default for Presupuesto {
    fn default() -> Self {
        Calidad::Alto.presupuesto()
    }
}

impl Calidad {
    pub const TODAS: [Calidad; 4] = [Calidad::Bajo, Calidad::Medio, Calidad::Alto, Calidad::Ultra];

    pub fn nombre(self) -> &'static str {
        match self {
            Calidad::Bajo => "BAJO",
            Calidad::Medio => "MEDIO",
            Calidad::Alto => "ALTO",
            Calidad::Ultra => "ULTRA",
        }
    }

    pub fn clave(self) -> &'static str {
        match self {
            Calidad::Bajo => "bajo",
            Calidad::Medio => "medio",
            Calidad::Alto => "alto",
            Calidad::Ultra => "ultra",
        }
    }

    pub fn desde_clave(clave: &str) -> Option<Self> {
        let clave = clave.trim().to_ascii_lowercase();
        Self::TODAS
            .into_iter()
            .find(|calidad| calidad.clave() == clave)
    }

    pub fn escala_de_render(self) -> f32 {
        match self {
            Calidad::Bajo => 0.7,
            Calidad::Medio => 0.85,
            Calidad::Alto => 1.0,
            Calidad::Ultra => ESCALA_MAXIMA_DE_ULTRA,
        }
    }

    pub fn muestras(self) -> u32 {
        match self {
            Calidad::Bajo => 1,
            _ => 4,
        }
    }

    pub fn tiene_brillo(self) -> bool {
        self != Calidad::Bajo
    }

    pub fn refleja_los_modelos(self) -> bool {
        self != Calidad::Bajo
    }

    pub fn lado_maximo_de_ilustracion(self) -> u32 {
        match self {
            Calidad::Bajo => 1024,
            Calidad::Medio => 1536,
            Calidad::Alto | Calidad::Ultra => 2048,
        }
    }

    pub fn presupuesto(self) -> Presupuesto {
        let (densidad_de_particulas, densidad_de_silos, alcance_de_niebla) = match self {
            Calidad::Bajo => (0.4, 0.6, 0.8),
            Calidad::Medio => (0.7, 0.8, 0.9),
            Calidad::Alto | Calidad::Ultra => (1.0, 1.0, 1.0),
        };
        Presupuesto {
            densidad_de_particulas,
            densidad_de_silos,
            alcance_de_niebla,
        }
    }

    pub fn sugerida(tipo: DeviceType, backend: Backend) -> Self {
        let es_gl = backend == Backend::Gl;
        match tipo {
            DeviceType::DiscreteGpu if es_gl => Calidad::Medio,
            DeviceType::DiscreteGpu => Calidad::Alto,
            DeviceType::IntegratedGpu if es_gl => Calidad::Bajo,
            DeviceType::IntegratedGpu => Calidad::Medio,
            DeviceType::VirtualGpu | DeviceType::Cpu | DeviceType::Other => Calidad::Bajo,
        }
    }

    pub fn tamanio_interno(self, ancho: u32, alto: u32, lado_maximo: u32) -> (u32, u32) {
        let (ancho, alto) = (ancho.max(1), alto.max(1));
        let escala = match self {
            Calidad::Ultra => (PIXELES_MAXIMOS_DE_ULTRA / (ancho * alto) as f32)
                .sqrt()
                .clamp(1.0, ESCALA_MAXIMA_DE_ULTRA),
            otra => otra.escala_de_render(),
        };
        let cabe = lado_maximo as f32 / ancho.max(alto) as f32;
        let escala = escala.min(cabe);
        let escalar = |lado: u32| ((lado as f32 * escala).round() as u32).clamp(1, lado_maximo);
        (escalar(ancho), escalar(alto))
    }
}

#[cfg(test)]
mod pruebas {
    use super::Calidad;
    use wgpu::{Backend, DeviceType};

    #[test]
    fn cada_tarjeta_recibe_un_nivel_sensato() {
        let casos = [
            (DeviceType::DiscreteGpu, Backend::Vulkan, Calidad::Alto),
            (DeviceType::DiscreteGpu, Backend::Gl, Calidad::Medio),
            (DeviceType::IntegratedGpu, Backend::Dx12, Calidad::Medio),
            (DeviceType::IntegratedGpu, Backend::Gl, Calidad::Bajo),
            (DeviceType::Cpu, Backend::Dx12, Calidad::Bajo),
            (DeviceType::VirtualGpu, Backend::Vulkan, Calidad::Bajo),
        ];
        for (tipo, backend, esperada) in casos {
            assert_eq!(Calidad::sugerida(tipo, backend), esperada);
        }
    }

    #[test]
    fn la_escala_interna_respeta_el_nivel_y_los_limites() {
        assert_eq!(Calidad::Bajo.tamanio_interno(1280, 720, 8192), (896, 504));
        assert_eq!(Calidad::Alto.tamanio_interno(1280, 720, 8192), (1280, 720));
        assert_eq!(
            Calidad::Ultra.tamanio_interno(1920, 1080, 8192),
            (3840, 2160)
        );
        assert_eq!(
            Calidad::Ultra.tamanio_interno(3840, 2160, 8192),
            (3840, 2160)
        );
        assert_eq!(
            Calidad::Ultra.tamanio_interno(1920, 1080, 2048),
            (2048, 1152)
        );
    }

    #[test]
    fn las_ilustraciones_se_achican_en_calidad_baja() {
        assert_eq!(Calidad::Bajo.lado_maximo_de_ilustracion(), 1024);
        assert_eq!(Calidad::Alto.lado_maximo_de_ilustracion(), 2048);
        for pareja in Calidad::TODAS.windows(2) {
            assert!(
                pareja[0].lado_maximo_de_ilustracion() <= pareja[1].lado_maximo_de_ilustracion()
            );
        }
    }

    #[test]
    fn el_brillo_empieza_en_calidad_media() {
        let con_brillo = Calidad::TODAS.map(Calidad::tiene_brillo);
        assert_eq!(con_brillo, [false, true, true, true]);
    }

    #[test]
    fn las_claves_se_leen_de_vuelta() {
        for calidad in Calidad::TODAS {
            assert_eq!(Calidad::desde_clave(calidad.clave()), Some(calidad));
        }
        assert_eq!(Calidad::desde_clave(" ALTO "), Some(Calidad::Alto));
        assert_eq!(Calidad::desde_clave("extrema"), None);
    }
}
