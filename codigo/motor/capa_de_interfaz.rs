use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::Camara;
use super::escena::{Interfaz, Panel, Transmision};
use super::radar::DatosDelRadar;
use super::superposiciones::{Mira, Secuestro};
use super::tablero::escala_del_tablero;
use super::tuberias;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DatosDeInterfaz {
    bordes: [f32; 4],
    estado: [f32; 4],
    secundaria: [f32; 4],
    marcadores: [f32; 4],
    velo: [f32; 4],
    reservas: [f32; 4],
    retrato: [f32; 4],
    caja: [f32; 4],
    placa: [f32; 4],
    animo: [f32; 4],
    panel: [f32; 4],
    resaltado: [f32; 4],
    mira_puntos: [f32; 4],
    mira_estado: [f32; 4],
    efectos: [f32; 4],
    secuestro: [f32; 4],
    incursion: [f32; 4],
    radio: [f32; 4],
    retaguardia: [f32; 4],
    radar: DatosDelRadar,
}

pub struct CapaDeInterfaz {
    tuberia: wgpu::RenderPipeline,
    bufer: wgpu::Buffer,
    grupo: wgpu::BindGroup,
}

fn datos_de(interfaz: &Interfaz, aspecto: f32, camara: &Camara) -> DatosDeInterfaz {
    let reservas = interfaz.reservas;
    let datos = DatosDeInterfaz {
        bordes: interfaz.avisos_de_borde,
        estado: [
            interfaz.destello,
            interfaz.barra,
            interfaz.segmentos_de_barra as f32,
            interfaz.franjas_de_cine,
        ],
        secundaria: [
            interfaz.barra_secundaria,
            f32::from(interfaz.alerta_secundaria),
            f32::from(interfaz.oculta_indicadores),
            escala_del_tablero(aspecto),
        ],
        marcadores: [
            interfaz.marcador as f32,
            interfaz.marcador_secundario as f32,
            aspecto,
            interfaz.barra_superior,
        ],
        velo: interfaz.velo,
        reservas: [
            reservas[0].0,
            reservas[0].1 as f32,
            reservas[1].0,
            reservas[1].1 as f32,
        ],
        efectos: [
            interfaz.bruma,
            interfaz.flanco,
            interfaz.altura_del_flanco,
            0.0,
        ],
        secuestro: datos_del_secuestro(interfaz.secuestro.unwrap_or_default()),
        incursion: [
            interfaz.lineas_de_velocidad,
            interfaz.calor_ambiental,
            interfaz.tiempo_de_efectos,
            0.0,
        ],
        retaguardia: if interfaz.oculta_indicadores {
            [0.0; 4]
        } else {
            [interfaz.retaguardia, interfaz.lado_de_retaguardia, 0.0, 0.0]
        },
        radar: match &interfaz.radar {
            Some(radar) if !interfaz.oculta_indicadores => {
                DatosDelRadar::desde(radar, camara.vista_proyeccion(aspecto))
            }
            _ => DatosDelRadar::zeroed(),
        },
        ..DatosDeInterfaz::zeroed()
    };
    let datos = match &interfaz.mira {
        Some(mira) => con_mira(datos, mira, interfaz, camara.vista_proyeccion(aspecto)),
        None => datos,
    };
    let datos = match &interfaz.transmision {
        Some(transmision) => con_transmision(datos, transmision, aspecto),
        None => datos,
    };
    match &interfaz.panel {
        Some(panel) => con_panel(datos, panel),
        None => datos,
    }
}

