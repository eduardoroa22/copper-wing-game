#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Suceso {
    Disparo,
    Sobrecalentamiento,
    ImpactoEnSilo,
    SiloRoto,
    SegadorDerribado,
    GolpeALaNave,
    NaveDerribada,
}
