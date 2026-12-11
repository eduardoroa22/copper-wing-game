use crate::juego::sucesos::Suceso;
use crate::motor::{Altavoz, IdBucle, IdSonido};
use crate::utilidades::{
    Azar, barrido, estallido, fragor, mezclar, rafaga, retrasar, reverberar_metalico, zumbido,
};

const SEMILLA: u32 = 7303;
const HORNO_ENCENDIDO: f32 = -9.0;
const HORNO_APAGADO: f32 = -60.0;
const RITMO_DEL_HORNO: f64 = 1.0;
const SILBIDOS_DE_LA_ALARMA: usize = 3;
const SEPARACION_DE_LOS_SILBIDOS: f32 = 0.34;
const CHASQUIDOS_DEL_CRUJIDO: [f32; 5] = [0.0, 0.07, 0.11, 0.2, 0.26];

pub struct SonidosDelInterior {
    horno: Option<IdBucle>,
    alarma_de_expulsion: IdSonido,
    despresurizacion: IdSonido,
    golpe_de_aire: IdSonido,
    crujido: IdSonido,
    ecos: Vec<(Suceso, IdSonido)>,
}

impl SonidosDelInterior {
    pub fn crear(altavoz: &mut Altavoz, secos: &[(Suceso, &[f32])]) -> Self {
        let mut azar = Azar::nuevo(SEMILLA);
        let horno = altavoz.registrar_bucle(&onda_del_horno(&mut azar));
        Self {
            horno: altavoz.iniciar_bucle(horno, HORNO_APAGADO),
            alarma_de_expulsion: altavoz.registrar(&onda_de_la_alarma_de_expulsion()),
            despresurizacion: altavoz.registrar(&onda_de_la_despresurizacion(&mut azar)),
            golpe_de_aire: altavoz.registrar(&onda_del_golpe_de_aire(&mut azar)),
            crujido: altavoz.registrar(&onda_del_crujido(&mut azar)),
            ecos: secos
                .iter()
                .map(|(suceso, onda)| (*suceso, altavoz.registrar(&reverberar_metalico(onda))))
                .collect(),
        }
    }

    pub fn propio_de(&self, suceso: Suceso) -> Option<IdSonido> {
        match suceso {
            Suceso::AvisoAnexoTres => Some(self.alarma_de_expulsion),
            Suceso::CompuertaDeFuga => Some(self.despresurizacion),
            Suceso::IncursionIniciada | Suceso::SalidaAlCielo => Some(self.golpe_de_aire),
            Suceso::ChatarraAvisa => Some(self.crujido),
            _ => None,
        }
    }

    pub fn eco_de(&self, suceso: Suceso) -> Option<IdSonido> {
        self.ecos
            .iter()
            .find(|(otro, _)| *otro == suceso)
            .map(|(_, sonido)| *sonido)
    }

    pub fn ajustar_horno(&self, altavoz: &mut Altavoz, encendido: bool) {
        if let Some(horno) = self.horno {
            let volumen = if encendido {
                HORNO_ENCENDIDO
            } else {
                HORNO_APAGADO
            };
            altavoz.ajustar_bucle(horno, volumen, RITMO_DEL_HORNO);
        }
    }
}

pub fn onda_del_horno(azar: &mut Azar) -> Vec<f32> {
    fragor(110.0, 275, 3, 0.42, azar)
}

pub fn onda_de_la_alarma_de_expulsion() -> Vec<f32> {
    let silbido = mezclar(
        &barrido(480.0, 960.0, 0.3, 0.5),
        &barrido(240.0, 480.0, 0.3, 0.26),
    );
    let alarma = (0..SILBIDOS_DE_LA_ALARMA).fold(Vec::new(), |alarma, orden| {
        mezclar(
            &alarma,
            &retrasar(&silbido, orden as f32 * SEPARACION_DE_LOS_SILBIDOS),
        )
    });
    reverberar_metalico(&alarma)
}

pub fn onda_de_la_despresurizacion(azar: &mut Azar) -> Vec<f32> {
    reverberar_metalico(&mezclar(
        &rafaga(1.8, 0.1, 0.21, azar),
        &zumbido(150.0, 105.0, 1.8, 0.15, 7.0),
    ))
}

pub fn onda_del_golpe_de_aire(azar: &mut Azar) -> Vec<f32> {
    mezclar(
        &rafaga(0.55, 0.35, 0.32, azar),
        &barrido(220.0, 105.0, 0.4, 0.42),
    )
}

pub fn onda_del_crujido(azar: &mut Azar) -> Vec<f32> {
    let quejido = mezclar(
        &barrido(280.0, 210.0, 0.7, 0.36),
        &barrido(773.0, 580.0, 0.7, 0.13),
    );
    let crujido = CHASQUIDOS_DEL_CRUJIDO
        .iter()
        .fold(quejido, |crujido, momento| {
            let chasquido = mezclar(
                &barrido(1400.0, 1100.0, 0.025, 0.18),
                &estallido(0.025, 0.6, 0.14, azar),
            );
            mezclar(&crujido, &retrasar(&chasquido, *momento))
        });
    reverberar_metalico(&crujido)
}
