use glam::{Mat4, Vec3};

use super::arena::Traslado;
use super::chispas::Chispas;
use super::destellos::Destellos;
use super::nubes_toxicas::COLOR_TOXICO;
use super::propulsor::{PUNTAS_DEL_MODELO, Propulsor, Vuelo};
use super::rotulos_de_cosecha::{RotuloDeCosecha, RotulosDeCosecha};
use super::sucesos::Suceso;
use crate::motor::Resplandor;
use crate::utilidades::{Azar, factor_de_suavizado};

const RAPIDEZ_DE_CALMA: f32 = 3.5;
const CHISPAS_POR_GOLPE: usize = 10;
const CHISPAS_POR_DERRAPE: usize = 3;
const CHISPAS_DEL_SACACORCHOS_POR_SEGUNDO: f32 = 26.0;
const DURACION_DE_CHISPA_DE_COBRE: f32 = 0.42;
const TAMANIO_DE_CHISPA_DE_COBRE: f32 = 0.11;
const RADIO_DEL_REBOTE: f32 = 2.2;
const COLOR_DEL_REBOTE: [f32; 4] = [1.5, 0.7, 0.28, 0.2];
const DURACION_DE_LA_LLUVIA: f32 = 9.0;
const SEMILLAS_POR_SEGUNDO: f32 = 45.0;
const ZONA_DE_LLUVIA_MINIMA: Vec3 = Vec3::new(-55.0, 26.0, -170.0);
const ZONA_DE_LLUVIA_MAXIMA: Vec3 = Vec3::new(55.0, 44.0, -15.0);
const CAIDA_DE_SEMILLA: Vec3 = Vec3::new(0.0, -4.0, 0.0);
const DURACION_DE_SEMILLA: f32 = 2.6;
const TAMANIO_DE_SEMILLA: f32 = 1.7;
const SEMILLA_DE_CHISPAS: u32 = 77;
const SEMILLA_DE_LLUVIA: u32 = 1234;
const COLOR_DE_EXPLOSION: [f32; 4] = [1.5, 0.9, 0.38, 0.38];
const COLOR_DEL_GOLPE: [f32; 4] = [1.6, 0.75, 0.3, 0.45];
const RADIO_DEL_GOLPE: f32 = 3.0;
const COLOR_DEL_BRILLO_DE_CHISPA: [f32; 4] = [1.0, 0.5, 0.12, 0.0];
const BRILLO_POR_TAMANIO_DE_CHISPA: f32 = 4.0;
const BOCANADAS_DEL_ESTALLIDO_VERDE: usize = 12;
const DISPERSION_DEL_ESTALLIDO_VERDE: f32 = 5.0;
const RADIO_DEL_ESTALLIDO_VERDE: f32 = 7.0;
const COBERTURA_DEL_ESTALLIDO_VERDE: f32 = 0.8;
const BRUMA_DEL_RIEGO: f32 = 0.35;
const DURACION_DE_LA_BRUMA: f32 = 0.6;
const COLOR_DEL_ESTALLIDO_CARGADO: [f32; 4] = [0.25, 1.4, 1.25, 0.3];
const RADIO_DEL_ESTALLIDO_CARGADO: f32 = 13.0;
const CHISPAS_DEL_ESTALLIDO_CARGADO: usize = 36;

pub struct Efectos {
    chispas: Chispas,
    semillas: Chispas,
    propulsor: Propulsor,
    destellos: Destellos,
    cosechas: RotulosDeCosecha,
    azar: Azar,
    lluvia_restante: f32,
    semillas_pendientes: f32,
    destello: f32,
    bruma: f32,
}

impl Efectos {
    pub fn nuevos() -> Self {
        Self {
            chispas: Chispas::nuevas(SEMILLA_DE_CHISPAS),
            semillas: Chispas::nuevas(SEMILLA_DE_LLUVIA),
            propulsor: Propulsor::default(),
            destellos: Destellos::default(),
            cosechas: RotulosDeCosecha::default(),
            azar: Azar::nuevo(SEMILLA_DE_LLUVIA),
            lluvia_restante: 0.0,
            semillas_pendientes: 0.0,
            destello: 0.0,
            bruma: 0.0,
        }
    }

