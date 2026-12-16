use glam::{Mat4, Quat, Vec3};

use super::deposito::Valvula;
use super::mangueras::TRAMOS;
use super::medidas::{CHIMENEAS, SENSORES, VALVULA, VISORES};
use super::patas::Pata;
use super::{Drenadora, Fase, HUNDIMIENTO};
use crate::juego::modelos::Modelos;
use crate::juego::piezas::fuerza_del_destello;
use crate::juego::resaltes::{RESALTE_DEL_CAMPO, RESALTE_ENEMIGO, resalte_con_impacto};
use crate::juego::simulacion::Simulacion;
use crate::motor::{Escena, Resplandor};

const ROJO: [f32; 4] = [1.6, 0.12, 0.05, 0.7];
const AMBAR: [f32; 4] = [1.3, 0.6, 0.1, 0.35];
const TEAL: [f32; 4] = [0.1, 0.75, 0.7, 0.1];
const NUCLEO: [f32; 3] = [1.0, 0.85, 0.65];
const HUMO: [f32; 4] = [0.12, 0.11, 0.12, 0.42];
const BOCANADAS: usize = 6;
const ESPUMA: [f32; 4] = [0.34, 0.42, 0.41, 0.36];
const MOTAS_DE_LA_CRESTA: usize = 46;
const TAMANIO_DE_LA_BOCA: f32 = 11.0;
const GOTAS_POR_FUGA: usize = 14;
const PUNTOS_DE_LA_MARCA: usize = 12;

pub fn componer_la_drenadora(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let (Some(drenadora), Some(arrozal)) = (&simulacion.drenadora, &simulacion.arrozal) else {
        return;
    };
    let nivel = arrozal.nivel();
    let piezas = modelos.escenario.drenadora;
    for ola in drenadora.olas.iter() {
        escena.agregar_resaltado(piezas.ola, ola.forma(nivel), RESALTE_DEL_CAMPO);
        escena.agregar_resplandores(
            espuma_de_la_cresta(ola.lejania, nivel + ola.cresta(nivel), drenadora.tiempo)
                .into_iter(),
        );
    }
    let ya_se_hundio = drenadora.fase == Fase::Ola && drenadora.reloj > HUNDIMIENTO;
    if ya_se_hundio || drenadora.fase == Fase::Vencida {
        return;
    }
    drenadora.componer_el_cuerpo(modelos, escena);
    if drenadora.fase < Fase::Patas {
        drenadora.componer_las_mangueras(nivel, modelos, escena);
    }
    if drenadora.fase > Fase::Mangueras {
        for pata in &drenadora.patas.lista {
            drenadora.componer_una_pata(pata, nivel, modelos, escena);
        }
    }
}

impl Drenadora {
    fn componer_el_cuerpo(&self, modelos: &Modelos, escena: &mut Escena) {
        let destello = fuerza_del_destello(self.deposito.destello);
        let resalte = resalte_con_impacto(RESALTE_ENEMIGO, destello * 0.2);
        let cuerpo = modelos.enemigos.drenadora;
        let forma = self.postura.forma();
        escena.agregar_resaltado(cuerpo.id, forma * cuerpo.ajuste, resalte);
        let en = |local: Vec3| self.postura.punto(local);
        let latido = 0.7 + 0.3 * (self.tiempo * 4.0).sin();
        let mut brillos: Vec<Resplandor> = SENSORES
            .iter()
            .map(|sensor| Resplandor::redondo(en(*sensor), 4.2, ROJO).con_nucleo(NUCLEO, 0.3))
            .collect();
        for (visor, vida) in VISORES.iter().zip(self.deposito.visores) {
            if vida == 0 {
                continue;
            }
            let expuesto = self.deposito.valvula == Valvula::Trabada;
            let (color, radio) = if expuesto { (AMBAR, 10.0) } else { (TEAL, 6.5) };
            brillos.push(Resplandor::redondo(en(*visor), radio, color).atenuado(latido));
        }
        if self.fase == Fase::Deposito {
            let apertura = self.deposito.apertura();
            brillos.push(
                Resplandor::redondo(en(VALVULA) + Vec3::Z * 2.0, 5.0 + 8.0 * apertura, AMBAR)
                    .con_nucleo(NUCLEO, 0.25)
                    .atenuado(0.25 + 0.75 * apertura * latido),
            );
        }
        if self.fase == Fase::Reventon {
            brillos.extend(self.fugas_de_agua());
        }
        for (indice, chimenea) in CHIMENEAS.iter().enumerate() {
            for bocanada in 0..BOCANADAS {
                let puesto = bocanada as f32 / BOCANADAS as f32 + indice as f32 * 0.13;
                let edad = (self.tiempo * 0.45 + puesto).fract();
                let deriva = Vec3::new(edad * 6.0, edad * 34.0, edad * 24.0);
                brillos.push(
                    Resplandor::redondo(en(*chimenea) + deriva, 4.0 + 11.0 * edad, HUMO)
                        .atenuado((1.0 - edad) * (edad * 8.0).min(1.0)),
                );
            }
        }
        escena.agregar_resplandores(brillos.into_iter());
    }

