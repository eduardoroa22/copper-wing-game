use crate::motor::{Entrada, Tecla};

const VENTANA_ENTRE_TOQUES: f32 = 0.28;
const VENTANA_DEL_SACACORCHOS: f32 = 0.25;
const DURACION_MAXIMA_DEL_TOQUE: f32 = 0.22;
const TECLAS: [(Tecla, Toque); 4] = [
    (Tecla::ArrowLeft, Toque::Izquierda),
    (Tecla::ArrowRight, Toque::Derecha),
    (Tecla::ArrowUp, Toque::Arriba),
    (Tecla::ArrowDown, Toque::Abajo),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toque {
    Izquierda,
    Derecha,
    Arriba,
    Abajo,
}

#[derive(Default)]
struct Rastro {
    pulsada: bool,
    tiempo_pulsada: f32,
    desde_el_ultimo_toque: Option<f32>,
    cerro_un_doble: bool,
}

#[derive(Default)]
pub struct DobleToque {
    rastros: [Rastro; 4],
}

impl DobleToque {
    pub fn actualizar(&mut self, entrada: &Entrada, delta: f32) -> Option<Toque> {
        let mut detectado = None;
        for ((tecla, toque), rastro) in TECLAS.iter().zip(self.rastros.iter_mut()) {
            let pulsada = entrada.esta_pulsada(*tecla);
            if rastro.avanzar(pulsada, entrada.fue_pulsada(*tecla), delta) {
                detectado = Some(*toque);
            }
        }
        detectado
    }
}

impl Rastro {
    fn avanzar(&mut self, pulsada: bool, recien_pulsada: bool, delta: f32) -> bool {
        self.desde_el_ultimo_toque = self
            .desde_el_ultimo_toque
            .map(|tiempo| tiempo + delta)
            .filter(|tiempo| *tiempo <= VENTANA_ENTRE_TOQUES);
        if recien_pulsada {
            let es_doble = self.desde_el_ultimo_toque.take().is_some();
            self.pulsada = true;
            self.tiempo_pulsada = 0.0;
            self.cerro_un_doble = es_doble;
            return es_doble;
        }
        if pulsada {
            self.tiempo_pulsada += delta;
        } else if self.pulsada {
            self.pulsada = false;
            let fue_corto = self.tiempo_pulsada <= DURACION_MAXIMA_DEL_TOQUE;
            if fue_corto && !self.cerro_un_doble {
                self.desde_el_ultimo_toque = Some(0.0);
            }
        }
        false
    }
}

#[derive(Default)]
pub struct ToqueDeDerrape {
    sentido: f32,
    restante: f32,
}

impl ToqueDeDerrape {
    pub fn actualizar(&mut self, delta: f32) {
        self.restante = (self.restante - delta).max(0.0);
    }

    pub fn empezar(&mut self, sentido: f32) {
        self.sentido = sentido;
        self.restante = VENTANA_DEL_SACACORCHOS;
    }

    pub fn encadena(&mut self, sentido: f32) -> bool {
        let encadena = self.restante > 0.0 && self.sentido == sentido;
        if encadena {
            self.restante = 0.0;
        }
        encadena
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DobleToque, Toque, ToqueDeDerrape};
    use crate::motor::{Entrada, Tecla};

    const CUADRO: f32 = 1.0 / 60.0;

    struct Teclado {
        entrada: Entrada,
        detector: DobleToque,
        vistos: Vec<Toque>,
    }

    impl Teclado {
        fn nuevo() -> Self {
            Self {
                entrada: Entrada::default(),
                detector: DobleToque::default(),
                vistos: Vec::new(),
            }
        }

        fn esperar(&mut self, segundos: f32) {
            for _ in 0..(segundos / CUADRO).round() as u32 {
                self.vistos
                    .extend(self.detector.actualizar(&self.entrada, CUADRO));
                self.entrada.cerrar_cuadro();
            }
        }

        fn tocar(&mut self, tecla: Tecla, segundos: f32) {
            self.entrada.pulsar(tecla);
            self.esperar(segundos);
            self.entrada.soltar(tecla);
        }
    }

    #[test]
    fn el_segundo_toque_del_mismo_lado_encadena_una_sola_vez() {
        let mut toque = ToqueDeDerrape::default();
        assert!(!toque.encadena(1.0));
        toque.empezar(1.0);
        toque.actualizar(0.1);
        assert!(!toque.encadena(-1.0));
        assert!(toque.encadena(1.0));
        assert!(!toque.encadena(1.0));
        toque.empezar(1.0);
        toque.actualizar(0.3);
        assert!(!toque.encadena(1.0));
    }

    #[test]
    fn dos_toques_cortos_y_seguidos_hacen_una_maniobra() {
        let mut teclado = Teclado::nuevo();
        teclado.tocar(Tecla::ArrowRight, 0.1);
        teclado.esperar(0.1);
        teclado.tocar(Tecla::ArrowRight, 0.1);
        teclado.esperar(0.5);
        assert_eq!(teclado.vistos, vec![Toque::Derecha]);
    }

    #[test]
    fn mantener_la_flecha_o_tocar_despacio_no_hace_nada() {
        let mut teclado = Teclado::nuevo();
        teclado.tocar(Tecla::ArrowUp, 0.6);
        teclado.esperar(0.1);
        teclado.tocar(Tecla::ArrowUp, 0.6);
        teclado.esperar(0.1);
        teclado.tocar(Tecla::ArrowDown, 0.1);
        teclado.esperar(0.5);
        teclado.tocar(Tecla::ArrowDown, 0.1);
        teclado.esperar(0.5);
        teclado.tocar(Tecla::ArrowLeft, 0.1);
        teclado.esperar(0.1);
        teclado.tocar(Tecla::ArrowRight, 0.1);
        assert!(teclado.vistos.is_empty());
    }

    #[test]
    fn tres_toques_seguidos_solo_cuentan_una_vez() {
        let mut teclado = Teclado::nuevo();
        for _ in 0..3 {
            teclado.tocar(Tecla::ArrowLeft, 0.08);
            teclado.esperar(0.08);
        }
        assert_eq!(teclado.vistos, vec![Toque::Izquierda]);
    }
}
