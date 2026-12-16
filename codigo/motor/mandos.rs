use gilrs::{Axis, Button, Event, EventType, Gilrs};

use super::{Entrada, Tecla};

pub struct Mandos {
    gilrs: Option<Gilrs>,
}

impl Mandos {
    pub fn abrir() -> Self {
        Self {
            gilrs: Gilrs::new().ok(),
        }
    }

    pub fn leer(&mut self, entrada: &mut Entrada) {
        let Some(gilrs) = &mut self.gilrs else {
            return;
        };
        while let Some(Event { event, .. }) = gilrs.next_event() {
            match event {
                EventType::ButtonPressed(boton, _) => {
                    teclas_de(boton)
                        .iter()
                        .for_each(|tecla| entrada.pulsar(*tecla));
                }
                EventType::ButtonReleased(boton, _) => {
                    teclas_de(boton)
                        .iter()
                        .for_each(|tecla| entrada.soltar(*tecla));
                }
                EventType::AxisChanged(Axis::LeftStickX, valor, _) => {
                    entrada.mover_palanca(Some(valor), None);
                }
                EventType::AxisChanged(Axis::LeftStickY, valor, _) => {
                    entrada.mover_palanca(None, Some(valor));
                }
                EventType::AxisChanged(Axis::RightStickX, valor, _) => {
                    entrada.mover_palanca_de_la_mira(Some(valor), None);
                }
                EventType::AxisChanged(Axis::RightStickY, valor, _) => {
                    entrada.mover_palanca_de_la_mira(None, Some(valor));
                }
                EventType::Disconnected => entrada.soltar_todo(),
                _ => {}
            }
        }
    }
}

pub fn teclas_de(boton: Button) -> &'static [Tecla] {
    match boton {
        Button::South => &[Tecla::Space, Tecla::Enter],
        Button::East => &[Tecla::KeyF],
        Button::North => &[Tecla::KeyC],
        Button::West => &[Tecla::KeyR],
        Button::LeftTrigger => &[Tecla::KeyQ],
        Button::RightTrigger => &[Tecla::KeyE],
        Button::LeftTrigger2 | Button::RightTrigger2 => &[Tecla::ShiftLeft],
        Button::RightThumb => &[Tecla::KeyV],
        Button::LeftThumb => &[Tecla::KeyG],
        Button::Start => &[Tecla::Pause],
        Button::Select => &[Tecla::Escape],
        Button::DPadUp => &[Tecla::ArrowUp],
        Button::DPadDown => &[Tecla::ArrowDown],
        Button::DPadLeft => &[Tecla::ArrowLeft],
        Button::DPadRight => &[Tecla::ArrowRight],
        _ => &[],
    }
}

#[cfg(test)]
mod pruebas {
    use super::teclas_de;
    use crate::motor::{Entrada, Tecla};
    use gilrs::Button;

    #[test]
    fn el_boton_principal_dispara_y_acepta() {
        assert_eq!(teclas_de(Button::South), &[Tecla::Space, Tecla::Enter]);
        assert_eq!(teclas_de(Button::Start), &[Tecla::Pause]);
        assert!(teclas_de(Button::Mode).is_empty());
    }

    #[test]
    fn la_palanca_se_suma_al_teclado_sin_pasar_de_uno() {
        let mut entrada = Entrada::default();
        entrada.mover_palanca(Some(0.1), Some(0.05));
        assert_eq!(entrada.direccion().length(), 0.0);
        entrada.mover_palanca(Some(0.6), None);
        assert!((entrada.direccion().x - 0.6).abs() < 1e-6);
        entrada.pulsar(Tecla::KeyD);
        entrada.mover_palanca(None, Some(0.8));
        assert!(entrada.direccion().length() <= 1.0 + 1e-6);
    }

    #[test]
    fn la_palanca_derecha_desvia_la_mira_sin_mover_la_nave() {
        let mut entrada = Entrada::default();
        entrada.mover_palanca_de_la_mira(Some(0.1), Some(0.7));
        assert_eq!(entrada.direccion().length(), 0.0);
        assert!((entrada.desvio_de_la_mira().y - 0.7).abs() < 1e-6);
        assert_eq!(entrada.desvio_de_la_mira().x, 0.0);
        entrada.soltar_todo();
        assert_eq!(entrada.desvio_de_la_mira().length(), 0.0);
    }
}