    fn fugas_de_agua(&self) -> impl Iterator<Item = Resplandor> + '_ {
        let fuerza = (self.reloj * 0.8).min(1.0);
        (0..VISORES.len() * GOTAS_POR_FUGA).map(move |indice| {
            let visor = VISORES[indice % VISORES.len()];
            let puesto = (indice / VISORES.len()) as f32 / GOTAS_POR_FUGA as f32;
            let edad = (puesto + self.tiempo * 1.7).fract();
            let lado = visor.x.signum() * 18.0 * edad;
            let caida = 8.0 * edad - 40.0 * edad * edad;
            let chorro = Vec3::new(lado, caida, 52.0 * edad) * fuerza;
            Resplandor::redondo(self.postura.punto(visor) + chorro, 2.4 + 3.2 * edad, ESPUMA)
                .alargado(Vec3::new(lado * 0.1, -2.0 * edad, 4.0))
        })
    }

    fn componer_las_mangueras(&self, nivel: f32, modelos: &Modelos, escena: &mut Escena) {
        let piezas = modelos.escenario.drenadora;
        let boca = modelos.enemigos.boca_de_manguera;
        for manguera in &self.mangueras.lista {
            if manguera.se_hundio() {
                continue;
            }
            let puntos = manguera.recorrido(nivel);
            escena.agregar_varios_resaltados(
                piezas.tramo,
                (0..TRAMOS).map(|tramo| entre(puntos[tramo], puntos[tramo + 1])),
                RESALTE_ENEMIGO,
            );
            let rumbo = (puntos[TRAMOS] - puntos[TRAMOS - 1]).normalize_or(Vec3::Z);
            let mirada = rumbo.lerp(Vec3::Z, 0.55).normalize_or(Vec3::Z);
            let forma = Mat4::from_scale_rotation_translation(
                Vec3::splat(TAMANIO_DE_LA_BOCA),
                Quat::from_rotation_arc(Vec3::Z, mirada),
                manguera.cabeza,
            );
            let resalte =
                resalte_con_impacto(RESALTE_ENEMIGO, fuerza_del_destello(manguera.destello));
            escena.agregar_resaltado(boca.id, forma * boca.ajuste, resalte);
            if !manguera.esta_rota() {
                let luz = manguera.cabeza + mirada * 3.0;
                escena.agregar_resplandores(
                    [Resplandor::redondo(luz, 4.5, ROJO).atenuado(self.mangueras.latido())]
                        .into_iter(),
                );
            }
        }
        if let Some((lugar, carga)) = self.mangueras.aviso() {
            escena.agregar_resplandores(
                [
                    Resplandor::redondo(lugar + Vec3::Z * 4.0, 5.0 + 5.0 * carga, AMBAR)
                        .con_nucleo(NUCLEO, 0.3)
                        .atenuado(carga),
                ]
                .into_iter(),
            );
        }
    }

    fn componer_una_pata(&self, pata: &Pata, nivel: f32, modelos: &Modelos, escena: &mut Escena) {
        let piezas = modelos.escenario.drenadora;
        let huesos = pata.huesos(&self.postura);
        let impacto = resalte_con_impacto(RESALTE_ENEMIGO, fuerza_del_destello(pata.destello));
        let resalte = RESALTE_ENEMIGO;
        escena.agregar_resaltado(piezas.muslo, entre(huesos.cadera, huesos.rodilla), resalte);
        escena.agregar_resaltado(piezas.canilla, entre(huesos.rodilla, huesos.pie), resalte);
        escena.agregar_resaltado(piezas.pie, Mat4::from_translation(huesos.pie), resalte);
        let (rodilla, luz) = if pata.esta_rota() {
            (piezas.rodilla_rota, None)
        } else {
            let brillo = Resplandor::redondo(huesos.rodilla + Vec3::Z * 5.0, 7.0, ROJO)
                .con_nucleo(NUCLEO, 0.28);
            (piezas.rodilla, Some(brillo))
        };
        escena.agregar_resaltado(rodilla, Mat4::from_translation(huesos.rodilla), impacto);
        escena.agregar_resplandores(luz.into_iter());
        if let Some(marca) = pata.marca() {
            escena.agregar_resplandores((0..PUNTOS_DE_LA_MARCA).map(|punto| {
                let angulo = punto as f32 / PUNTOS_DE_LA_MARCA as f32 * std::f32::consts::TAU
                    + self.tiempo * 2.0;
                let borde = Vec3::new(angulo.cos(), 0.0, angulo.sin()) * 12.0;
                Resplandor::redondo(marca.with_y(nivel + 0.4) + borde, 2.2, ROJO).en_el_suelo()
            }));
        }
    }
}

fn entre(desde: Vec3, hasta: Vec3) -> Mat4 {
    let tramo = hasta - desde;
    Mat4::from_scale_rotation_translation(
        Vec3::new(1.0, tramo.length().max(0.1), 1.0),
        Quat::from_rotation_arc(Vec3::Y, tramo.normalize_or(Vec3::Y)),
        desde,
    )
}

fn espuma_de_la_cresta(lejania: f32, altura: f32, tiempo: f32) -> Vec<Resplandor> {
    (0..MOTAS_DE_LA_CRESTA)
        .map(|mota| {
            let puesto = mota as f32 / MOTAS_DE_LA_CRESTA as f32;
            let x = (puesto * 2.0 - 1.0) * 92.0;
            let vaiven = (tiempo * 6.0 + mota as f32 * 2.3).sin();
            let lugar = Vec3::new(x, altura + 0.6 + vaiven, lejania + 1.5);
            Resplandor::redondo(lugar, 3.4 + vaiven * 0.9, ESPUMA).alargado(Vec3::X * 2.6)
        })
        .collect()
}
