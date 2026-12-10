use glam::{Mat4, Quat, Vec3};

use super::proyectiles::Impacto;
use crate::utilidades::{Azar, punto_mas_cercano_del_segmento};

const CANTIDAD_DE_SILOS: usize = 110;
const LARGO_DEL_CAMPO: f32 = 460.0;
const LIMITE_TRASERO: f32 = 20.0;
const ZONA_DESPEJADA_AL_INICIO: f32 = 140.0;
const DISTANCIA_LATERAL_MAXIMA: f32 = 85.0;
const ALTURA_MAXIMA: f32 = 50.0;
const TAMANIO_MINIMO: f32 = 5.0;
const TAMANIO_MAXIMO: f32 = 16.0;
const GIRO_MAXIMO: f32 = 0.35;
const INCLINACION_MAXIMA: f32 = 0.6;
const RADIO_RELATIVO: f32 = 0.23;
const VELOCIDAD_DE_EMPUJON: f32 = 22.0;
const GIRO_DE_EMPUJON: f32 = 5.0;
const DISPAROS_QUE_AGUANTA: u32 = 3;
const SEMILLA: u32 = 2026;

struct Silo {
    posicion: Vec3,
    tamanio: f32,
    giro: f32,
    velocidad_de_giro: f32,
    inclinacion: f32,
    empujon: Vec3,
    fue_golpeado: bool,
    aguante: u32,
}

pub struct CampoDeSilos {
    silos: Vec<Silo>,
    azar: Azar,
}

