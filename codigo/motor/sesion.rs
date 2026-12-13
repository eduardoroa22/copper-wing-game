use std::sync::Arc;

use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Fullscreen, Icon, Window};

use super::altavoz::Altavoz;
use super::carga_de_ilustraciones::cargar_imagen;
use super::lienzo::Lienzo;
use super::mandos::Mandos;
use super::pintor::{Almacen, Pintor};
use super::recursos::ruta_de_icono;
use super::reloj::Reloj;
use super::{Calidad, Entrada, Escena, Estado, Juego, Tecla};
use crate::utilidades::Resultado;

const ANCHO_INICIAL: u32 = 1280;
const ALTO_INICIAL: u32 = 720;
const ICONO_DE_LA_VENTANA: &str = "ventana.png";
const LADO_DEL_ICONO: u32 = 256;
const VARIABLE_SIN_FOCO: &str = "COPPER_WING_SIN_FOCO";

pub struct Sesion<J: Juego> {
    ventana: Arc<Window>,
    lienzo: Lienzo,
    pintor: Pintor,
    altavoz: Altavoz,
    juego: J,
    escena: Escena,
    entrada: Entrada,
    mandos: Mandos,
    reloj: Reloj,
}

impl<J: Juego> Sesion<J> {
    pub fn crear(bucle: &ActiveEventLoop, titulo: &str) -> Resultado<Self> {
        let atributos = Window::default_attributes()
            .with_title(titulo)
            .with_window_icon(cargar_icono())
            .with_active(std::env::var_os(VARIABLE_SIN_FOCO).is_none())
            .with_inner_size(LogicalSize::new(ANCHO_INICIAL, ALTO_INICIAL));
        let ventana = Arc::new(bucle.create_window(atributos)?);
        let lienzo = Lienzo::crear(ventana.clone())?;
        let mut pintor = Pintor::crear(&lienzo);
        let mut altavoz = Altavoz::abrir();
        let mut juego = J::crear(&mut Almacen {
            lienzo: &lienzo,
            pintor: &mut pintor,
            altavoz: &mut altavoz,
        })?;
        juego.aplicar_calidad(lienzo.calidad());
        Ok(Self {
            ventana,
            lienzo,
            pintor,
            altavoz,
            juego,
            escena: Escena::default(),
            entrada: Entrada::default(),
            mandos: Mandos::abrir(),
            reloj: Reloj::nuevo(),
        })
    }

    pub fn atender(&mut self, bucle: &ActiveEventLoop, evento: WindowEvent) {
        match evento {
            WindowEvent::CloseRequested => bucle.exit(),
            WindowEvent::Resized(tamanio) => {
                self.lienzo.redimensionar(tamanio.width, tamanio.height);
            }
            WindowEvent::Focused(false) => self.entrada.soltar_todo(),
            WindowEvent::KeyboardInput { event, .. } => self.entrada.registrar(&event),
            WindowEvent::RedrawRequested => self.avanzar_cuadro(bucle),
            _ => {}
        }
    }

    pub fn pedir_cuadro(&self) {
        self.ventana.request_redraw();
    }

    fn avanzar_cuadro(&mut self, bucle: &ActiveEventLoop) {
        if self.entrada.fue_pulsada(Tecla::F11) {
            self.alternar_pantalla_completa();
        }
        self.mandos.leer(&mut self.entrada);
        let delta = self.reloj.marcar_cuadro();
        let estado = self
            .juego
            .actualizar(&self.entrada, &mut self.altavoz, delta);
        match estado {
            Estado::Termina => bucle.exit(),
            Estado::PantallaCompleta(activa) => self.fijar_pantalla_completa(activa),
            Estado::Calidad(preferencia) => self.fijar_calidad(preferencia),
            Estado::Sigue => {}
        }
        self.entrada.cerrar_cuadro();
        self.escena.vaciar();
        self.juego.componer(&mut self.escena);
        self.pintor.dibujar(&mut self.lienzo, &self.escena);
    }

    fn fijar_calidad(&mut self, preferencia: Option<Calidad>) {
        let antes = (self.lienzo.calidad(), self.lienzo.muestras());
        let calidad = self.lienzo.fijar_calidad(preferencia);
        if self.lienzo.muestras() != antes.1 {
            self.pintor.rehacer_tuberias(&self.lienzo);
        }
        if calidad != antes.0 {
            self.pintor.ajustar_ilustraciones(&self.lienzo);
            self.juego.aplicar_calidad(calidad);
        }
    }

    fn alternar_pantalla_completa(&self) {
        self.fijar_pantalla_completa(self.ventana.fullscreen().is_none());
    }

    fn fijar_pantalla_completa(&self, activa: bool) {
        self.ventana
            .set_fullscreen(activa.then_some(Fullscreen::Borderless(None)));
    }
}

fn cargar_icono() -> Option<Icon> {
    let imagen = cargar_imagen(&ruta_de_icono(ICONO_DE_LA_VENTANA), LADO_DEL_ICONO)?.imagen;
    Icon::from_rgba(imagen.pixeles, imagen.ancho, imagen.alto).ok()
}
