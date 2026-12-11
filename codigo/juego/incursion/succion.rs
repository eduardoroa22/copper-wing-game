use glam::{Mat4, Quat, Vec2, Vec3};

use crate::utilidades::Azar;

const PIEZAS_POR_SEGUNDO: f32 = 26.0;
const PIEZAS_MAXIMAS: usize = 90;
const PARTE_DE_SEMILLAS: f32 = 0.4;
const NACIMIENTO_CERCANO: f32 = 12.0;
const NACIMIENTO_LEJANO: f32 = 24.0;
const HUECO_CENTRAL: Vec2 = Vec2::new(13.0, 9.0);
const ZONA_DE_NACIMIENTO: Vec2 = Vec2::new(42.0, 26.0);
const RAPIDEZ_MINIMA: f32 = 160.0;
const RAPIDEZ_MAXIMA: f32 = 240.0;
const DESTINO: Vec3 = Vec3::new(0.0, -2.0, -150.0);
const FONDO_DE_LA_SUCCION: f32 = -140.0;
const TAMANIO_DE_CHATARRA: Vec2 = Vec2::new(0.8, 2.4);
const TAMANIO_DE_SEMILLA: f32 = 1.6;
const GIRO_MAXIMO: f32 = 6.0;
const TIRON_MAXIMO: f32 = 4.5;
const RAPIDEZ_DEL_TIRON: f32 = 0.6;
const DESTINO_DEL_TIRON: Vec2 = Vec2::new(0.0, -4.0);
const SEMILLA_DEL_AZAR: u32 = 4207;

struct PiezaSuccionada {
    lugar: Vec3,
    velocidad: Vec3,
    giro: f32,
    rapidez_de_giro: f32,
    tamanio: Vec3,
    es_semilla: bool,
}

pub struct Succion {
    piezas: Vec<PiezaSuccionada>,
    azar: Azar,
    pendientes: f32,
    densidad: f32,
}

impl Succion {
    pub fn nueva() -> Self {
        Self {
            piezas: Vec::with_capacity(PIEZAS_MAXIMAS),
            azar: Azar::nuevo(SEMILLA_DEL_AZAR),
            pendientes: 0.0,
            densidad: 1.0,
        }
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.densidad = densidad.clamp(0.0, 1.0);
    }

    pub fn actualizar(&mut self, intensidad: f32, delta: f32) {
        self.pendientes += PIEZAS_POR_SEGUNDO * self.densidad * intensidad * delta;
        while self.pendientes >= 1.0 {
            self.pendientes -= 1.0;
            if self.piezas.len() < PIEZAS_MAXIMAS {
                let pieza = self.nueva_pieza();
                self.piezas.push(pieza);
            }
        }
        for pieza in &mut self.piezas {
            pieza.lugar += pieza.velocidad * delta;
            pieza.giro += pieza.rapidez_de_giro * delta;
        }
        self.piezas
            .retain(|pieza| pieza.lugar.z > FONDO_DE_LA_SUCCION);
    }

    pub fn vaciar(&mut self) {
        self.piezas.clear();
        self.pendientes = 0.0;
    }

    pub fn transformaciones(&self, semillas: bool) -> impl Iterator<Item = Mat4> + '_ {
        self.piezas
            .iter()
            .filter(move |pieza| pieza.es_semilla == semillas)
            .map(|pieza| {
                Mat4::from_scale_rotation_translation(
                    pieza.tamanio,
                    Quat::from_euler(glam::EulerRot::XYZ, pieza.giro, pieza.giro * 0.7, 0.0),
                    pieza.lugar,
                )
            })
    }

    fn nueva_pieza(&mut self) -> PiezaSuccionada {
        let lado = self.lugar_perimetral();
        let lugar = lado.extend(self.azar.entre(NACIMIENTO_CERCANO, NACIMIENTO_LEJANO));
        let rapidez = self.azar.entre(RAPIDEZ_MINIMA, RAPIDEZ_MAXIMA);
        let es_semilla = self.azar.fraccion() < PARTE_DE_SEMILLAS;
        let tamanio = if es_semilla {
            Vec3::splat(TAMANIO_DE_SEMILLA)
        } else {
            let ancho = self
                .azar
                .entre(TAMANIO_DE_CHATARRA.x, TAMANIO_DE_CHATARRA.y);
            Vec3::new(ancho, ancho * 0.3, ancho * 0.8)
        };
        PiezaSuccionada {
            lugar,
            velocidad: (DESTINO - lugar).normalize_or(Vec3::NEG_Z) * rapidez,
            giro: self.azar.entre(0.0, std::f32::consts::TAU),
            rapidez_de_giro: self.azar.entre(-GIRO_MAXIMO, GIRO_MAXIMO),
            tamanio,
            es_semilla,
        }
    }

    fn lugar_perimetral(&mut self) -> Vec2 {
        loop {
            let lugar = Vec2::new(
                self.azar.entre(-ZONA_DE_NACIMIENTO.x, ZONA_DE_NACIMIENTO.x),
                self.azar.entre(-ZONA_DE_NACIMIENTO.y, ZONA_DE_NACIMIENTO.y),
            );
            if lugar.x.abs() > HUECO_CENTRAL.x || lugar.y.abs() > HUECO_CENTRAL.y {
                return lugar;
            }
        }
    }
}

pub fn tiron_de_la_succion(posicion: Vec2, intensidad: f32) -> Vec2 {
    let hacia_la_boca = DESTINO_DEL_TIRON - posicion;
    (hacia_la_boca * RAPIDEZ_DEL_TIRON).clamp_length_max(TIRON_MAXIMO) * intensidad.clamp(0.0, 1.0)
}

#[cfg(test)]
mod pruebas {
    use super::{PIEZAS_MAXIMAS, Succion, TIRON_MAXIMO, tiron_de_la_succion};
    use glam::Vec2;

    #[test]
    fn la_chatarra_viaja_hacia_la_boca_y_deja_libre_el_centro() {
        let mut succion = Succion::nueva();
        for _ in 0..240 {
            succion.actualizar(1.0, 1.0 / 60.0);
            assert!(succion.piezas.len() <= PIEZAS_MAXIMAS);
            for pieza in &succion.piezas {
                assert!(pieza.velocidad.z < 0.0);
            }
        }
        assert!(succion.transformaciones(true).count() > 0);
        assert!(succion.transformaciones(false).count() > 0);
        succion.vaciar();
        assert_eq!(succion.transformaciones(false).count(), 0);
    }

    #[test]
    fn el_tiron_es_suave_y_se_vence_con_los_mandos() {
        let tiron = tiron_de_la_succion(Vec2::new(30.0, 18.0), 1.0);
        assert!(tiron.length() <= TIRON_MAXIMO + 0.001);
        assert!(tiron.x < 0.0 && tiron.y < 0.0);
        assert_eq!(tiron_de_la_succion(Vec2::new(0.0, -4.0), 1.0), Vec2::ZERO);
        assert_eq!(tiron_de_la_succion(Vec2::new(30.0, 18.0), 0.0), Vec2::ZERO);
    }
}
