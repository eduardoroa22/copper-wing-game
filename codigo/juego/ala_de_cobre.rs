mod pausa;

use glam::Vec2;

use super::cinematica::Cinematica;
use super::hangar::{Hangar, Salida, empieza_en_el_hangar, hangar_de_depuracion};
use super::lunas::{Destino, Luna, Mapa, inicio_en_el_mapa};
use super::opciones::{Cambio, Opciones};
use super::partida::Partida;
use super::portada::{Eleccion, Portada};
use super::sonidos::TEMA_DE_VUELO;
use super::sucesos::Suceso;
use crate::motor::{Almacen, Altavoz, Calidad, Entrada, Escena, Estado, Juego, Panel, Tecla};
use crate::utilidades::Resultado;

const TECLA_PARA_SALIR: Tecla = Tecla::Escape;
const TECLA_DE_PAUSA: Tecla = Tecla::Pause;
const VELO_DE_OPCIONES: [f32; 4] = [0.01, 0.02, 0.04, 0.5];
const PANEL_DE_OPCIONES: Panel = Panel {
    centro: Vec2::new(0.0, -0.13),
    medio_tamanio: Vec2::new(0.78, 0.58),
    resaltado: None,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Momento {
    Portada,
    Hangar,
    Cinematica,
    Mapa,
    Partida,
    Pausa,
    Opciones,
}

pub struct AlaDeCobre {
    momento: Momento,
    portada: Portada,
    hangar: Hangar,
    cinematica: Cinematica,
    mapa: Mapa,
    partida: Partida,
    opciones: Opciones,
    pendientes: Vec<Estado>,
}

impl AlaDeCobre {
    fn actualizar_portada(&mut self, entrada: &Entrada, delta: f32) -> Estado {
        self.portada.actualizar(delta);
        match self.portada.elegir(entrada) {
            Some(Eleccion::Salir) => return Estado::Termina,
            Some(Eleccion::Opciones) => self.momento = Momento::Opciones,
            Some(Eleccion::Hangar) => self.momento = Momento::Hangar,
            Some(Eleccion::Jugar) if self.partida.cuaderno().esta_completada(Luna::Verdeluz) => {
                self.abrir_el_mapa();
            }
            Some(Eleccion::Jugar) => self.contar_la_historia(),
            None => {}
        }
        Estado::Sigue
    }

    fn actualizar_el_hangar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) {
        let granero = self.partida.granero_mut();
        match self.hangar.actualizar(entrada, granero, delta) {
            Some(Salida::Elegir(aeronave)) => {
                self.partida.equipar(aeronave);
                self.hangar.guardar();
                self.momento = Momento::Portada;
            }
            Some(Salida::Comprada) => {
                granero.guardar();
                self.partida
                    .sonidos()
                    .anunciar(&[Suceso::BidonRecogido], altavoz);
            }
            Some(Salida::Volver) => {
                self.hangar = Hangar::cargar(granero);
                self.momento = Momento::Portada;
            }
            None => {}
        }
    }

    fn tema(&self) -> &'static str {
        match self.momento {
            Momento::Partida | Momento::Pausa => self.partida.tema(),
            _ => TEMA_DE_VUELO,
        }
    }

    fn mejor_puntaje(&self) -> u32 {
        self.partida.cuaderno().marca(Luna::Verdeluz).puntaje
    }

    fn contar_la_historia(&mut self) {
        self.cinematica.reiniciar();
        self.momento = Momento::Cinematica;
    }

    fn abrir_el_mapa(&mut self) {
        self.mapa.abrir(self.partida.tomar_la_luna_recien_abierta());
        self.momento = Momento::Mapa;
    }

    fn actualizar_el_mapa(&mut self, entrada: &Entrada, delta: f32) {
        match self
            .mapa
            .actualizar(entrada, self.partida.cuaderno(), delta)
        {
            Some(Destino::Portada) => self.momento = Momento::Portada,
            Some(Destino::Volar(luna)) => {
                self.partida.viajar_a(luna);
                self.momento = Momento::Partida;
            }
            Some(Destino::Historia(luna)) => {
                self.partida.viajar_a(luna);
                self.contar_la_historia();
            }
            None => {}
        }
    }

    fn actualizar_opciones(
        &mut self,
        entrada: &Entrada,
        altavoz: &mut Altavoz,
        delta: f32,
    ) -> Estado {
        self.portada.actualizar(delta);
        match self.opciones.actualizar(entrada) {
            Cambio::Volumenes => {
                altavoz.fijar_niveles(
                    self.opciones.nivel_de_musica(),
                    self.opciones.nivel_de_efectos(),
                );
            }
            Cambio::PantallaCompleta(activa) => return Estado::PantallaCompleta(activa),
            Cambio::Calidad(preferencia) => return Estado::Calidad(preferencia),
            Cambio::EfectosDeVelocidad(activos) => self.partida.fijar_efectos_de_velocidad(activos),
            Cambio::Sensibilidad => self
                .partida
                .fijar_sensibilidad(self.opciones.factor_de_sensibilidad()),
            Cambio::DisparoContinuo(activo) => self.partida.fijar_disparo_continuo(activo),
            Cambio::Volver => {
                self.opciones.guardar();
                self.momento = Momento::Portada;
            }
            Cambio::Nada => {}
        }
        Estado::Sigue
    }

    fn actualizar_cinematica(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) {
        if entrada.fue_pulsada(TECLA_PARA_SALIR) {
            self.momento = Momento::Portada;
            return;
        }
        let pistas = self.cinematica.actualizar(entrada, delta);
        self.partida.sonidos().anunciar(&pistas, altavoz);
        if self.cinematica.termino() {
            self.momento = Momento::Partida;
        }
    }
}

