use super::sucesos::Suceso;

pub const CON_ECO_EN_EL_INTERIOR: [&str; 12] = [
    "laser",
    "golpe",
    "explosion",
    "impacto_en_jefe",
    "derrape",
    "bomba_florece",
    "teletipo",
    "impacto_en_enemigo",
    "disparo_de_bala",
    "disparo_de_remache",
    "pulso_del_rayo",
    "misil_estalla",
];

pub const EFECTOS: [&str; 80] = [
    "achicadora",
    "alarma",
    "alarma_de_expulsion",
    "apertura",
    "auxilio",
    "barrido_de_manguera",
    "bidon",
    "blanco_fijado",
    "bocina",
    "bomba_florece",
    "bomba_lanzada",
    "carga_iniciada",
    "chasquido_estalla",
    "choque_con_el_agua",
    "chorro_a_presion",
    "chorro_de_agua",
    "coletazo",
    "cosecha",
    "crujido",
    "deposito_revienta",
    "derrape",
    "derribo",
    "despejado",
    "despresurizacion",
    "disparo_de_bala",
    "disparo_de_dron",
    "disparo_de_remache",
    "drones_fuera",
    "drones_vuelven",
    "embestida",
    "esclusa_abierta",
    "escudo_roto",
    "estallido_cargado",
    "explosion",
    "freno",
    "golpe",
    "golpe_de_aire",
    "hundimiento",
    "impacto",
    "impacto_en_enemigo",
    "impacto_en_jefe",
    "jefe_acelera",
    "jefe_derribado",
    "jefe_prepara",
    "jefe_puas",
    "jefe_vapor",
    "laser",
    "llamada_de_la_drenadora",
    "llave",
    "manguera_rota",
    "mecha",
    "misil_estalla",
    "misil_lanzado",
    "ojo",
    "ola_gigante",
    "pasada",
    "pasada_de_la_tolva",
    "perimetro",
    "pisada_colosal",
    "premio",
    "pulso_del_rayo",
    "refresco",
    "retirada",
    "rodilla_rota",
    "sacacorchos",
    "salto_en_el_agua",
    "semilla",
    "siembra_de_minas",
    "silo_roto",
    "sobrecalentamiento",
    "tambor",
    "teletipo",
    "tiro_cargado",
    "tiro_desviado",
    "tiro_en_el_agua",
    "trueno_estalla",
    "valvula_trabada",
    "victoria",
    "vuelta",
    "zumbido",
];

pub fn efecto_del_interior(suceso: Suceso) -> Option<&'static str> {
    Some(match suceso {
        Suceso::AvisoAnexoTres => "alarma_de_expulsion",
        Suceso::CompuertaDeFuga => "despresurizacion",
        Suceso::IncursionIniciada | Suceso::SalidaAlCielo => "golpe_de_aire",
        Suceso::ChatarraAvisa => "crujido",
        _ => return None,
    })
}

pub fn efecto_de(suceso: Suceso) -> Option<&'static str> {
    del_vuelo(suceso)
        .or_else(|| de_las_armas(suceso))
        .or_else(|| de_los_enemigos(suceso))
        .or_else(|| de_la_drenadora(suceso))
        .or_else(|| de_los_avisos(suceso))
}

fn del_vuelo(suceso: Suceso) -> Option<&'static str> {
    Some(match suceso {
        Suceso::Disparo => "laser",
        Suceso::Sobrecalentamiento => "sobrecalentamiento",
        Suceso::GolpeALaNave => "golpe",
        Suceso::NaveDerribada => "derribo",
        Suceso::Derrape => "derrape",
        Suceso::Sacacorchos => "sacacorchos",
        Suceso::VueltaEnU => "vuelta",
        Suceso::TiroDesviado => "tiro_desviado",
        Suceso::CargaIniciada => "carga_iniciada",
        Suceso::BlancoFijado => "blanco_fijado",
        Suceso::TiroCargado => "tiro_cargado",
        Suceso::EstallidoCargado => "estallido_cargado",
        Suceso::Cosecha(_) => "cosecha",
        Suceso::BombaLanzada => "bomba_lanzada",
        Suceso::BombaFlorece => "bomba_florece",
        Suceso::BidonRecogido => "bidon",
        Suceso::SemillaRecogida => "semilla",
        Suceso::AnilloRefresca => "refresco",
        Suceso::AguaGolpeada => "salto_en_el_agua",
        Suceso::AguaEmbestida => "choque_con_el_agua",
        Suceso::TiroEnElAgua => "tiro_en_el_agua",
        Suceso::NaveHundida => "hundimiento",
        Suceso::EsclusaAbierta => "esclusa_abierta",
        Suceso::PasaElBagre => "coletazo",
        _ => return None,
    })
}

fn de_las_armas(suceso: Suceso) -> Option<&'static str> {
    Some(match suceso {
        Suceso::DisparoDeBala => "disparo_de_bala",
        Suceso::DisparoDeRemache => "disparo_de_remache",
        Suceso::PulsoDelRayo => "pulso_del_rayo",
        Suceso::DisparoDeDron => "disparo_de_dron",
        Suceso::MisilLanzado => "misil_lanzado",
        Suceso::MisilEstalla => "misil_estalla",
        Suceso::ChasquidoEstalla => "chasquido_estalla",
        Suceso::TruenoEstalla => "trueno_estalla",
        Suceso::DronesFuera => "drones_fuera",
        Suceso::DronesVuelven => "drones_vuelven",
        _ => return None,
    })
}

