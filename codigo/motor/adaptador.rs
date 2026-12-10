use super::calidad::Calidad;
use super::textura::FORMATO_DE_PROFUNDIDAD;
use crate::utilidades::Resultado;

const VARIABLE_DE_ADAPTADOR: &str = "COPPER_WING_ADAPTADOR";
const VARIABLE_DE_CALIDAD: &str = "COPPER_WING_CALIDAD";
const ADAPTADOR_DE_SOFTWARE: &str = "software";
const MUESTRAS_DESEADAS: u32 = 4;

pub struct Eleccion {
    pub sugerida: Calidad,
    pub forzada: Option<Calidad>,
    pub muestras_maximas: u32,
}

impl Eleccion {
    pub fn resolver(&self, preferencia: Option<Calidad>) -> Calidad {
        self.forzada.or(preferencia).unwrap_or(self.sugerida)
    }

    pub fn muestras_de(&self, calidad: Calidad) -> u32 {
        calidad.muestras().min(self.muestras_maximas)
    }
}

pub fn pedir_adaptador(
    instancia: &wgpu::Instance,
    superficie: &wgpu::Surface,
) -> Resultado<wgpu::Adapter> {
    let por_software = std::env::var(VARIABLE_DE_ADAPTADOR)
        .is_ok_and(|valor| valor.eq_ignore_ascii_case(ADAPTADOR_DE_SOFTWARE));
    let adaptador = pollster::block_on(instancia.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: por_software,
        compatible_surface: Some(superficie),
        ..Default::default()
    }))?;
    Ok(adaptador)
}

pub fn pedir_dispositivo(adaptador: &wgpu::Adapter) -> Resultado<(wgpu::Device, wgpu::Queue)> {
    let propios = adaptador.limits();
    let limites = wgpu::Limits::downlevel_webgl2_defaults()
        .using_resolution(propios.clone())
        .using_alignment(propios);
    let descriptor = wgpu::DeviceDescriptor {
        required_limits: limites,
        ..Default::default()
    };
    Ok(pollster::block_on(adaptador.request_device(&descriptor))?)
}

pub fn elegir(adaptador: &wgpu::Adapter, formato: wgpu::TextureFormat) -> Eleccion {
    let info = adaptador.get_info();
    let admite = |formato| {
        adaptador
            .get_texture_format_features(formato)
            .flags
            .sample_count_supported(MUESTRAS_DESEADAS)
    };
    let resuelve = adaptador
        .get_texture_format_features(formato)
        .flags
        .contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE);
    let eleccion = Eleccion {
        sugerida: Calidad::sugerida(info.device_type, info.backend),
        forzada: std::env::var(VARIABLE_DE_CALIDAD)
            .ok()
            .and_then(|valor| Calidad::desde_clave(&valor)),
        muestras_maximas: if admite(formato) && admite(FORMATO_DE_PROFUNDIDAD) && resuelve {
            MUESTRAS_DESEADAS
        } else {
            1
        },
    };
    eprintln!(
        "copper-wing: adaptador \"{}\" ({:?}, {:?}), calidad sugerida {}{}",
        info.name,
        info.device_type,
        info.backend,
        eleccion.sugerida.nombre(),
        eleccion.forzada.map_or(String::new(), |calidad| format!(
            ", forzada {}",
            calidad.nombre()
        )),
    );
    eleccion
}
