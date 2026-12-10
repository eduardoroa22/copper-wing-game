use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdSonido};
use crate::utilidades::{Azar, barrido, estallido, mezclar, zumbido};

const SEMILLA: u32 = 404;

pub struct Sonidos {
    laser: IdSonido,
    sobrecalentamiento: IdSonido,
    impacto: IdSonido,
    silo_roto: IdSonido,
    explosion: IdSonido,
    golpe: IdSonido,
    derribo: IdSonido,
}

impl Sonidos {
    pub fn crear(altavoz: &mut Altavoz) -> Self {
        let mut azar = Azar::nuevo(SEMILLA);
        let motor = mezclar(&zumbido(55.0, 110, 0.05), &zumbido(82.5, 165, 0.03));
        let motor_en_marcha = altavoz.registrar_bucle(&motor);
        altavoz.reproducir(motor_en_marcha);
        Self {
            laser: altavoz.registrar(&barrido(1500.0, 320.0, 0.14, 0.16)),
            sobrecalentamiento: altavoz.registrar(&mezclar(
                &barrido(420.0, 180.0, 0.45, 0.25),
                &estallido(0.5, 0.5, 0.06, &mut azar),
            )),
            impacto: altavoz.registrar(&estallido(0.09, 0.4, 0.12, &mut azar)),
            silo_roto: altavoz.registrar(&mezclar(
                &estallido(0.8, 0.06, 0.4, &mut azar),
                &barrido(140.0, 45.0, 0.6, 0.3),
            )),
            explosion: altavoz.registrar(&mezclar(
                &estallido(0.45, 0.15, 0.32, &mut azar),
                &barrido(300.0, 70.0, 0.35, 0.25),
            )),
            golpe: altavoz.registrar(&mezclar(
                &estallido(0.35, 0.1, 0.5, &mut azar),
                &barrido(180.0, 50.0, 0.4, 0.45),
            )),
            derribo: altavoz.registrar(&barrido(700.0, 50.0, 1.6, 0.4)),
        }
    }

    pub fn anunciar(&self, sucesos: &[Suceso], altavoz: &mut Altavoz) {
        for suceso in sucesos {
            altavoz.reproducir(self.sonido_de(*suceso));
        }
    }

    fn sonido_de(&self, suceso: Suceso) -> IdSonido {
        match suceso {
            Suceso::Disparo => self.laser,
            Suceso::Sobrecalentamiento => self.sobrecalentamiento,
            Suceso::ImpactoEnSilo => self.impacto,
            Suceso::SiloRoto => self.silo_roto,
            Suceso::SegadorDerribado => self.explosion,
            Suceso::GolpeALaNave => self.golpe,
            Suceso::NaveDerribada => self.derribo,
        }
    }
}
