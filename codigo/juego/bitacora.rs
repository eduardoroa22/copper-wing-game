#[derive(Clone, Copy)]
pub enum Origen {
    Silo,
    Embestida,
    Tiro,
    ObstaculoInterior,
    Agua,
}

#[derive(Default, Clone, Copy)]
pub struct Bitacora {
    pub golpes_de_silo: u32,
    pub golpes_de_embestida: u32,
    pub golpes_de_tiro: u32,
    pub golpes_de_obstaculo: u32,
    pub golpes_de_agua: u32,
}

impl Bitacora {
    pub fn anotar(&mut self, origen: Origen) {
        let contador = match origen {
            Origen::Silo => &mut self.golpes_de_silo,
            Origen::Embestida => &mut self.golpes_de_embestida,
            Origen::Tiro => &mut self.golpes_de_tiro,
            Origen::ObstaculoInterior => &mut self.golpes_de_obstaculo,
            Origen::Agua => &mut self.golpes_de_agua,
        };
        *contador += 1;
    }
}
