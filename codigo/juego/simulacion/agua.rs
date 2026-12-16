use glam::{Vec2, Vec3};

use super::Simulacion;
use crate::juego::amenazas::{Blanco, Numero};
use crate::juego::arrozal::Arrozal;
use crate::juego::nivel::{Aguamansa, Nivel, Sector};
use crate::juego::sucesos::Suceso;

const SALPICADURA_DE_UNA_MAQUINA: usize = 90;

impl Simulacion {
    pub(super) fn en_las_esclusas() -> Self {
        Self::empezar(Nivel::de(&Aguamansa, false).repetir_desde(Sector::Esclusas))
    }

    pub(super) fn entre_las_bombas() -> Self {
        let mut simulacion = Self::empezar(Nivel::de(&Aguamansa, false));
        for numero in [Numero::Achicadora, Numero::Trasplantadora] {
            simulacion
                .amenazas
                .lanzar(numero, Vec2::ZERO, &mut simulacion.sucesos);
        }
        simulacion
    }

    pub(super) fn inundar(&mut self) {
        let arrozal = Arrozal::default();
        self.amenazas.flotar_en(arrozal.nivel());
        self.arrozal = Some(arrozal);
        self.silos.vaciar();
        self.amenazas.esconder_la_cosechadora();
    }

    pub(super) fn entrar_en_las_esclusas(&mut self) {
        if let Some(arrozal) = &mut self.arrozal {
            arrozal.entrar_en_las_esclusas();
        }
    }

    pub(super) fn acercar_las_esclusas(&mut self) {
        if let Some(arrozal) = &mut self.arrozal {
            arrozal.acercar_las_esclusas();
        }
    }

    pub(super) fn seguir_el_caudal(&mut self) {
        let Some(arrozal) = &mut self.arrozal else {
            return;
        };
        arrozal.achicar(self.amenazas.metros_achicados());
        self.amenazas.flotar_en(arrozal.nivel());
        if self.sucesos.contains(&Suceso::PasaElBagre) {
            arrozal.soltar_el_bagre(self.nave.posicion().x);
        }
        if self.sucesos.contains(&Suceso::HileraDorada) {
            self.recolectables
                .tender_una_hilera(arrozal.altura_de_la_hilera());
        }
        for lugar in self.amenazas.barrer_con_los_chorros() {
            self.anotar_la_baja(Suceso::SegadorDerribado, lugar);
        }
        let cruza = self.amenazas.cruza_un_chorro(self.nave.posicion());
        self.refrescar_con_el_riego(cruza);
    }

    pub(super) fn blancos_del_agua(&self) -> Vec<Blanco> {
        self.arrozal
            .as_ref()
            .map(|arrozal| arrozal.blancos(self.velocidad_de_avance()))
            .unwrap_or_default()
    }

    pub(super) fn salpicar_la_baja(&mut self, suceso: Suceso, lugar: Vec3) {
        let Some(arrozal) = &mut self.arrozal else {
            return;
        };
        match suceso {
            Suceso::TrasplantadoraDerribada | Suceso::AchicadoraRota => {
                arrozal.salpicar(lugar, SALPICADURA_DE_UNA_MAQUINA);
            }
            Suceso::EsclusaAbierta => {
                arrozal.salpicar(lugar, SALPICADURA_DE_UNA_MAQUINA);
                self.refrescar_con_el_riego(true);
            }
            _ => {}
        }
    }

    pub(super) fn rozar_el_agua(&mut self, delta: f32) {
        let velocidad_de_avance = self.velocidad_de_avance();
        let Some(arrozal) = &mut self.arrozal else {
            return;
        };
        arrozal.actualizar(
            &mut self.nave,
            velocidad_de_avance,
            delta,
            &mut self.sucesos,
        );
        let mut entro_un_tiro = false;
        self.arsenal.laseres().retirar_si(|punto| {
            let entra = arrozal.tragar_el_tiro(punto);
            entro_un_tiro |= entra;
            entra
        });
        if entro_un_tiro && arrozal.anunciar_el_tiro() {
            self.sucesos.push(Suceso::TiroEnElAgua);
        }
        self.tiros_enemigos
            .retirar_si(|punto| arrozal.tragar_el_tiro(punto));
    }
}
