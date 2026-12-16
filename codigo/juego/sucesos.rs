#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Suceso {
    Disparo,
    Sobrecalentamiento,
    ImpactoEnSilo,
    SiloRoto,
    SegadorDerribado,
    GolpeALaNave,
    NaveDerribada,
    JefeAparece,
    JefeEmbiste,
    ImpactoEnJefe,
    JefeDerribado,
    CosechadoraLlega,
    CascoBlindado,
    PuntoDebilRoto,
    CosechadoraVencida,
    Derrape,
    BombaLanzada,
    BombaFlorece,
    BidonRecogido,
    SemillaRecogida,
    EspantapajarosDerribado,
    FumigadorDerribado,
    ImpactoEnEnemigo,
    FumigadorAvisa,
    FumigadorEscapa,
    BancoDeNiebla,
    FumigadorDerribadoATiempo,
    AnilloRefresca,
    Teletipo,
    Llave,
    BocaAbierta,
    IncursionIniciada,
    CamaraDeCarga,
    AvisoAnexoTres,
    CompuertaDeFuga,
    RoceHeroico,
    EngranajeAtascado,
    ReguladorRoto,
    ChatarraAvisa,
    SalidaAlCielo,
    AtaqueDesdeAtras,
    TolvaLlega,
    EmpacadoraLlega,
    DesgranadoraDerribada,
    EmpacadoraDerribada,
    EscotillaRota,
    TolvaDerribada,
    TolvaEstrellada,
    PacaDeshecha,
    CargaIniciada,
    BlancoFijado,
    TiroCargado,
    EstallidoCargado,
    Cosecha(u32),
    GranCosecha,
    Sacacorchos,
    TiroDesviado,
    VueltaEnU,
    ArenaAbierta,
    PerimetroAvisa,
    ArenaDespejada,
    ArenaCerrada,
    JefeAcelera,
    JefePreparaPuas,
    JefeLanzaPuas,
    JefeSobrecalentado,
    OjoApunta,
    TiroEnTierra,
    EscudoRoto,
    DesgranadoraALaCola,
    DesgranadoraPasadaDeLargo,
    MinasALaVista,
    MinaEncendida,
    MinaEstalla,
    TerrazasLimpias,
    MateoPideAyuda,
    MateoSalvado,
    MateoSeRetira,
    MateoSeDespide,
    TiroDoble,
    TamborAlDescubierto,
    TamborFrenado,
    AguaRozada,
    AguaGolpeada,
    AguaEmbestida,
    TiroEnElAgua,
    NaveHundida,
    DisparoDeBala,
    DisparoDeRemache,
    PulsoDelRayo,
    DisparoDeDron,
    MisilLanzado,
    MisilEstalla,
    ChasquidoEstalla,
    TruenoEstalla,
    DronesFuera,
    DronesVuelven,
    MateoGuia,
    PasaElBagre,
    TrasplantadoraLlega,
    TrasplantadoraDerribada,
    AchicadoraLlega,
    AchicadoraRota,
    EsclusaAbierta,
    HileraDorada,
    MinasSembradas,
    AchicadoraBombea,
    DrenadoraLlega,
    ChorroAPresion,
    MangueraBarre,
    MangueraRota,
    DrenadoraSeLevanta,
    PisadaColosal,
    RodillaRota,
    DrenadoraSeDesploma,
    DrenadoraCae,
    ValvulaAbierta,
    ValvulaTrabada,
    VisorRoto,
    GrietaEnElDeposito,
    DepositoRevienta,
    OlaGigante,
    DrenadoraVencida,
}

impl Suceso {
    pub fn es_disparo(&self) -> bool {
        matches!(
            self,
            Suceso::Disparo
                | Suceso::DisparoDeBala
                | Suceso::DisparoDeRemache
                | Suceso::PulsoDelRayo
        )
    }

    pub fn termina_un_intento(&self) -> bool {
        matches!(
            self,
            Suceso::NaveDerribada | Suceso::CosechadoraVencida | Suceso::DrenadoraVencida
        )
    }

    pub fn es_derribo(&self) -> bool {
        matches!(
            self,
            Suceso::SegadorDerribado
                | Suceso::EspantapajarosDerribado
                | Suceso::FumigadorDerribado
                | Suceso::FumigadorDerribadoATiempo
                | Suceso::DesgranadoraDerribada
                | Suceso::EmpacadoraDerribada
                | Suceso::TolvaDerribada
                | Suceso::JefeDerribado
                | Suceso::ReguladorRoto
                | Suceso::TrasplantadoraDerribada
                | Suceso::AchicadoraRota
                | Suceso::MangueraRota
                | Suceso::RodillaRota
                | Suceso::VisorRoto
        )
    }
}
