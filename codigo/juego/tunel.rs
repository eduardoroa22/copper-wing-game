use std::f32::consts::FRAC_PI_4;

use glam::{Mat4, Quat, Vec2, Vec3};

use super::paredes::Paredes;
pub use super::perfil_de_tunel::{
    PERFIL_CAMARA, PERFIL_CONDUCTO, PERFIL_FUGA, PERFIL_SILOS, PerfilDeTunel,
};

pub const LADOS: usize = 8;
const LIMITE_TRASERO: f32 = 25.0;
const PASOS_DE_TRANSICION: u32 = 5;
const APERTURA_DEL_EMBUDO: f32 = 0.2;

pub struct Foco {
    pub numero: u32,
    pub lugar: Vec3,
    pub tamanio: f32,
}

struct Anillo {
    numero: u32,
    profundidad: f32,
    es_par: bool,
    perfil: PerfilDeTunel,
}

pub struct Tunel {
    anillos: Vec<Anillo>,
    esta_abierto: bool,
    colocados: u32,
    anterior: PerfilDeTunel,
    objetivo: PerfilDeTunel,
    pasos: u32,
}

impl Default for Tunel {
    fn default() -> Self {
        Self {
            anillos: Vec::new(),
            esta_abierto: false,
            colocados: 0,
            anterior: PERFIL_SILOS,
            objetivo: PERFIL_SILOS,
            pasos: PASOS_DE_TRANSICION,
        }
    }
}

impl Tunel {
    pub fn abrir(&mut self) {
        self.esta_abierto = true;
    }

    pub fn cerrar(&mut self) {
        self.esta_abierto = false;
    }

    pub fn fijar_perfil(&mut self, perfil: PerfilDeTunel) {
        self.anterior = self.perfil_en_curso();
        self.objetivo = perfil;
        self.pasos = 0;
    }

    pub fn llenar(&mut self, perfil: PerfilDeTunel) {
        self.anillos.clear();
        self.anterior = perfil;
        self.objetivo = perfil;
        self.pasos = PASOS_DE_TRANSICION;
        self.esta_abierto = true;
        let huecos = ((LIMITE_TRASERO - perfil.entrada) / perfil.separacion).floor();
        let mut profundidad = perfil.entrada + huecos * perfil.separacion;
        while profundidad >= perfil.entrada - 0.01 {
            self.colocar(profundidad, perfil);
            profundidad -= perfil.separacion;
        }
    }

    pub fn vaciar(&mut self) {
        self.anillos.clear();
        self.esta_abierto = false;
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        for anillo in &mut self.anillos {
            anillo.profundidad += velocidad_de_avance * delta;
        }
        self.anillos
            .retain(|anillo| anillo.profundidad <= LIMITE_TRASERO);
        if !self.esta_abierto {
            return;
        }
        let siguiente = self.perfil_siguiente();
        let ultimo = self.anillos.last().map(|anillo| anillo.profundidad);
        let hay_hueco = ultimo
            .is_none_or(|profundidad| profundidad >= siguiente.entrada + siguiente.separacion);
        if hay_hueco {
            let profundidad = ultimo.map_or(siguiente.entrada, |profundidad| {
                profundidad - siguiente.separacion
            });
            self.pasos = (self.pasos + 1).min(PASOS_DE_TRANSICION);
            self.colocar(profundidad, siguiente);
        }
    }

    pub fn paredes_cercanas(&self) -> Option<Paredes> {
        self.anillos
            .iter()
            .filter(|anillo| anillo.profundidad <= anillo.perfil.fondo)
            .map(|anillo| {
                let lejania = (-anillo.profundidad - anillo.perfil.fondo).max(0.0);
                anillo.perfil.radio + Vec2::splat(lejania * APERTURA_DEL_EMBUDO)
            })
            .reduce(Vec2::min)
            .map(Paredes::nuevas)
    }

    pub fn paneles(&self, pares: bool) -> impl Iterator<Item = Mat4> + '_ {
        self.anillos
            .iter()
            .filter(move |anillo| anillo.es_par == pares)
            .flat_map(|anillo| (0..LADOS).map(move |lado| panel(lado, anillo)))
    }

    pub fn focos(&self) -> impl Iterator<Item = Foco> + '_ {
        self.anillos.iter().flat_map(|anillo| {
            (0..LADOS).map(move |lado| Foco {
                numero: anillo.numero,
                lugar: vertice(lado, anillo.perfil.radio).extend(anillo.profundidad),
                tamanio: anillo.perfil.tamanio_de_luz,
            })
        })
    }

    pub fn modulos(&self) -> impl Iterator<Item = (u32, Mat4)> + '_ {
        self.anillos.iter().map(|anillo| {
            let estiron = (anillo.perfil.radio / PERFIL_SILOS.radio).extend(1.0);
            let forma =
                Mat4::from_translation(Vec3::Z * anillo.profundidad) * Mat4::from_scale(estiron);
            (anillo.numero, forma)
        })
    }

    fn colocar(&mut self, profundidad: f32, perfil: PerfilDeTunel) {
        self.anillos.push(Anillo {
            numero: self.colocados,
            profundidad,
            es_par: self.colocados.is_multiple_of(2),
            perfil,
        });
        self.colocados += 1;
    }

    fn perfil_en_curso(&self) -> PerfilDeTunel {
        let avance = self.pasos as f32 / PASOS_DE_TRANSICION as f32;
        self.anterior.mezclar(self.objetivo, avance.min(1.0))
    }

    fn perfil_siguiente(&self) -> PerfilDeTunel {
        let avance = (self.pasos + 1) as f32 / PASOS_DE_TRANSICION as f32;
        self.anterior.mezclar(self.objetivo, avance.min(1.0))
    }
}