fn de_los_enemigos(suceso: Suceso) -> Option<&'static str> {
    Some(match suceso {
        Suceso::ImpactoEnSilo
        | Suceso::CascoBlindado
        | Suceso::TiroEnTierra
        | Suceso::PacaDeshecha => "impacto",
        Suceso::SiloRoto
        | Suceso::MinaEstalla
        | Suceso::FumigadorDerribado
        | Suceso::FumigadorDerribadoATiempo
        | Suceso::CompuertaDeFuga
        | Suceso::EmpacadoraDerribada
        | Suceso::EscotillaRota => "silo_roto",
        Suceso::SegadorDerribado
        | Suceso::EspantapajarosDerribado
        | Suceso::DesgranadoraDerribada
        | Suceso::TolvaEstrellada => "explosion",
        Suceso::ImpactoEnEnemigo => "impacto_en_enemigo",
        Suceso::ImpactoEnJefe => "impacto_en_jefe",
        Suceso::JefeDerribado | Suceso::PuntoDebilRoto | Suceso::TolvaDerribada => "jefe_derribado",
        Suceso::CosechadoraVencida => "victoria",
        Suceso::IncursionIniciada => "golpe",
        Suceso::JefeEmbiste => "embestida",
        Suceso::FumigadorAvisa | Suceso::FumigadorEscapa => "zumbido",
        Suceso::AtaqueDesdeAtras
        | Suceso::DesgranadoraALaCola
        | Suceso::DesgranadoraPasadaDeLargo => "pasada",
        Suceso::TolvaLlega => "pasada_de_la_tolva",
        Suceso::EscudoRoto => "escudo_roto",
        Suceso::MinaEncendida => "mecha",
        Suceso::JefeAcelera => "jefe_acelera",
        Suceso::JefePreparaPuas => "jefe_prepara",
        Suceso::JefeLanzaPuas => "jefe_puas",
        Suceso::JefeSobrecalentado => "jefe_vapor",
        Suceso::TrasplantadoraDerribada => "jefe_derribado",
        Suceso::AchicadoraRota => "chorro_de_agua",
        Suceso::AchicadoraBombea => "achicadora",
        Suceso::MinasSembradas => "siembra_de_minas",
        Suceso::OjoApunta => "ojo",
        Suceso::TamborAlDescubierto => "tambor",
        Suceso::TamborFrenado => "freno",
        _ => return None,
    })
}

fn de_la_drenadora(suceso: Suceso) -> Option<&'static str> {
    Some(match suceso {
        Suceso::DrenadoraLlega | Suceso::DrenadoraSeLevanta => "llamada_de_la_drenadora",
        Suceso::ChorroAPresion => "chorro_a_presion",
        Suceso::MangueraBarre => "barrido_de_manguera",
        Suceso::MangueraRota => "manguera_rota",
        Suceso::PisadaColosal => "pisada_colosal",
        Suceso::RodillaRota => "rodilla_rota",
        Suceso::DrenadoraSeDesploma => "freno",
        Suceso::DrenadoraCae => "jefe_derribado",
        Suceso::ValvulaAbierta => "jefe_vapor",
        Suceso::ValvulaTrabada => "valvula_trabada",
        Suceso::VisorRoto => "escudo_roto",
        Suceso::GrietaEnElDeposito => "crujido",
        Suceso::DepositoRevienta => "deposito_revienta",
        Suceso::OlaGigante => "ola_gigante",
        Suceso::DrenadoraVencida => "premio",
        _ => return None,
    })
}

fn de_los_avisos(suceso: Suceso) -> Option<&'static str> {
    Some(match suceso {
        Suceso::JefeAparece | Suceso::AvisoAnexoTres => "alarma",
        Suceso::CosechadoraLlega | Suceso::BocaAbierta => "bocina",
        Suceso::ArenaAbierta => "apertura",
        Suceso::PerimetroAvisa => "perimetro",
        Suceso::ArenaDespejada => "despejado",
        Suceso::MateoPideAyuda => "auxilio",
        Suceso::MateoSalvado | Suceso::TerrazasLimpias => "premio",
        Suceso::MateoSeRetira => "retirada",
        Suceso::Teletipo => "teletipo",
        Suceso::Llave => "llave",
        _ => return None,
    })
}

#[cfg(test)]
mod pruebas {
    use super::{CON_ECO_EN_EL_INTERIOR, EFECTOS, efecto_de, efecto_del_interior};
    use crate::juego::sucesos::Suceso;
    use crate::motor::ruta_de_sonido;

    #[test]
    fn todos_los_archivos_de_sonido_vienen_con_el_juego() {
        let secos = EFECTOS.iter().map(|nombre| format!("{nombre}.ogg"));
        let con_eco = CON_ECO_EN_EL_INTERIOR
            .iter()
            .map(|nombre| format!("{nombre}_eco.ogg"));
        for archivo in secos.chain(con_eco) {
            assert!(ruta_de_sonido(&archivo).exists(), "{archivo}");
        }
    }

    #[test]
    fn el_catalogo_va_en_orden_y_contiene_lo_que_se_pide() {
        assert!(EFECTOS.is_sorted());
        for nombre in CON_ECO_EN_EL_INTERIOR {
            assert!(EFECTOS.contains(&nombre));
        }
        for suceso in [
            Suceso::Disparo,
            Suceso::Cosecha(3),
            Suceso::JefeSobrecalentado,
            Suceso::MateoSeRetira,
            Suceso::NaveHundida,
            Suceso::DisparoDeBala,
            Suceso::TruenoEstalla,
            Suceso::DronesVuelven,
            Suceso::EsclusaAbierta,
            Suceso::AchicadoraBombea,
        ] {
            assert!(efecto_de(suceso).is_some_and(|nombre| EFECTOS.contains(&nombre)));
        }
        assert_eq!(efecto_del_interior(Suceso::ChatarraAvisa), Some("crujido"));
        assert_eq!(efecto_de(Suceso::RoceHeroico), None);
    }
}
