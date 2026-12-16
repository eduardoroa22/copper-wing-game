use super::incursion::SonidosDelInterior;
use super::sonidos_de_impacto::{
    onda_de_la_explosion, onda_del_impacto_en_enemigo, onda_del_impacto_en_jefe,
};
use super::sonidos_de_la_arena::SonidosDeLaArena;
use super::sonidos_de_la_carga::SonidosDeLaCarga;
use super::sonidos_de_los_encuentros::SonidosDeLosEncuentros;
use super::sonidos_de_los_jefes::SonidosDeLosJefes;
use super::sonidos_del_agua::SonidosDelAgua;
use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdBucle, IdSonido};
use crate::utilidades::{Azar, Pasada, barrido, estallido, mezclar, pasada, ronroneo, zumbido};

const SEMILLA: u32 = 404;
const TEMA_DE_VUELO: &str = "tema_de_vuelo.ogg";
const SILENCIO_EN_DECIBELIOS: f32 = -60.0;
const MOTOR_EN_REPOSO: f32 = -15.0;
const MOTOR_A_FONDO: f32 = -7.0;
const RITMO_EN_REPOSO: f64 = 0.8;
const RITMO_A_FONDO: f64 = 1.4;
pub const PASADA_DE_SEGADORES: Pasada = Pasada {
    frecuencia: 330.0,
    caida: 0.4,
    duracion: 2.4,
    cumbre: 0.65,
    soplo: 0.35,
    volumen: 0.3,
};
pub const PASADA_DE_LA_TOLVA: Pasada = Pasada {
    frecuencia: 140.0,
    caida: 0.25,
    duracion: 4.2,
    cumbre: 0.7,
    soplo: 0.5,
    volumen: 0.4,
};

pub struct Sonidos {
    motor: Option<IdBucle>,
    laser: IdSonido,
    sobrecalentamiento: IdSonido,
    impacto: IdSonido,
    silo_roto: IdSonido,
    explosion: IdSonido,
    golpe: IdSonido,
    derribo: IdSonido,
    alarma: IdSonido,
    embestida: IdSonido,
    impacto_en_jefe: IdSonido,
    jefe_derribado: IdSonido,
    bocina: IdSonido,
    victoria: IdSonido,
    derrape: IdSonido,
    bomba_lanzada: IdSonido,
    bomba_florece: IdSonido,
    bidon: IdSonido,
    semilla: IdSonido,
    zumbido: IdSonido,
    refresco: IdSonido,
    teletipo: IdSonido,
    llave: IdSonido,
    impacto_en_enemigo: IdSonido,
    pasada: IdSonido,
    pasada_de_la_tolva: IdSonido,
    interior: SonidosDelInterior,
    carga: SonidosDeLaCarga,
    arena: SonidosDeLaArena,
    jefes: SonidosDeLosJefes,
    encuentros: SonidosDeLosEncuentros,
    agua: SonidosDelAgua,
    dentro: bool,
}