pub fn vertice(lado: usize, radio: Vec2) -> Vec2 {
    let angulo = lado as f32 * FRAC_PI_4;
    Vec2::new(angulo.cos() * radio.x, angulo.sin() * radio.y)
}

fn panel(lado: usize, anillo: &Anillo) -> Mat4 {
    let perfil = anillo.perfil;
    let inicio = vertice(lado, perfil.radio);
    let fin = vertice((lado + 1) % LADOS, perfil.radio);
    let tramo = fin - inicio;
    Mat4::from_scale_rotation_translation(
        Vec3::new(tramo.length() + perfil.grosor, perfil.grosor, perfil.fondo),
        Quat::from_rotation_z(tramo.to_angle()),
        inicio.midpoint(fin).extend(anillo.profundidad),
    )
}

#[cfg(test)]
mod pruebas {
    use super::{LADOS, LIMITE_TRASERO, PERFIL_CAMARA, PERFIL_CONDUCTO, PERFIL_SILOS, Tunel};

    const CUADRO: f32 = 1.0 / 60.0;

    fn avanzar(tunel: &mut Tunel, segundos: f32) {
        for _ in 0..(segundos / CUADRO) as u32 {
            tunel.actualizar(95.0, CUADRO);
        }
    }

    #[test]
    fn abierto_se_llena_de_anillos_seguidos_y_cerrado_se_vacia() {
        let mut tunel = Tunel::default();
        avanzar(&mut tunel, 2.0);
        assert_eq!(tunel.focos().count(), 0);
        tunel.abrir();
        avanzar(&mut tunel, 8.0);
        let anillos = tunel.anillos.len();
        assert!(anillos > 30);
        for pareja in tunel.anillos.windows(2) {
            let distancia = pareja[0].profundidad - pareja[1].profundidad;
            assert!((distancia - PERFIL_SILOS.separacion).abs() < 0.01);
        }
        assert!(
            tunel
                .anillos
                .iter()
                .all(|anillo| anillo.profundidad >= PERFIL_SILOS.entrada)
        );
        assert_eq!(tunel.focos().count(), anillos * LADOS);
        let pares = tunel.paneles(true).count() + tunel.paneles(false).count();
        assert_eq!(pares, anillos * LADOS);
        tunel.cerrar();
        avanzar(&mut tunel, 8.0);
        assert_eq!(tunel.focos().count(), 0);
    }

    #[test]
    fn llenar_cubre_de_la_entrada_a_la_camara_al_instante() {
        let mut tunel = Tunel::default();
        tunel.llenar(PERFIL_CONDUCTO);
        let primero = tunel
            .anillos
            .first()
            .map_or(0.0, |anillo| anillo.profundidad);
        let ultimo = tunel
            .anillos
            .last()
            .map_or(0.0, |anillo| anillo.profundidad);
        assert!(primero <= LIMITE_TRASERO && primero > LIMITE_TRASERO - PERFIL_CONDUCTO.separacion);
        assert!((ultimo - PERFIL_CONDUCTO.entrada).abs() < 0.02);
        tunel.actualizar(70.0, CUADRO);
        let nuevo = tunel.anillos.len();
        avanzar(&mut tunel, 1.0);
        assert!(tunel.anillos.len() >= nuevo - 1);
        tunel.vaciar();
        assert_eq!(tunel.focos().count(), 0);
        avanzar(&mut tunel, 1.0);
        assert_eq!(tunel.focos().count(), 0);
    }

    #[test]
    fn cambiar_de_perfil_ensancha_los_anillos_nuevos_poco_a_poco() {
        let mut tunel = Tunel::default();
        tunel.llenar(PERFIL_CONDUCTO);
        tunel.fijar_perfil(PERFIL_CAMARA);
        avanzar(&mut tunel, 3.0);
        let radios: Vec<f32> = tunel
            .anillos
            .iter()
            .map(|anillo| anillo.perfil.radio.x)
            .collect();
        assert!(radios.contains(&PERFIL_CONDUCTO.radio.x));
        assert!(radios.contains(&PERFIL_CAMARA.radio.x));
        for pareja in radios.windows(2) {
            assert!(pareja[1] >= pareja[0]);
            assert!(
                pareja[1] - pareja[0] <= 0.21 * (PERFIL_CAMARA.radio.x - PERFIL_CONDUCTO.radio.x)
            );
        }
    }
}
