use crate::motor::{Entrada, Tecla};

const TECLA_DE_DISPARO: Tecla = Tecla::Space;
const TECLA_DE_CARGA: Tecla = Tecla::KeyR;
const TIROS_POR_RAFAGA: u32 = 3;
pub const ESPERA_PARA_CARGAR: f32 = 0.18;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ModoDeDisparo {
    #[default]
    Rafaga,
    Continuo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pulso {
    pub dispara: bool,
    pub carga: bool,
}

#[derive(Default)]
pub struct Gatillo {
    modo: ModoDeDisparo,
    sostenido: f32,
    estaba_pulsado: bool,
    pendientes: u32,
}

impl Gatillo {
    pub fn fijar_modo(&mut self, modo: ModoDeDisparo) {
        self.modo = modo;
        self.pendientes = 0;
        self.sostenido = 0.0;
    }

    pub fn leer(&mut self, entrada: &Entrada, puede_actuar: bool, delta: f32) -> Pulso {
        let principal = entrada.esta_pulsada(TECLA_DE_DISPARO) && puede_actuar;
        if self.modo == ModoDeDisparo::Continuo {
            return Pulso {
                dispara: principal,
                carga: entrada.esta_pulsada(TECLA_DE_CARGA) && puede_actuar,
            };
        }
        if principal && !self.estaba_pulsado && self.pendientes == 0 {
            self.pendientes = TIROS_POR_RAFAGA;
        }
        self.estaba_pulsado = principal;
        self.sostenido = if principal {
            self.sostenido + delta
        } else {
            0.0
        };
        Pulso {
            dispara: self.pendientes > 0 && puede_actuar,
            carga: self.sostenido >= ESPERA_PARA_CARGAR,
        }
    }

    pub fn contar_tiro(&mut self) {
        self.pendientes = self.pendientes.saturating_sub(1);
    }

    pub fn cancelar_la_rafaga(&mut self) {
        self.pendientes = 0;
    }
}

#[cfg(test)]
mod pruebas {
    use super::{ESPERA_PARA_CARGAR, Gatillo, ModoDeDisparo};
    use crate::motor::{Entrada, Tecla};

    const CUADRO: f32 = 1.0 / 60.0;

    fn con(teclas: &[Tecla]) -> Entrada {
        let mut entrada = Entrada::default();
        teclas.iter().for_each(|tecla| entrada.pulsar(*tecla));
        entrada
    }

    #[test]
    fn un_toque_pide_tres_tiros_y_mantener_carga() {
        let mut gatillo = Gatillo::default();
        let espacio = con(&[Tecla::Space]);
        let pulso = gatillo.leer(&espacio, true, CUADRO);
        assert!(pulso.dispara && !pulso.carga);
        (0..3).for_each(|_| gatillo.contar_tiro());
        let mut pulso = gatillo.leer(&espacio, true, CUADRO);
        assert!(!pulso.dispara);
        for _ in 0..(ESPERA_PARA_CARGAR / CUADRO) as u32 + 1 {
            pulso = gatillo.leer(&espacio, true, CUADRO);
        }
        assert!(pulso.carga);
        assert!(!gatillo.leer(&Entrada::default(), true, CUADRO).carga);
    }

    #[test]
    fn el_disparo_continuo_dispara_sin_parar_y_carga_con_la_r() {
        let mut gatillo = Gatillo::default();
        gatillo.fijar_modo(ModoDeDisparo::Continuo);
        let espacio = con(&[Tecla::Space]);
        for _ in 0..30 {
            let pulso = gatillo.leer(&espacio, true, CUADRO);
            assert!(pulso.dispara && !pulso.carga);
            gatillo.contar_tiro();
        }
        assert!(gatillo.leer(&con(&[Tecla::KeyR]), true, CUADRO).carga);
    }
}