impl Juego for AlaDeCobre {
    fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        let mut partida = Partida::crear(almacen)?;
        let cinematica = Cinematica::crear(almacen, partida.modelos())?;
        let opciones = Opciones::cargar();
        partida.fijar_efectos_de_velocidad(opciones.efectos_de_velocidad);
        partida.fijar_sensibilidad(opciones.factor_de_sensibilidad());
        partida.fijar_disparo_continuo(opciones.disparo_continuo);
        almacen
            .altavoz
            .fijar_niveles(opciones.nivel_de_musica(), opciones.nivel_de_efectos());
        let hangar = hangar_de_depuracion().unwrap_or_else(|| Hangar::cargar(partida.granero()));
        partida.equipar(hangar.elegida());
        let mut mapa = Mapa::nuevo();
        let en_el_mapa = inicio_en_el_mapa();
        if en_el_mapa {
            mapa.abrir(partida.tomar_la_luna_recien_abierta());
        }
        let mut pendientes = vec![Estado::Calidad(opciones.calidad)];
        if opciones.pantalla_completa {
            pendientes.push(Estado::PantallaCompleta(true));
        }
        Ok(Self {
            momento: if Partida::arranca_directo() {
                Momento::Partida
            } else if empieza_en_el_hangar() {
                Momento::Hangar
            } else if en_el_mapa {
                Momento::Mapa
            } else if Cinematica::arranca_directo() {
                Momento::Cinematica
            } else {
                Momento::Portada
            },
            portada: Portada::nueva(),
            hangar,
            cinematica,
            mapa,
            partida,
            opciones,
            pendientes,
        })
    }

    fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) -> Estado {
        if let Some(estado) = self.pendientes.pop() {
            return estado;
        }
        altavoz.sonar_tema(self.tema());
        match self.momento {
            Momento::Portada => return self.actualizar_portada(entrada, delta),
            Momento::Opciones => return self.actualizar_opciones(entrada, altavoz, delta),
            Momento::Cinematica => self.actualizar_cinematica(entrada, altavoz, delta),
            Momento::Mapa => self.actualizar_el_mapa(entrada, delta),
            Momento::Hangar => self.actualizar_el_hangar(entrada, altavoz, delta),
            Momento::Pausa => self.actualizar_pausa(entrada),
            Momento::Partida
                if entrada.fue_pulsada(TECLA_PARA_SALIR) || entrada.fue_pulsada(TECLA_DE_PAUSA) =>
            {
                self.momento = Momento::Pausa;
            }
            Momento::Partida if self.partida.pide_el_mapa(entrada) => {
                self.partida.volver_a_empezar();
                self.abrir_el_mapa();
            }
            Momento::Partida => self.partida.actualizar(entrada, altavoz, delta),
        }
        let (intensidad, cercania) = match self.momento {
            Momento::Partida => (
                self.partida.intensidad_del_motor(),
                self.partida.fuerza_del_roce(),
            ),
            _ => (None, 0.0),
        };
        self.partida
            .sonidos()
            .ajustar_el_roce_del_agua(altavoz, cercania);
        self.partida.sonidos().ajustar_motor(altavoz, intensidad);
        Estado::Sigue
    }

    fn componer(&self, escena: &mut Escena) {
        match self.momento {
            Momento::Portada => {
                let modelos = self.partida.modelos();
                self.portada
                    .componer(escena, &modelos, self.mejor_puntaje(), true);
            }
            Momento::Opciones => {
                let modelos = self.partida.modelos();
                self.portada
                    .componer(escena, &modelos, self.mejor_puntaje(), false);
                escena.interfaz.velo = VELO_DE_OPCIONES;
                escena.interfaz.panel = Some(PANEL_DE_OPCIONES);
                self.opciones.escribir(escena);
            }
            Momento::Cinematica => self.cinematica.componer(escena),
            Momento::Hangar => {
                let modelos = self.partida.modelos();
                self.hangar
                    .componer(escena, &modelos, self.partida.granero());
            }
            Momento::Mapa => {
                let modelos = self.partida.modelos();
                self.mapa
                    .componer(escena, &modelos, self.partida.cuaderno());
            }
            Momento::Partida => self.partida.componer(escena),
            Momento::Pausa => self.componer_pausa(escena),
        }
    }

    fn aplicar_calidad(&mut self, calidad: Calidad) {
        let presupuesto = calidad.presupuesto();
        self.opciones.calidad_en_uso = Some(calidad);
        self.portada.aplicar_presupuesto(presupuesto);
        self.partida.aplicar_presupuesto(presupuesto);
    }
}