    pub fn estallar_por(&mut self, suceso: Suceso, lugar: Vec3) {
        let (cantidad, fuerza, radio) = match suceso {
            Suceso::CascoBlindado | Suceso::TiroEnTierra | Suceso::MinaEncendida => (2, 6.0, 2.0),
            Suceso::ImpactoEnSilo | Suceso::ImpactoEnEnemigo => (5, 9.0, 2.6),
            Suceso::ImpactoEnJefe => (5, 12.0, 3.2),
            Suceso::SiloRoto
            | Suceso::MinaEstalla
            | Suceso::FumigadorDerribado
            | Suceso::FumigadorDerribadoATiempo
            | Suceso::EmpacadoraDerribada
            | Suceso::EscotillaRota => (40, 28.0, 8.0),
            Suceso::PacaDeshecha | Suceso::EscudoRoto => (14, 14.0, 4.0),
            Suceso::TolvaDerribada => (140, 45.0, 20.0),
            Suceso::PuntoDebilRoto | Suceso::TamborAlDescubierto => (140, 45.0, 20.0),
            Suceso::JefeDerribado => (220, 45.0, 24.0),
            Suceso::CosechadoraVencida => (300, 65.0, 45.0),
            Suceso::SalidaAlCielo => (180, 70.0, 60.0),
            _ => (22, 20.0, 7.0),
        };
        self.chispas.estallar(lugar, cantidad, fuerza);
        self.destellos.encender(lugar, radio, COLOR_DE_EXPLOSION);
        if suceso == Suceso::CosechadoraVencida {
            self.lluvia_restante = DURACION_DE_LA_LLUVIA;
        }
        if suceso == Suceso::FumigadorDerribadoATiempo {
            self.estallar_en_verde(lugar);
        }
    }

    pub fn estallar_la_carga(&mut self, lugar: Vec3) {
        self.chispas
            .estallar(lugar, CHISPAS_DEL_ESTALLIDO_CARGADO, 34.0);
        self.destellos.encender(
            lugar,
            RADIO_DEL_ESTALLIDO_CARGADO,
            COLOR_DEL_ESTALLIDO_CARGADO,
        );
        self.destellos.encender(
            lugar,
            RADIO_DEL_ESTALLIDO_CARGADO * 0.45,
            COLOR_DE_EXPLOSION,
        );
    }

    pub fn anunciar_cosecha(&mut self, lugar: Vec3, cantidad: u32) {
        self.cosechas.anunciar(lugar, cantidad);
    }

