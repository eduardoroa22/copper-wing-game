use glam::{Mat4, Vec3};

use super::arena::Traslado;
use super::chispas::Chispas;
use super::destellos::Destellos;
use super::fogonazos::Fogonazos;
use super::lluvia_de_semillas::LluviaDeSemillas;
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
const SEMILLA_DE_CHISPAS: u32 = 77;
const SEMILLA_DEL_AZAR: u32 = 1234;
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
    lluvia: LluviaDeSemillas,
    propulsor: Propulsor,
    destellos: Destellos,
    fogonazos: Fogonazos,
    cosechas: RotulosDeCosecha,
    azar: Azar,
    destello: f32,
    bruma: f32,
}

impl Efectos {
    pub fn nuevos() -> Self {
        Self {
            chispas: Chispas::nuevas(SEMILLA_DE_CHISPAS),
            lluvia: LluviaDeSemillas::default(),
            propulsor: Propulsor::default(),
            destellos: Destellos::default(),
            fogonazos: Fogonazos::default(),
            cosechas: RotulosDeCosecha::default(),
            azar: Azar::nuevo(SEMILLA_DEL_AZAR),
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
        if suceso.es_derribo() || suceso == Suceso::SiloRoto {
            self.fogonazos.encender(lugar, radio);
        }
        if suceso == Suceso::CosechadoraVencida {
            self.lluvia.empezar();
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
        self.lluvia.ajustar_densidad(densidad);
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
        self.lluvia.trasladar(traslado);
        self.destellos.trasladar(traslado);
        self.fogonazos.trasladar(traslado);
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
        self.fogonazos.actualizar(velocidad_de_avance, delta);
        self.lluvia.actualizar(velocidad_de_avance, delta);
        self.cosechas.actualizar(velocidad_de_avance, delta);
    }

    pub fn destello(&self) -> f32 {
        self.destello
    }

    pub fn chispas(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.chispas.transformaciones()
    }

    pub fn semillas(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.lluvia.transformaciones()
    }

    pub fn brillos(&self) -> impl Iterator<Item = Resplandor> + '_ {
        let de_chispas = self.chispas.puntos().map(|(lugar, tamanio)| {
            Resplandor::redondo(
                lugar,
                tamanio * BRILLO_POR_TAMANIO_DE_CHISPA,
                COLOR_DEL_BRILLO_DE_CHISPA,
            )
        });
        self.destellos
            .resplandores()
            .chain(de_chispas)
            .chain(self.fogonazos.resplandores())
    }
}

#[cfg(test)]
mod pruebas {
    use super::Efectos;
    use crate::juego::lluvia_de_semillas::DURACION_DE_LA_LLUVIA;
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
