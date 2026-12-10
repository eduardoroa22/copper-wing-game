use std::error::Error;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

use super::Juego;
use super::sesion::Sesion;
use crate::utilidades::Resultado;

struct Aplicacion<J: Juego> {
    titulo: &'static str,
    sesion: Option<Sesion<J>>,
    fallo: Option<Box<dyn Error>>,
}

pub fn ejecutar<J: Juego>(titulo: &'static str) -> Resultado<()> {
    let bucle = EventLoop::new()?;
    bucle.set_control_flow(ControlFlow::Poll);
    let mut aplicacion = Aplicacion::<J> {
        titulo,
        sesion: None,
        fallo: None,
    };
    bucle.run_app(&mut aplicacion)?;
    match aplicacion.fallo {
        Some(fallo) => Err(fallo),
        None => Ok(()),
    }
}

impl<J: Juego> ApplicationHandler for Aplicacion<J> {
    fn resumed(&mut self, bucle: &ActiveEventLoop) {
        if self.sesion.is_some() {
            return;
        }
        match Sesion::crear(bucle, self.titulo) {
            Ok(sesion) => self.sesion = Some(sesion),
            Err(fallo) => {
                self.fallo = Some(fallo);
                bucle.exit();
            }
        }
    }

    fn window_event(&mut self, bucle: &ActiveEventLoop, _ventana: WindowId, evento: WindowEvent) {
        if let Some(sesion) = &mut self.sesion {
            sesion.atender(bucle, evento);
        }
    }

    fn about_to_wait(&mut self, _bucle: &ActiveEventLoop) {
        if let Some(sesion) = &self.sesion {
            sesion.pedir_cuadro();
        }
    }
}
