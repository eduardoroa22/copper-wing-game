use glam::{Mat4, Quat, Vec3};
use gltf::animation::Interpolation;
use gltf::animation::util::ReadOutputs;

use super::animacion::{Clip, Curva, Pista, Postura};
use super::esqueleto::{Esqueleto, HUESOS_MAXIMOS, Hueso};

const VALORES_POR_CLAVE_CUBICA: usize = 3;

pub fn leer_esqueleto(
    documento: &gltf::Document,
    bufers: &[gltf::buffer::Data],
) -> Option<Esqueleto> {
    let piel = documento.skins().next()?;
    let nodos: Vec<usize> = piel.joints().map(|nodo| nodo.index()).collect();
    if nodos.len() > HUESOS_MAXIMOS {
        eprintln!(
            "copper-wing: esqueleto de {} huesos, el maximo es {HUESOS_MAXIMOS}",
            nodos.len()
        );
        return None;
    }
    let inversas: Vec<Mat4> = piel
        .reader(|bufer| datos_del_bufer(bufers, &bufer))
        .read_inverse_bind_matrices()
        .map(|matrices| {
            matrices
                .map(|matriz| Mat4::from_cols_array_2d(&matriz))
                .collect()
        })
        .unwrap_or_default();
    let mut recorrido = Recorrido {
        nodos,
        inversas,
        huesos: Vec::new(),
        indices: Vec::new(),
    };
    for nodo in documento.scenes().flat_map(|escena| escena.nodes()) {
        recorrido.visitar(&nodo, None, Mat4::IDENTITY);
    }
    let clips = documento
        .animations()
        .map(|animacion| leer_clip(&animacion, &recorrido.indices, bufers))
        .collect();
    Some(Esqueleto {
        huesos: recorrido.huesos,
        clips,
        normalizacion: Mat4::IDENTITY,
    })
}

pub fn datos_del_bufer<'a>(
    bufers: &'a [gltf::buffer::Data],
    bufer: &gltf::Buffer,
) -> Option<&'a [u8]> {
    bufers.get(bufer.index()).map(|datos| datos.0.as_slice())
}

struct Recorrido {
    nodos: Vec<usize>,
    inversas: Vec<Mat4>,
    huesos: Vec<Hueso>,
    indices: Vec<usize>,
}

impl Recorrido {
    fn visitar(&mut self, nodo: &gltf::Node, padre: Option<usize>, previa: Mat4) {
        let casilla = self.nodos.iter().position(|indice| *indice == nodo.index());
        let (padre, previa) = match casilla {
            Some(casilla) => {
                let (traslacion, giro, escala) = nodo.transform().decomposed();
                self.huesos.push(Hueso {
                    casilla,
                    padre,
                    previa,
                    reposo: Postura {
                        traslacion: Vec3::from(traslacion),
                        giro: Quat::from_array(giro),
                        escala: Vec3::from(escala),
                    },
                    inversa: self
                        .inversas
                        .get(casilla)
                        .copied()
                        .unwrap_or(Mat4::IDENTITY),
                });
                self.indices.push(nodo.index());
                (Some(self.huesos.len() - 1), Mat4::IDENTITY)
            }
            None => {
                let local = Mat4::from_cols_array_2d(&nodo.transform().matrix());
                (padre, previa * local)
            }
        };
        for hijo in nodo.children() {
            self.visitar(&hijo, padre, previa);
        }
    }
}

fn leer_clip(
    animacion: &gltf::Animation,
    indices: &[usize],
    bufers: &[gltf::buffer::Data],
) -> Clip {
    let mut clip = Clip {
        nombre: animacion.name().unwrap_or_default().to_string(),
        inicio: f32::MAX,
        fin: 0.0,
        pistas: vec![Pista::default(); indices.len()],
    };
    for canal in animacion.channels() {
        let nodo = canal.target().node().index();
        let Some(hueso) = indices.iter().position(|indice| *indice == nodo) else {
            continue;
        };
        let lector = canal.reader(|bufer| datos_del_bufer(bufers, &bufer));
        let (Some(tiempos), Some(valores)) = (lector.read_inputs(), lector.read_outputs()) else {
            continue;
        };
        let tiempos: Vec<f32> = tiempos.collect();
        clip.inicio = tiempos.first().map_or(clip.inicio, |t| clip.inicio.min(*t));
        clip.fin = tiempos.last().map_or(clip.fin, |t| clip.fin.max(*t));
        let modo = canal.sampler().interpolation();
        let pista = &mut clip.pistas[hueso];
        match valores {
            ReadOutputs::Translations(datos) => {
                pista.traslacion = Some(armar_curva(tiempos, datos.map(Vec3::from), modo));
            }
            ReadOutputs::Rotations(datos) => {
                let giros = datos.into_f32().map(Quat::from_array);
                pista.giro = Some(armar_curva(tiempos, giros, modo));
            }
            ReadOutputs::Scales(datos) => {
                pista.escala = Some(armar_curva(tiempos, datos.map(Vec3::from), modo));
            }
            ReadOutputs::MorphTargetWeights(_) => {}
        }
    }
    clip.inicio = clip.inicio.min(clip.fin);
    clip
}

fn armar_curva<T>(
    tiempos: Vec<f32>,
    valores: impl Iterator<Item = T>,
    modo: Interpolation,
) -> Curva<T> {
    let valores = match modo {
        Interpolation::CubicSpline => valores.skip(1).step_by(VALORES_POR_CLAVE_CUBICA).collect(),
        Interpolation::Linear | Interpolation::Step => valores.collect(),
    };
    Curva {
        tiempos,
        valores,
        escalonada: modo == Interpolation::Step,
    }
}
