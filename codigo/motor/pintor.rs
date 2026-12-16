use bytemuck::Zeroable;
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::altavoz::Altavoz;
use super::capa_de_ilustraciones::Lote;
use super::capa_de_retrato::{CapaDeRetrato, Pincel};
use super::carga_de_ilustraciones::cargar_imagen;
use super::datos_de_camara::DatosDeCamara;
use super::escena::{Escena, IdModelo};
use super::formas;
use super::galeria::Galeria;
use super::ilustracion::IdIlustracion;
use super::lienzo::{Cuadro, Lienzo};
use super::modelo::DatosModelo;
use super::modelo_gpu::{MaterialCompartido, ModeloGpu};
use super::recursos::{ruta_de_modelo, ruta_de_textura};
use super::texto::situar_en_pantalla;
use super::textura::crear_muestreador;
use super::trazos::Trazos;
use super::tuberias;
use crate::utilidades::{ImagenColor, Resultado};

const COLOR_DE_RESPALDO: [u8; 4] = [176, 104, 62, 255];

pub struct Pintor {
    trazos: Trazos,
    disposicion_de_camara: wgpu::BindGroupLayout,
    bufer_de_camara: wgpu::Buffer,
    grupo_de_camara: wgpu::BindGroup,
    disposicion_de_textura: wgpu::BindGroupLayout,
    muestreador: wgpu::Sampler,
    modelos: Vec<ModeloGpu>,
    revestimientos: Vec<(&'static str, wgpu::BindGroup)>,
    galeria: Galeria,
    capa_de_retrato: CapaDeRetrato,
}

pub struct Almacen<'a> {
    pub(super) lienzo: &'a Lienzo,
    pub(super) pintor: &'a mut Pintor,
    pub altavoz: &'a mut Altavoz,
}

impl Almacen<'_> {
    pub fn cargar_modelo(&mut self, nombre: &str) -> Resultado<IdModelo> {
        let datos = DatosModelo::desde_archivo(&ruta_de_modelo(nombre))?;
        Ok(self.registrar(&datos))
    }

    pub fn cargar_ilustracion(&mut self, nombre: &str) -> IdIlustracion {
        self.pintor.galeria.registrar(self.lienzo, nombre)
    }

    pub fn ilustracion_cargada(&self, id: IdIlustracion) -> bool {
        self.pintor.galeria.textura(id).is_some()
    }

    pub fn crear_caja_luminosa(&mut self, color: [u8; 3]) -> IdModelo {
        let imagen = ImagenColor::lisa([color[0], color[1], color[2], 0]);
        self.registrar(&formas::caja(imagen))
    }

    pub fn crear_caja(&mut self, color: [u8; 3]) -> IdModelo {
        let imagen = ImagenColor::lisa([color[0], color[1], color[2], u8::MAX]);
        self.registrar(&formas::caja(imagen))
    }

    pub fn crear_malla(&mut self, datos: &DatosModelo) -> IdModelo {
        self.registrar(datos)
    }

    pub fn crear_malla_revestida(&mut self, datos: &DatosModelo, lamina: &'static str) -> IdModelo {
        let grupo = self.revestimiento(lamina);
        let modelo = ModeloGpu::vestido(self.lienzo, datos, |_| grupo.clone());
        self.pintor.modelos.push(modelo);
        IdModelo(self.pintor.modelos.len() - 1)
    }

    fn revestimiento(&mut self, lamina: &'static str) -> wgpu::BindGroup {
        let conocido = self
            .pintor
            .revestimientos
            .iter()
            .find(|(nombre, _)| *nombre == lamina);
        if let Some((_, grupo)) = conocido {
            return grupo.clone();
        }
        let lado_maximo = self.lienzo.calidad().lado_maximo_de_ilustracion();
        let imagen = cargar_imagen(&ruta_de_textura(lamina), lado_maximo).map_or_else(
            || ImagenColor::lisa(COLOR_DE_RESPALDO),
            |leida| leida.imagen,
        );
        let grupo = self.pintor.material().vestir(self.lienzo, &imagen);
        self.pintor.revestimientos.push((lamina, grupo.clone()));
        grupo
    }

    fn registrar(&mut self, datos: &DatosModelo) -> IdModelo {
        let modelo = ModeloGpu::crear(self.lienzo, &self.pintor.material(), datos);
        self.pintor.modelos.push(modelo);
        IdModelo(self.pintor.modelos.len() - 1)
    }
}

