const DISPAROS_POR_SEGUNDO: f32 = 8.0;
const CALOR_POR_DISPARO: f32 = 0.075;
const ENFRIAMIENTO_POR_SEGUNDO: f32 = 0.3;
const CALOR_DE_RECUPERACION: f32 = 0.35;
const ENFRIAMIENTO_DEL_RIEGO: f32 = 0.30;
const TEMPLADO_POR_SEGUNDO: f32 = 0.25;
pub const CALOR_DE_LA_CARGA: f32 = 0.35;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cadencia {
    pub por_segundo: f32,
    pub calor: f32,
}

impl Default for Cadencia {
    fn default() -> Self {
        Self {
            por_segundo: DISPAROS_POR_SEGUNDO,
            calor: CALOR_POR_DISPARO,
        }
    }
}

pub struct Canion {
    cadencia: Cadencia,
    calor: f32,
    esta_sobrecalentado: bool,
    espera: f32,
    lado: f32,
    factor_de_enfriamiento: f32,
    calor_minimo: f32,
}

impl Default for Canion {
    fn default() -> Self {
        Self {
            cadencia: Cadencia::default(),
            calor: 0.0,
            esta_sobrecalentado: false,
            espera: 0.0,
            lado: 1.0,
            factor_de_enfriamiento: 1.0,
            calor_minimo: 0.0,
        }
    }
}

impl Canion {
    pub fn con(cadencia: Cadencia) -> Self {
        Self {
            cadencia,
            ..Self::default()
        }
    }

    pub fn actualizar(&mut self, gatillo: bool, delta: f32) -> Option<f32> {
        self.espera = (self.espera - delta).max(0.0);
        self.calor = if self.calor < self.calor_minimo {
            (self.calor + TEMPLADO_POR_SEGUNDO * delta).min(self.calor_minimo)
        } else {
            let enfriamiento = ENFRIAMIENTO_POR_SEGUNDO * self.factor_de_enfriamiento * delta;
            (self.calor - enfriamiento).max(self.calor_minimo)
        };
        if self.calor <= CALOR_DE_RECUPERACION {
            self.esta_sobrecalentado = false;
        }
        if !gatillo || self.esta_sobrecalentado || self.espera > 0.0 {
            return None;
        }
        self.espera = 1.0 / self.cadencia.por_segundo;
        self.calor = (self.calor + self.cadencia.calor).min(1.0);
        self.esta_sobrecalentado = self.calor >= 1.0;
        self.lado = -self.lado;
        Some(self.lado)
    }

    pub fn fijar_ambiente_termico(&mut self, factor_de_enfriamiento: f32, calor_minimo: f32) {
        self.factor_de_enfriamiento = factor_de_enfriamiento;
        self.calor_minimo = calor_minimo;
    }

    pub fn enfriar(&mut self) {
        self.calor = 0.0;
        self.esta_sobrecalentado = false;
    }

    pub fn refrescar(&mut self) {
        self.calor = (self.calor - ENFRIAMIENTO_DEL_RIEGO).max(0.0);
        if self.calor < CALOR_DE_RECUPERACION {
            self.esta_sobrecalentado = false;
        }
    }

    pub fn admite_carga(&self) -> bool {
        !self.esta_sobrecalentado && self.calor + CALOR_DE_LA_CARGA <= 1.0
    }

    pub fn calentar_por_la_carga(&mut self) {
        self.calor = (self.calor + CALOR_DE_LA_CARGA).min(1.0);
    }

    pub fn calor(&self) -> f32 {
        self.calor
    }

    pub fn esta_sobrecalentado(&self) -> bool {
        self.esta_sobrecalentado
    }
}

#[cfg(test)]
mod pruebas {
    use super::Canion;

    const CUADRO: f32 = 1.0 / 60.0;

    #[test]
    fn la_carga_solo_cabe_si_queda_un_treinta_y_cinco_por_ciento_de_calor() {
        let mut canion = Canion::default();
        assert!(canion.admite_carga());
        canion.calentar_por_la_carga();
        canion.calentar_por_la_carga();
        assert!((canion.calor() - 0.7).abs() < 1e-4);
        assert!(!canion.admite_carga());
    }

    #[test]
    fn sin_gatillo_no_dispara() {
        let mut canion = Canion::default();
        assert!(canion.actualizar(false, CUADRO).is_none());
    }

    #[test]
    fn alterna_los_lados() {
        let mut canion = Canion::default();
        let primero = canion.actualizar(true, 1.0);
        let segundo = canion.actualizar(true, 1.0);
        assert_eq!(primero.map(|lado| -lado), segundo);
    }

    #[test]
    fn disparar_sin_parar_lo_sobrecalienta_y_luego_se_recupera() {
        let mut canion = Canion::default();
        let mut disparos = 0;
        for _ in 0..600 {
            if canion.actualizar(true, CUADRO).is_some() {
                disparos += 1;
            }
            if canion.esta_sobrecalentado() {
                break;
            }
        }
        assert!(canion.esta_sobrecalentado());
        assert!(disparos > 10);
        assert!(canion.actualizar(true, CUADRO).is_none());
        for _ in 0..300 {
            canion.actualizar(false, CUADRO);
        }
        assert!(!canion.esta_sobrecalentado());
        assert!(canion.actualizar(true, CUADRO).is_some());
    }

    #[test]
    fn el_riego_enfria_un_treinta_por_ciento_y_puede_rescatar_del_sobrecalentamiento() {
        let mut canion = Canion::default();
        while !canion.esta_sobrecalentado() {
            canion.actualizar(true, CUADRO);
        }
        canion.refrescar();
        assert!((canion.calor() - 0.70).abs() < 0.03);
        assert!(canion.esta_sobrecalentado());
        canion.refrescar();
        assert!(canion.esta_sobrecalentado());
        canion.refrescar();
        assert!(!canion.esta_sobrecalentado());
        canion.refrescar();
        assert_eq!(canion.calor(), 0.0);
    }
}