fn con_mira(
    datos: DatosDeInterfaz,
    mira: &Mira,
    interfaz: &Interfaz,
    vista_proyeccion: Mat4,
) -> DatosDeInterfaz {
    let puntos =
        proyectar(mira.cercana, vista_proyeccion).zip(proyectar(mira.lejana, vista_proyeccion));
    let visible = puntos.is_some() && !interfaz.oculta_indicadores;
    let (cercana, lejana) = puntos.unwrap_or_default();
    let [bruma, flanco, altura_del_flanco, _] = datos.efectos;
    DatosDeInterfaz {
        mira_puntos: [cercana.x, cercana.y, lejana.x, lejana.y],
        mira_estado: [mira.alerta, mira.acierto, mira.retroceso, mira.derribo],
        efectos: if interfaz.oculta_indicadores {
            [0.0, 0.0, altura_del_flanco, 0.0]
        } else {
            [bruma, flanco, altura_del_flanco, f32::from(visible)]
        },
        ..datos
    }
}

fn datos_del_secuestro(secuestro: Secuestro) -> [f32; 4] {
    [
        secuestro.tiempo,
        secuestro.opacidad,
        secuestro.interferencia,
        f32::from(secuestro.compacto),
    ]
}

fn proyectar(punto: Vec3, vista_proyeccion: Mat4) -> Option<Vec2> {
    let recorte = vista_proyeccion * punto.extend(1.0);
    (recorte.w > 0.01).then(|| Vec2::new(recorte.x, recorte.y) / recorte.w)
}

fn con_transmision(
    datos: DatosDeInterfaz,
    transmision: &Transmision,
    aspecto: f32,
) -> DatosDeInterfaz {
    let [rojo, verde, azul] = transmision.color;
    DatosDeInterfaz {
        retrato: transmision.retrato.en_pantalla(aspecto),
        caja: transmision.caja.en_pantalla(aspecto),
        placa: transmision.placa.en_pantalla(aspecto),
        animo: [rojo, verde, azul, transmision.tiempo.max(0.001)],
        radio: [
            f32::from(transmision.con_lamina),
            transmision.interferencia,
            0.0,
            0.0,
        ],
        ..datos
    }
}

fn con_panel(datos: DatosDeInterfaz, panel: &Panel) -> DatosDeInterfaz {
    DatosDeInterfaz {
        panel: [
            panel.centro.x,
            panel.centro.y,
            panel.medio_tamanio.x,
            panel.medio_tamanio.y,
        ],
        resaltado: [
            panel.resaltado.unwrap_or(0.0),
            f32::from(panel.resaltado.is_some()),
            0.0,
            0.0,
        ],
        ..datos
    }
}

impl CapaDeInterfaz {
    pub fn crear(dispositivo: &wgpu::Device, formato: wgpu::TextureFormat, muestras: u32) -> Self {
        let disposicion = tuberias::crear_disposicion_de_uniforme(dispositivo, false);
        let bufer = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&DatosDeInterfaz::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let grupo = dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &disposicion,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: bufer.as_entire_binding(),
            }],
        });
        Self {
            tuberia: tuberias::crear_tuberia_de_interfaz(
                dispositivo,
                formato,
                muestras,
                &[Some(&disposicion)],
            ),
            bufer,
            grupo,
        }
    }

    pub fn dibujar(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        interfaz: &Interfaz,
        camara: &Camara,
        aspecto: f32,
    ) {
        let datos = datos_de(interfaz, aspecto, camara);
        cola.write_buffer(&self.bufer, 0, bytemuck::bytes_of(&datos));
        pase.set_pipeline(&self.tuberia);
        pase.set_bind_group(0, &self.grupo, &[]);
        pase.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod pruebas {
    use super::proyectar;
    use crate::motor::Camara;
    use glam::{Vec2, Vec3};

    #[test]
    fn proyecta_lo_de_delante_al_centro_y_descarta_lo_de_detras() {
        let vista_proyeccion = Camara::default().vista_proyeccion(16.0 / 9.0);
        let centro = proyectar(Vec3::ZERO, vista_proyeccion);
        assert!(centro.is_some_and(|punto| punto.abs_diff_eq(Vec2::ZERO, 1e-5)));
        assert_eq!(proyectar(Vec3::new(0.0, 0.0, 20.0), vista_proyeccion), None);
    }
}