    pub fn rotulos_de_cosecha(&self) -> impl Iterator<Item = &RotuloDeCosecha> + '_ {
        self.cosechas.rotulos()
    }

    fn estallar_en_verde(&mut self, lugar: Vec3) {
        let [rojo, verde, azul] = COLOR_TOXICO.map(|canal| canal * COBERTURA_DEL_ESTALLIDO_VERDE);
        let color = [rojo, verde, azul, COBERTURA_DEL_ESTALLIDO_VERDE];
        for _ in 0..BOCANADAS_DEL_ESTALLIDO_VERDE {
            let mut desvio = || {
                self.azar.entre(
                    -DISPERSION_DEL_ESTALLIDO_VERDE,
                    DISPERSION_DEL_ESTALLIDO_VERDE,
                )
            };
            let lugar = lugar + Vec3::new(desvio(), desvio(), desvio());
            self.destellos
                .encender(lugar, RADIO_DEL_ESTALLIDO_VERDE, color);
        }
    }

    pub fn rociar(&mut self) {
        self.bruma = BRUMA_DEL_RIEGO;
    }

    pub fn bruma(&self) -> f32 {
        self.bruma
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.chispas.ajustar_densidad(densidad);
        self.semillas.ajustar_densidad(densidad);
        self.propulsor.ajustar_densidad(densidad);
    }

    pub fn golpear_a_la_nave(&mut self, lugar: Vec3) {
        self.destello = 1.0;
        self.chispas.estallar(lugar, CHISPAS_POR_GOLPE, 12.0);
        self.destellos
            .encender(lugar, RADIO_DEL_GOLPE, COLOR_DEL_GOLPE);
    }

    pub fn avivar_propulsor(
        &mut self,
        vuelo: Option<&Vuelo>,
        velocidad_de_avance: f32,
        delta: f32,
    ) {
        self.propulsor.actualizar(vuelo, velocidad_de_avance, delta);
    }

    pub fn propulsor(&self) -> &Propulsor {
        &self.propulsor
    }

    pub fn rebotar(&mut self, lugar: Vec3) {
        self.chispas.estallar(lugar, CHISPAS_POR_DERRAPE, 14.0);
        self.destellos
            .encender(lugar, RADIO_DEL_REBOTE, COLOR_DEL_REBOTE);
    }

    pub fn trazar_el_sacacorchos(&mut self, nave: Mat4, delta: f32) {
        for punta in PUNTAS_DEL_MODELO {
            if self.azar.entre(0.0, 1.0) < CHISPAS_DEL_SACACORCHOS_POR_SEGUNDO * delta {
                self.chispas.soltar(
                    nave.transform_point3(punta),
                    nave.transform_vector3(punta) * 2.0,
                    DURACION_DE_CHISPA_DE_COBRE,
                    TAMANIO_DE_CHISPA_DE_COBRE,
                );
            }
        }
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        self.chispas.trasladar(traslado);
        self.semillas.trasladar(traslado);
        self.destellos.trasladar(traslado);
        self.cosechas.trasladar(traslado);
        self.propulsor.trasladar(traslado);
    }

    pub fn chispear(&mut self, lugar: Vec3) {
        self.chispas.estallar(lugar, CHISPAS_POR_DERRAPE, 7.0);
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        self.destello -= self.destello * factor_de_suavizado(RAPIDEZ_DE_CALMA, delta);
        self.bruma = (self.bruma - BRUMA_DEL_RIEGO / DURACION_DE_LA_BRUMA * delta).max(0.0);
        self.chispas.actualizar(velocidad_de_avance, delta);
        self.destellos.actualizar(velocidad_de_avance, delta);
        self.semillas.actualizar(velocidad_de_avance, delta);
        self.cosechas.actualizar(velocidad_de_avance, delta);
        if self.lluvia_restante > 0.0 {
            self.lluvia_restante -= delta;
            self.semillas_pendientes += SEMILLAS_POR_SEGUNDO * delta;
        }
        while self.semillas_pendientes >= 1.0 {
            self.semillas_pendientes -= 1.0;
            let lugar = Vec3::new(
                self.azar
                    .entre(ZONA_DE_LLUVIA_MINIMA.x, ZONA_DE_LLUVIA_MAXIMA.x),
                self.azar
                    .entre(ZONA_DE_LLUVIA_MINIMA.y, ZONA_DE_LLUVIA_MAXIMA.y),
                self.azar
                    .entre(ZONA_DE_LLUVIA_MINIMA.z, ZONA_DE_LLUVIA_MAXIMA.z),
            );
            self.semillas.soltar(
                lugar,
                CAIDA_DE_SEMILLA,
                DURACION_DE_SEMILLA,
                TAMANIO_DE_SEMILLA,
            );
        }
    }

    pub fn destello(&self) -> f32 {
        self.destello
    }

    pub fn chispas(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.chispas.transformaciones()
    }

    pub fn semillas(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.semillas.transformaciones()
    }

    pub fn brillos(&self) -> impl Iterator<Item = Resplandor> + '_ {
        let de_chispas = self.chispas.puntos().map(|(lugar, tamanio)| {
            Resplandor::redondo(
                lugar,
                tamanio * BRILLO_POR_TAMANIO_DE_CHISPA,
                COLOR_DEL_BRILLO_DE_CHISPA,
            )
        });
        self.destellos.resplandores().chain(de_chispas)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DURACION_DE_LA_LLUVIA, Efectos};
    use crate::juego::sucesos::Suceso;
    use glam::Vec3;

    #[test]
    fn vencer_a_la_cosechadora_hace_llover_semillas_un_rato() {
        let mut efectos = Efectos::nuevos();
        efectos.actualizar(70.0, 0.5);
        assert_eq!(efectos.semillas().count(), 0);
        efectos.estallar_por(Suceso::CosechadoraVencida, Vec3::ZERO);
        efectos.actualizar(70.0, 0.5);
        assert!(efectos.semillas().count() > 10);
        for _ in 0..((DURACION_DE_LA_LLUVIA + 4.0) * 30.0) as u32 {
            efectos.actualizar(70.0, 1.0 / 30.0);
        }
        assert_eq!(efectos.semillas().count(), 0);
    }

    #[test]
    fn cada_estallido_enciende_un_destello_y_sus_chispas_brillan() {
        let mut efectos = Efectos::nuevos();
        assert_eq!(efectos.brillos().count(), 0);
        efectos.estallar_por(Suceso::SegadorDerribado, Vec3::NEG_Z * 60.0);
        assert!(efectos.brillos().count() > 1);
        efectos.actualizar(0.0, 3.0);
        assert_eq!(efectos.brillos().count(), 0);
    }

    #[test]
    fn el_destello_del_golpe_se_apaga() {
        let mut efectos = Efectos::nuevos();
        efectos.golpear_a_la_nave(Vec3::ZERO);
        assert_eq!(efectos.destello(), 1.0);
        efectos.actualizar(70.0, 5.0);
        assert!(efectos.destello() < 0.01);
    }
}
