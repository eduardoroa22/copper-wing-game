#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Agua {
    pub nivel: f32,
    pub tiempo: f32,
    pub avance: f32,
}

impl Agua {
    pub fn datos(self) -> [f32; 4] {
        [self.nivel, self.tiempo, self.avance, 1.0]
    }
}