impl Sonidos {
    pub fn crear(altavoz: &mut Altavoz) -> Self {
        let mut azar = Azar::nuevo(SEMILLA);
        let motor = altavoz.registrar_bucle(&ronroneo(120.0, 240, 24, 0.5));
        let laser = barrido(1500.0, 320.0, 0.14, 0.1);
        let golpe = mezclar(
            &estallido(0.35, 0.1, 0.5, &mut azar),
            &barrido(180.0, 50.0, 0.4, 0.45),
        );
        let explosion = onda_de_la_explosion(&mut azar);
        let impacto_en_jefe = onda_del_impacto_en_jefe(&mut azar);
        let derrape = mezclar(
            &estallido(0.28, 0.7, 0.16, &mut azar),
            &barrido(420.0, 980.0, 0.22, 0.12),
        );
        let bomba_florece = mezclar(
            &estallido(0.9, 0.12, 0.3, &mut azar),
            &barrido(140.0, 560.0, 0.7, 0.28),
        );
        let teletipo = super::cinematica::sonido_del_teletipo();
        let impacto_en_enemigo = onda_del_impacto_en_enemigo(&mut azar);
        let interior = SonidosDelInterior::crear(
            altavoz,
            &[
                (Suceso::Disparo, &laser),
                (Suceso::GolpeALaNave, &golpe),
                (Suceso::SegadorDerribado, &explosion),
                (Suceso::ImpactoEnJefe, &impacto_en_jefe),
                (Suceso::Derrape, &derrape),
                (Suceso::BombaFlorece, &bomba_florece),
                (Suceso::Teletipo, &teletipo),
                (Suceso::ImpactoEnEnemigo, &impacto_en_enemigo),
            ],
        );
        Self {
            motor: altavoz.iniciar_bucle(motor, SILENCIO_EN_DECIBELIOS),
            laser: altavoz.registrar(&laser),
            sobrecalentamiento: altavoz.registrar(&mezclar(
                &barrido(420.0, 180.0, 0.45, 0.25),
                &estallido(0.5, 0.5, 0.06, &mut azar),
            )),
            impacto: altavoz.registrar(&estallido(0.09, 0.4, 0.12, &mut azar)),
            silo_roto: altavoz.registrar(&mezclar(
                &estallido(0.8, 0.06, 0.4, &mut azar),
                &barrido(140.0, 45.0, 0.6, 0.3),
            )),
            explosion: altavoz.registrar(&explosion),
            golpe: altavoz.registrar(&golpe),
            derribo: altavoz.registrar(&barrido(700.0, 50.0, 1.6, 0.4)),
            alarma: altavoz.registrar(&mezclar(
                &barrido(330.0, 660.0, 0.9, 0.3),
                &barrido(165.0, 330.0, 1.4, 0.25),
            )),
            embestida: altavoz.registrar(&mezclar(
                &barrido(70.0, 420.0, 0.7, 0.4),
                &estallido(0.7, 0.08, 0.25, &mut azar),
            )),
            impacto_en_jefe: altavoz.registrar(&impacto_en_jefe),
            jefe_derribado: altavoz.registrar(&mezclar(
                &estallido(1.8, 0.05, 0.55, &mut azar),
                &barrido(260.0, 30.0, 1.6, 0.4),
            )),
            derrape: altavoz.registrar(&derrape),
            bomba_lanzada: altavoz.registrar(&barrido(320.0, 150.0, 0.25, 0.3)),
            bomba_florece: altavoz.registrar(&bomba_florece),
            bidon: altavoz.registrar(&mezclar(
                &barrido(220.0, 520.0, 0.3, 0.3),
                &barrido(330.0, 780.0, 0.45, 0.2),
            )),
            semilla: altavoz.registrar(&mezclar(
                &barrido(1250.0, 1900.0, 0.14, 0.13),
                &barrido(1880.0, 2500.0, 0.22, 0.08),
            )),
            bocina: altavoz.registrar(&mezclar(
                &barrido(55.0, 82.0, 3.0, 0.55),
                &barrido(110.0, 123.0, 3.0, 0.3),
            )),
            victoria: altavoz.registrar(&mezclar(
                &mezclar(
                    &estallido(2.4, 0.04, 0.5, &mut azar),
                    &barrido(330.0, 990.0, 1.8, 0.3),
                ),
                &barrido(220.0, 660.0, 2.4, 0.25),
            )),
            zumbido: altavoz.registrar(&zumbido(110.0, 104.0, 1.6, 0.15, 18.0)),
            refresco: altavoz.registrar(&mezclar(
                &estallido(0.35, 0.25, 0.2, &mut azar),
                &barrido(660.0, 990.0, 0.3, 0.08),
            )),
            teletipo: altavoz.registrar(&teletipo),
            llave: altavoz.registrar(&super::cinematica::sonido_de_la_llave()),
            impacto_en_enemigo: altavoz.registrar(&impacto_en_enemigo),
            pasada: altavoz.registrar(&pasada(&PASADA_DE_SEGADORES, &mut azar)),
            pasada_de_la_tolva: altavoz.registrar(&pasada(&PASADA_DE_LA_TOLVA, &mut azar)),
            interior,
            carga: SonidosDeLaCarga::crear(altavoz, &mut azar),
            arena: SonidosDeLaArena::crear(altavoz, &mut azar),
            jefes: SonidosDeLosJefes::crear(altavoz, &mut azar),
            encuentros: SonidosDeLosEncuentros::crear(altavoz, &mut azar),
            agua: SonidosDelAgua::crear(altavoz),
            dentro: false,
        }
    }

    pub fn ajustar_motor(&self, altavoz: &mut Altavoz, intensidad: Option<f32>) {
        let Some(motor) = self.motor else {
            return;
        };
        let (volumen, ritmo) = match intensidad {
            Some(fuerza) => {
                let fuerza = fuerza.clamp(0.0, 1.0);
                (
                    MOTOR_EN_REPOSO + (MOTOR_A_FONDO - MOTOR_EN_REPOSO) * fuerza,
                    RITMO_EN_REPOSO + (RITMO_A_FONDO - RITMO_EN_REPOSO) * f64::from(fuerza),
                )
            }
            None => (SILENCIO_EN_DECIBELIOS, RITMO_EN_REPOSO),
        };
        altavoz.ajustar_bucle(motor, volumen, ritmo);
        self.interior
            .ajustar_horno(altavoz, self.dentro && intensidad.is_some());
    }