impl CampoDeSilos {
    pub fn nuevo() -> Self {
        let mut azar = Azar::nuevo(SEMILLA);
        let silos = (0..CANTIDAD_DE_SILOS)
            .map(|_| Silo::en_el_campo(&mut azar))
            .collect();
        Self { silos, azar }
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        let cantidad = (CANTIDAD_DE_SILOS as f32 * densidad.clamp(0.0, 1.0)).round() as usize;
        self.silos.truncate(cantidad);
        while self.silos.len() < cantidad {
            self.silos.push(Silo::en_el_campo(&mut self.azar));
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        for silo in &mut self.silos {
            silo.posicion += (Vec3::Z * velocidad_de_avance + silo.empujon) * delta;
            silo.giro += silo.velocidad_de_giro * delta;
            if silo.posicion.z > LIMITE_TRASERO {
                let profundidad = silo.posicion.z - LARGO_DEL_CAMPO;
                *silo = Silo::al_azar(&mut self.azar, profundidad);
            }
        }
    }

    pub fn chocar_con(&mut self, punto: Vec3, radio: f32) -> Option<Vec3> {
        let silo = self
            .silos
            .iter_mut()
            .find(|silo| !silo.fue_golpeado && silo.toca(punto, radio))?;
        let alejamiento = punto - silo.punto_mas_cercano(punto);
        silo.salir_despedido(-alejamiento);
        Some(alejamiento)
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Impacto> {
        let silo = self.silos.iter_mut().find(|silo| silo.toca(punto, radio))?;
        silo.aguante = silo.aguante.saturating_sub(1);
        let fue_destruido = silo.aguante == 0;
        let lugar = if fue_destruido { silo.posicion } else { punto };
        if fue_destruido {
            *silo = Silo::al_azar(&mut self.azar, LIMITE_TRASERO - LARGO_DEL_CAMPO);
        }
        Some(Impacto {
            lugar,
            fue_destruido,
        })
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.silos.iter().map(Silo::transformacion)
    }
}

impl Silo {
    fn en_el_campo(azar: &mut Azar) -> Self {
        let profundidad = -ZONA_DESPEJADA_AL_INICIO - azar.entre(0.0, LARGO_DEL_CAMPO);
        Self::al_azar(azar, profundidad)
    }

    fn al_azar(azar: &mut Azar, profundidad: f32) -> Self {
        Self {
            posicion: Vec3::new(
                azar.entre(-DISTANCIA_LATERAL_MAXIMA, DISTANCIA_LATERAL_MAXIMA),
                azar.entre(-ALTURA_MAXIMA, ALTURA_MAXIMA),
                profundidad,
            ),
            tamanio: azar.entre(TAMANIO_MINIMO, TAMANIO_MAXIMO),
            giro: azar.entre(0.0, std::f32::consts::TAU),
            velocidad_de_giro: azar.entre(-GIRO_MAXIMO, GIRO_MAXIMO),
            inclinacion: azar.entre(-INCLINACION_MAXIMA, INCLINACION_MAXIMA),
            empujon: Vec3::ZERO,
            fue_golpeado: false,
            aguante: DISPAROS_QUE_AGUANTA,
        }
    }

    fn radio(&self) -> f32 {
        self.tamanio * RADIO_RELATIVO
    }

    fn punto_mas_cercano(&self, punto: Vec3) -> Vec3 {
        let eje = Vec3::new(-self.inclinacion.sin(), self.inclinacion.cos(), 0.0);
        let medio_eje = eje * (self.tamanio * 0.5 - self.radio()).max(0.0);
        punto_mas_cercano_del_segmento(punto, self.posicion - medio_eje, self.posicion + medio_eje)
    }

    fn toca(&self, punto: Vec3, radio: f32) -> bool {
        let alcance = self.radio() + radio;
        self.punto_mas_cercano(punto).distance_squared(punto) <= alcance * alcance
    }

    fn salir_despedido(&mut self, direccion: Vec3) {
        self.fue_golpeado = true;
        self.empujon = direccion.normalize_or(Vec3::NEG_Y) * VELOCIDAD_DE_EMPUJON;
        self.velocidad_de_giro = GIRO_DE_EMPUJON;
    }

    fn transformacion(&self) -> Mat4 {
        let rotacion = Quat::from_rotation_z(self.inclinacion) * Quat::from_rotation_y(self.giro);
        Mat4::from_scale_rotation_translation(Vec3::splat(self.tamanio), rotacion, self.posicion)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{CANTIDAD_DE_SILOS, CampoDeSilos, LIMITE_TRASERO, ZONA_DESPEJADA_AL_INICIO};
    use glam::Vec3;

    #[test]
    fn la_partida_empieza_con_el_frente_despejado() {
        let campo = CampoDeSilos::nuevo();
        for silo in &campo.silos {
            assert!(silo.posicion.z <= -ZONA_DESPEJADA_AL_INICIO);
        }
    }

    #[test]
    fn los_silos_se_reciclan_al_quedar_atras() {
        let mut campo = CampoDeSilos::nuevo();
        for _ in 0..2000 {
            campo.actualizar(60.0, 1.0 / 30.0);
        }
        for silo in &campo.silos {
            assert!(silo.posicion.z <= LIMITE_TRASERO);
        }
    }

    #[test]
    fn un_silo_golpeado_no_vuelve_a_chocar() {
        let mut campo = CampoDeSilos::nuevo();
        let lugar = campo.silos[0].posicion;
        assert!(campo.chocar_con(lugar + Vec3::X * 0.1, 1.0).is_some());
        assert!(campo.silos[0].fue_golpeado);
        let otra_vez = campo.silos[0].toca(lugar, 1.0) && !campo.silos[0].fue_golpeado;
        assert!(!otra_vez);
    }

    #[test]
    fn tres_disparos_rompen_un_silo() {
        let mut campo = CampoDeSilos::nuevo();
        let lugar = campo.silos[0].posicion;
        let primero = campo
            .recibir_disparo(lugar, 0.2)
            .map(|impacto| impacto.fue_destruido);
        let segundo = campo
            .recibir_disparo(lugar, 0.2)
            .map(|impacto| impacto.fue_destruido);
        let tercero = campo
            .recibir_disparo(lugar, 0.2)
            .map(|impacto| impacto.fue_destruido);
        assert_eq!(
            (primero, segundo, tercero),
            (Some(false), Some(false), Some(true))
        );
        assert_ne!(campo.silos[0].posicion, lugar);
    }

    #[test]
    fn la_densidad_quita_y_devuelve_silos() {
        let mut campo = CampoDeSilos::nuevo();
        campo.ajustar_densidad(0.5);
        assert_eq!(campo.silos.len(), CANTIDAD_DE_SILOS / 2);
        campo.ajustar_densidad(1.0);
        assert_eq!(campo.silos.len(), CANTIDAD_DE_SILOS);
        for silo in &campo.silos {
            assert!(silo.posicion.z <= -ZONA_DESPEJADA_AL_INICIO);
        }
    }

    #[test]
    fn lejos_de_los_silos_no_hay_choque() {
        let mut campo = CampoDeSilos::nuevo();
        assert!(campo.chocar_con(Vec3::new(0.0, 500.0, 0.0), 1.0).is_none());
    }
}
