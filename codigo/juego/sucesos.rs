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
}