    pub fn ajustar_el_roce_del_agua(&self, altavoz: &mut Altavoz, cercania: f32) {
        self.agua.ajustar_el_roce(altavoz, cercania);
    }

    pub fn seguir_el_interior(&mut self, dentro: bool) {
        self.dentro = dentro;
    }

    pub fn empezar_musica(&self, altavoz: &mut Altavoz) {
        altavoz.sonar_musica(TEMA_DE_VUELO);
    }

    pub fn anunciar(&self, sucesos: &[Suceso], altavoz: &mut Altavoz) {
        for sonido in sucesos
            .iter()
            .filter_map(|suceso| self.sonido_con_eco(*suceso))
        {
            altavoz.reproducir(sonido);
        }
    }

    fn sonido_con_eco(&self, suceso: Suceso) -> Option<IdSonido> {
        let eco = self.dentro.then(|| self.interior.eco_de(suceso)).flatten();
        self.interior
            .propio_de(suceso)
            .or(eco)
            .or_else(|| self.sonido_de(suceso))
    }

    fn sonido_de(&self, suceso: Suceso) -> Option<IdSonido> {
        let sonido = match suceso {
            Suceso::Disparo | Suceso::PulsoDelRayo | Suceso::DisparoDeDron => self.laser,
            Suceso::DisparoDeBala => self.impacto_en_enemigo,
            Suceso::DisparoDeRemache => self.bomba_lanzada,
            Suceso::MisilLanzado => self.pasada,
            Suceso::MisilEstalla | Suceso::ChasquidoEstalla => self.explosion,
            Suceso::TruenoEstalla => self.jefe_derribado,
            Suceso::DronesFuera | Suceso::DronesVuelven => self.zumbido,
            Suceso::Sobrecalentamiento => self.sobrecalentamiento,
            Suceso::ImpactoEnSilo => self.impacto,
            Suceso::SiloRoto | Suceso::MinaEstalla => self.silo_roto,
            Suceso::SegadorDerribado | Suceso::EspantapajarosDerribado => self.explosion,
            Suceso::FumigadorDerribado => self.silo_roto,
            Suceso::GolpeALaNave => self.golpe,
            Suceso::NaveDerribada => self.derribo,
            Suceso::JefeAparece => self.alarma,
            Suceso::JefeEmbiste => self.embestida,
            Suceso::ImpactoEnJefe => self.impacto_en_jefe,
            Suceso::JefeDerribado | Suceso::PuntoDebilRoto => self.jefe_derribado,
            Suceso::CascoBlindado | Suceso::TiroEnTierra => self.impacto,
            Suceso::CosechadoraLlega => self.bocina,
            Suceso::CosechadoraVencida => self.victoria,
            Suceso::Derrape => self.derrape,
            Suceso::BombaLanzada => self.bomba_lanzada,
            Suceso::BombaFlorece => self.bomba_florece,
            Suceso::BidonRecogido => self.bidon,
            Suceso::SemillaRecogida => self.semilla,
            Suceso::ImpactoEnEnemigo => self.impacto_en_enemigo,
            Suceso::FumigadorDerribadoATiempo => self.silo_roto,
            Suceso::FumigadorAvisa => self.zumbido,
            Suceso::FumigadorEscapa => self.zumbido,
            Suceso::AnilloRefresca => self.refresco,
            Suceso::Teletipo => self.teletipo,
            Suceso::Llave => self.llave,
            Suceso::BocaAbierta => self.bocina,
            Suceso::IncursionIniciada => self.golpe,
            Suceso::AvisoAnexoTres => self.alarma,
            Suceso::CompuertaDeFuga => self.silo_roto,
            Suceso::AtaqueDesdeAtras
            | Suceso::DesgranadoraALaCola
            | Suceso::DesgranadoraPasadaDeLargo => self.pasada,
            Suceso::TolvaLlega => self.pasada_de_la_tolva,
            Suceso::DesgranadoraDerribada | Suceso::TolvaEstrellada => self.explosion,
            Suceso::EmpacadoraDerribada | Suceso::EscotillaRota => self.silo_roto,
            Suceso::TolvaDerribada => self.jefe_derribado,
            Suceso::PacaDeshecha => self.impacto,
            _ => {
                return self
                    .carga
                    .de(suceso)
                    .or_else(|| self.arena.de(suceso))
                    .or_else(|| self.jefes.de(suceso))
                    .or_else(|| self.encuentros.de(suceso))
                    .or_else(|| self.agua.de(suceso));
            }
        };
        Some(sonido)
    }
}