impl Pintor {
    pub fn crear(lienzo: &Lienzo) -> Self {
        let dispositivo = &lienzo.dispositivo;
        let disposicion_de_camara = tuberias::crear_disposicion_de_uniforme(dispositivo, false);
        let disposicion_de_textura = tuberias::crear_disposicion_de_textura(dispositivo);
        let bufer_de_camara = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&DatosDeCamara::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let grupo_de_camara = dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &disposicion_de_camara,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: bufer_de_camara.as_entire_binding(),
            }],
        });
        let galeria = Galeria::crear(dispositivo);
        Self {
            trazos: Trazos::crear(
                lienzo,
                &disposicion_de_camara,
                &disposicion_de_textura,
                galeria.disposicion(),
            ),
            galeria,
            capa_de_retrato: CapaDeRetrato::crear(dispositivo, &disposicion_de_camara),
            disposicion_de_camara,
            bufer_de_camara,
            grupo_de_camara,
            disposicion_de_textura,
            muestreador: crear_muestreador(dispositivo),
            modelos: Vec::new(),
            revestimientos: Vec::new(),
        }
    }

    fn material(&self) -> MaterialCompartido<'_> {
        MaterialCompartido {
            disposicion: &self.disposicion_de_textura,
            muestreador: &self.muestreador,
        }
    }

    pub fn rehacer_tuberias(&mut self, lienzo: &Lienzo) {
        self.trazos = Trazos::crear(
            lienzo,
            &self.disposicion_de_camara,
            &self.disposicion_de_textura,
            self.galeria.disposicion(),
        );
    }

    pub fn ajustar_ilustraciones(&mut self, lienzo: &Lienzo) {
        self.galeria.ajustar_a_la_calidad(lienzo);
    }

    pub fn dibujar(&self, lienzo: &mut Lienzo, escena: &Escena) {
        let Some(cuadro) = lienzo.siguiente_cuadro() else {
            return;
        };
        self.enviar_camara(lienzo, escena);
        let mut codificador = lienzo
            .dispositivo
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.pintar_pases(&mut codificador, lienzo, &cuadro, escena);
        if let Some(retrato) = &escena.retrato
            && let Some(modelo) = self.modelos.get(retrato.modelo.0)
        {
            let pincel = Pincel {
                tuberia: &self.trazos.modelos,
                animados: &self.trazos.animados,
                modelo,
            };
            self.capa_de_retrato
                .pintar(&mut codificador, lienzo, &cuadro, retrato, pincel);
        }
        lienzo.cola.submit([codificador.finish()]);
        lienzo.cola.present(cuadro.textura);
    }

    fn enviar_camara(&self, lienzo: &Lienzo, escena: &Escena) {
        let (ancho, alto) = lienzo.tamanio_del_mundo();
        let datos = DatosDeCamara::desde(&escena.camara, &escena.ambiente, ancho, alto);
        lienzo
            .cola
            .write_buffer(&self.bufer_de_camara, 0, bytemuck::bytes_of(&datos));
    }

    fn pintar_pases(
        &self,
        codificador: &mut wgpu::CommandEncoder,
        lienzo: &Lienzo,
        cuadro: &Cuadro,
        escena: &Escena,
    ) {
        let (ancho, alto) = lienzo.tamanio();
        let lote =
            self.trazos
                .ilustraciones
                .preparar(&lienzo.cola, escena, &self.galeria, ancho / alto);
        let mut pase = lienzo.abrir_pase_del_mundo(codificador, cuadro);
        self.pintar_mundo(&mut pase, lienzo, escena, &lote);
        if let Some(grupo) = lienzo.grupo_intermedio() {
            drop(pase);
            let brillo = lienzo.laminas_de_brillo();
            if let Some(laminas) = brillo {
                self.trazos.brillo.preparar(codificador, grupo, laminas);
            }
            pase = lienzo.abrir_pase_final(
                codificador,
                cuadro,
                wgpu::LoadOp::Clear(wgpu::Color::BLACK),
            );
            self.trazos.reescalado.dibujar(&mut pase, grupo);
            if let Some(laminas) = brillo {
                self.trazos.brillo.sumar(&mut pase, laminas);
            }
        }
        self.trazos
            .ilustraciones
            .dibujar_pantalla(&mut pase, &lote, &self.grupo_de_camara);
        self.trazos.interfaz.dibujar(
            &lienzo.cola,
            &mut pase,
            &escena.interfaz,
            &escena.camara,
            ancho / alto,
        );
        let vista_proyeccion = escena.camara.vista_proyeccion(ancho / alto);
        let textos = situar_en_pantalla(escena.textos(), vista_proyeccion);
        self.trazos
            .texto
            .dibujar(&lienzo.cola, &mut pase, &textos, ancho / alto);
    }

    fn pintar_mundo(
        &self,
        pase: &mut wgpu::RenderPass,
        lienzo: &Lienzo,
        escena: &Escena,
        lote: &Lote,
    ) {
        pase.set_bind_group(0, &self.grupo_de_camara, &[]);
        pase.set_pipeline(&self.trazos.cielo);
        pase.draw(0..3, 0..1);
        self.trazos.ilustraciones.dibujar_astro(pase, lote);
        pase.set_pipeline(&self.trazos.modelos);
        let mut dibujados = Vec::new();
        for (indice, modelo) in self.modelos.iter().enumerate() {
            let mut instancias = escena.instancias_de(IdModelo(indice));
            if modelo.esqueleto().is_none() {
                instancias.extend(escena.animados_de(IdModelo(indice)));
            }
            let cantidad = modelo.dibujar(&lienzo.cola, pase, &instancias);
            if cantidad > 0 {
                dibujados.push((modelo, cantidad));
            }
        }
        self.trazos
            .animados
            .dibujar_mundo(&lienzo.cola, pase, escena, &self.modelos);
        if escena.ambiente.agua.is_some() {
            let con_reflejos = lienzo.calidad().refleja_los_modelos();
            let reflejados = if con_reflejos { &dibujados[..] } else { &[] };
            self.trazos.agua.dibujar(pase, reflejados);
        }
        self.trazos
            .efectos
            .dibujar(&lienzo.cola, pase, escena.cintas(), escena.plumas());
        self.trazos
            .resplandor
            .dibujar(&lienzo.cola, pase, escena.resplandores());
    }
}
