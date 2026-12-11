use std::path::Path;

use glam::{Mat4, Vec3};
use gltf::image::Format;

use super::carga_de_esqueleto::{datos_del_bufer, leer_esqueleto};
use super::esqueleto::Esqueleto;
use super::malla::{Atadura, Vertice};
use crate::utilidades::{ImagenColor, Resultado};

const GAMA: f32 = 2.2;

pub struct DatosPieza {
    pub vertices: Vec<Vertice>,
    pub ataduras: Vec<Atadura>,
    pub indices: Vec<u32>,
    pub imagen: ImagenColor,
}

pub struct DatosModelo {
    pub piezas: Vec<DatosPieza>,
    pub esqueleto: Option<Esqueleto>,
}

struct Fuentes {
    bufers: Vec<gltf::buffer::Data>,
    imagenes: Vec<gltf::image::Data>,
}

impl DatosModelo {
    pub fn de_una_pieza(vertices: Vec<Vertice>, indices: Vec<u32>, imagen: ImagenColor) -> Self {
        Self {
            piezas: vec![DatosPieza {
                vertices,
                ataduras: Vec::new(),
                indices,
                imagen,
            }],
            esqueleto: None,
        }
    }

    pub fn desde_archivo(ruta: &Path) -> Resultado<Self> {
        let (documento, bufers, imagenes) = gltf::import(ruta)
            .map_err(|causa| format!("no se pudo abrir {}: {causa}", ruta.display()))?;
        let fuentes = Fuentes { bufers, imagenes };
        let mut piezas = Vec::new();
        for escena in documento.scenes() {
            for nodo in escena.nodes() {
                recoger_nodo(&nodo, Mat4::IDENTITY, &fuentes, &mut piezas);
            }
        }
        if piezas.is_empty() {
            return Err(format!("{} no tiene mallas", ruta.display()).into());
        }
        let normalizacion = normalizar_tamanio(&mut piezas);
        let esqueleto = leer_esqueleto(&documento, &fuentes.bufers)
            .filter(|_| piezas.iter().all(|pieza| !pieza.ataduras.is_empty()))
            .map(|esqueleto| Esqueleto {
                normalizacion,
                ..esqueleto
            });
        Ok(Self { piezas, esqueleto })
    }
}

fn recoger_nodo(
    nodo: &gltf::Node,
    transformacion_padre: Mat4,
    fuentes: &Fuentes,
    piezas: &mut Vec<DatosPieza>,
) {
    let local = Mat4::from_cols_array_2d(&nodo.transform().matrix());
    let transformacion = transformacion_padre * local;
    if let Some(malla) = nodo.mesh() {
        let propia = if nodo.skin().is_some() {
            Mat4::IDENTITY
        } else {
            transformacion
        };
        for primitiva in malla.primitives() {
            piezas.extend(leer_primitiva(&primitiva, propia, fuentes));
        }
    }
    for hijo in nodo.children() {
        recoger_nodo(&hijo, transformacion, fuentes, piezas);
    }
}

fn leer_primitiva(
    primitiva: &gltf::Primitive,
    transformacion: Mat4,
    fuentes: &Fuentes,
) -> Option<DatosPieza> {
    let lector = primitiva.reader(|bufer| datos_del_bufer(&fuentes.bufers, &bufer));
    let posiciones: Vec<[f32; 3]> = lector.read_positions()?.collect();
    let normales: Vec<[f32; 3]> = lector
        .read_normals()
        .map(|normales| normales.collect())
        .unwrap_or_default();
    let coordenadas: Vec<[f32; 2]> = lector
        .read_tex_coords(0)
        .map(|coordenadas| coordenadas.into_f32().collect())
        .unwrap_or_default();
    let indices = match lector.read_indices() {
        Some(indices) => indices.into_u32().collect(),
        None => (0..posiciones.len() as u32).collect(),
    };
    let ataduras = match (lector.read_joints(0), lector.read_weights(0)) {
        (Some(huesos), Some(pesos)) => huesos
            .into_u16()
            .zip(pesos.into_f32())
            .map(|(huesos, pesos)| Atadura::nueva(huesos, pesos))
            .collect(),
        _ => Vec::new(),
    };
    let vertices = posiciones
        .iter()
        .enumerate()
        .map(|(indice, posicion)| {
            let normal = normales.get(indice).copied().unwrap_or([0.0, 1.0, 0.0]);
            Vertice {
                posicion: transformacion
                    .transform_point3(Vec3::from(*posicion))
                    .to_array(),
                normal: transformacion
                    .transform_vector3(Vec3::from(normal))
                    .normalize_or_zero()
                    .to_array(),
                coordenada: coordenadas.get(indice).copied().unwrap_or([0.0, 0.0]),
            }
        })
        .collect();
    Some(DatosPieza {
        vertices,
        ataduras,
        indices,
        imagen: imagen_del_material(&primitiva.material(), fuentes),
    })
}

fn imagen_del_material(material: &gltf::Material, fuentes: &Fuentes) -> ImagenColor {
    let superficie = material.pbr_metallic_roughness();
    superficie
        .base_color_texture()
        .and_then(|textura| fuentes.imagenes.get(textura.texture().source().index()))
        .and_then(convertir_a_rgba)
        .unwrap_or_else(|| ImagenColor::lisa(color_en_bytes(superficie.base_color_factor())))
}

fn convertir_a_rgba(datos: &gltf::image::Data) -> Option<ImagenColor> {
    let pixeles = match datos.format {
        Format::R8G8B8A8 => datos.pixels.clone(),
        Format::R8G8B8 => datos
            .pixels
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|color| [color[0], color[1], color[2], u8::MAX])
            .collect(),
        _ => return None,
    };
    Some(ImagenColor {
        ancho: datos.width,
        alto: datos.height,
        pixeles,
    })
}

fn color_en_bytes(color_lineal: [f32; 4]) -> [u8; 4] {
    let a_byte = |valor: f32| (valor.clamp(0.0, 1.0) * 255.0).round() as u8;
    [
        a_byte(color_lineal[0].powf(1.0 / GAMA)),
        a_byte(color_lineal[1].powf(1.0 / GAMA)),
        a_byte(color_lineal[2].powf(1.0 / GAMA)),
        a_byte(color_lineal[3]),
    ]
}

fn normalizar_tamanio(piezas: &mut [DatosPieza]) -> Mat4 {
    let mut minimo = Vec3::splat(f32::MAX);
    let mut maximo = Vec3::splat(f32::MIN);
    for vertice in piezas.iter().flat_map(|pieza| &pieza.vertices) {
        let posicion = Vec3::from(vertice.posicion);
        minimo = minimo.min(posicion);
        maximo = maximo.max(posicion);
    }
    let centro = (minimo + maximo) * 0.5;
    let lado_mayor = (maximo - minimo).max_element().max(f32::EPSILON);
    for vertice in piezas.iter_mut().flat_map(|pieza| &mut pieza.vertices) {
        let posicion = (Vec3::from(vertice.posicion) - centro) / lado_mayor;
        vertice.posicion = posicion.to_array();
    }
    Mat4::from_scale(Vec3::splat(1.0 / lado_mayor)) * Mat4::from_translation(-centro)
}
