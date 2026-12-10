use glam::{Mat4, Vec3};

use super::amenazas::Amenazas;
use super::campo_de_silos::CampoDeSilos;
use super::canion::Canion;
use super::efectos::Efectos;
use super::enjambre::Acoso;
use super::modelos::Modelos;
use super::nave::{CASCO_COMPLETO, Nave, RADIO_DE_CHOQUE};
use super::persecucion::Persecucion;
use super::proyectiles::Proyectiles;
use super::puntaje::Puntaje;
use super::sonidos::Sonidos;
use super::sucesos::Suceso;
use super::turbo::Turbo;
use crate::motor::{Almacen, Altavoz, Ambiente, Entrada, Escena, Interfaz, Juego, Tecla};
use crate::utilidades::Resultado;

const TECLAS_DE_TURBO: [Tecla; 2] = [Tecla::ShiftLeft, Tecla::ShiftRight];
const TECLA_DE_DISPARO: Tecla = Tecla::Space;
const VELOCIDAD_DEL_LASER: f32 = 240.0;
const SALIDA_DEL_LASER: Vec3 = Vec3::new(1.05, -0.1, -1.6);
const RADIO_DEL_LASER: f32 = 0.7;
const DISTANCIA_DE_LA_MIRA: f32 = 75.0;
const FORMA_DE_LA_MIRA: Vec3 = Vec3::new(1.6, 1.6, 0.15);
const GIRO_DE_LA_MIRA: f32 = std::f32::consts::FRAC_PI_4;
const DISTANCIA_DE_NIEBLA: f32 = 470.0;
const COLOR_DE_NIEBLA: Vec3 = Vec3::new(0.86, 0.33, 0.10);
const DIRECCION_DE_LUZ: Vec3 = Vec3::new(0.25, 0.55, -0.8);

pub struct Partida {
    nave: Nave,
    canion: Canion,
    turbo: Turbo,
    silos: CampoDeSilos,
    amenazas: Amenazas,
    laseres: Proyectiles,
    tiros_enemigos: Proyectiles,
    efectos: Efectos,
    persecucion: Persecucion,
    puntaje: Puntaje,
    sucesos: Vec<Suceso>,
    sonidos: Sonidos,
    modelos: Modelos,
}

impl Partida {
    fn reiniciar(&mut self) {
        self.nave = Nave::default();
        self.canion = Canion::default();
        self.turbo = Turbo::default();
        self.silos = CampoDeSilos::nuevo();
        self.amenazas = Amenazas::nuevas();
        self.laseres.vaciar();
        self.tiros_enemigos.vaciar();
        self.persecucion = Persecucion::default();
        self.puntaje.reiniciar();
    }

    fn regular_turbo(&mut self, entrada: &Entrada, delta: f32) {
        let pide_turbo = TECLAS_DE_TURBO
            .iter()
            .any(|tecla| entrada.esta_pulsada(*tecla));
        self.turbo
            .actualizar(pide_turbo && !self.nave.esta_derribada(), delta);
    }

    fn disparar(&mut self, entrada: &Entrada, delta: f32) {
        let gatillo = entrada.esta_pulsada(TECLA_DE_DISPARO) && !self.nave.esta_derribada();
        let estaba_sobrecalentado = self.canion.esta_sobrecalentado();
        if let Some(lado) = self.canion.actualizar(gatillo, delta) {
            let salida = Vec3::new(
                SALIDA_DEL_LASER.x * lado,
                SALIDA_DEL_LASER.y,
                SALIDA_DEL_LASER.z,
            );
            let origen = self.nave.posicion().extend(0.0) + salida;
            self.laseres
                .lanzar(origen, Vec3::NEG_Z * VELOCIDAD_DEL_LASER);
            self.sucesos.push(Suceso::Disparo);
        }
        if self.canion.esta_sobrecalentado() && !estaba_sobrecalentado {
            self.sucesos.push(Suceso::Sobrecalentamiento);
        }
    }

    fn mover_el_mundo(&mut self, delta: f32) {
        let velocidad_de_avance = self.turbo.velocidad_de_avance();
        self.silos.actualizar(velocidad_de_avance, delta);
        let acoso = Acoso {
            objetivo: self.nave.posicion(),
            velocidad_de_avance,
            disparos: &mut self.tiros_enemigos,
            hay_tregua: false,
        };
        self.amenazas.actualizar(delta, acoso, &mut self.sucesos);
        self.laseres.actualizar(delta);
        self.tiros_enemigos.actualizar(delta);
        self.efectos.actualizar(velocidad_de_avance, delta);
    }

    fn resolver_laseres(&mut self) {
        let Self {
            laseres,
            amenazas,
            silos,
            efectos,
            sucesos,
            ..
        } = self;
        laseres.retirar_si(|punto| {
            let impacto = amenazas
                .recibir_disparo(punto, RADIO_DEL_LASER)
                .map(|baja| (baja.suceso, baja.lugar))
                .or_else(|| {
                    let impacto = silos.recibir_disparo(punto, RADIO_DEL_LASER)?;
                    let suceso = if impacto.fue_destruido {
                        Suceso::SiloRoto
                    } else {
                        Suceso::ImpactoEnSilo
                    };
                    Some((suceso, impacto.lugar))
                });
            let Some((suceso, lugar)) = impacto else {
                return false;
            };
            efectos.estallar_por(suceso, lugar);
            sucesos.push(suceso);
            true
        });
    }

    fn resolver_golpes_a_la_nave(&mut self) {
        if self.nave.esta_derribada() {
            return;
        }
        let lugar = self.nave.posicion().extend(0.0);
        let mut golpes = Vec::new();
        if let Some(alejamiento) = self.silos.chocar_con(lugar, RADIO_DE_CHOQUE) {
            golpes.push(alejamiento);
        }
        if let Some(origen) = self.amenazas.embestir(lugar, RADIO_DE_CHOQUE) {
            golpes.push(lugar - origen);
        }
        self.tiros_enemigos.retirar_si(|punto| {
            let acierta = punto.distance(lugar) <= RADIO_DE_CHOQUE;
            if acierta {
                golpes.push(lugar - punto);
            }
            acierta
        });
        for alejamiento in golpes {
            if self.nave.recibir_golpe(alejamiento.truncate()) {
                self.persecucion.sacudir(1.0);
                self.efectos.golpear_a_la_nave(lugar);
                self.sucesos.push(if self.nave.esta_derribada() {
                    Suceso::NaveDerribada
                } else {
                    Suceso::GolpeALaNave
                });
            }
        }
    }

    fn cerrar_sucesos(&mut self, altavoz: &mut Altavoz) {
        if self.sucesos.contains(&Suceso::CosechadoraVencida) {
            self.nave.reparar();
            self.tiros_enemigos.vaciar();
        }
        self.sonidos.anunciar(&self.sucesos, altavoz);
        self.puntaje.anotar(&self.sucesos);
        self.sucesos.clear();
    }

    fn interfaz(&self) -> Interfaz {
        Interfaz {
            avisos_de_borde: self.nave.avisos_de_borde(),
            destello: self.efectos.destello(),
            barra: self.nave.casco_restante(),
            segmentos_de_barra: CASCO_COMPLETO,
            barra_secundaria: self.canion.calor(),
            alerta_secundaria: self.canion.esta_sobrecalentado(),
            barra_superior: self.amenazas.vida_del_jefe(),
            marcador: self.puntaje.actual(),
            marcador_secundario: self.puntaje.mejor(),
        }
    }

    fn transformacion_de_la_mira(&self) -> Mat4 {
        let lugar = self.nave.posicion().extend(-DISTANCIA_DE_LA_MIRA);
        Mat4::from_translation(lugar)
            * Mat4::from_rotation_z(GIRO_DE_LA_MIRA)
            * Mat4::from_scale(FORMA_DE_LA_MIRA)
    }
}

impl Juego for Partida {
    fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            nave: Nave::default(),
            canion: Canion::default(),
            turbo: Turbo::default(),
            silos: CampoDeSilos::nuevo(),
            amenazas: Amenazas::nuevas(),
            laseres: Proyectiles::nuevos(0.5, 8.0, 1.7),
            tiros_enemigos: Proyectiles::nuevos(0.45, 2.6, 5.0),
            efectos: Efectos::nuevos(),
            persecucion: Persecucion::default(),
            puntaje: Puntaje::default(),
            sucesos: Vec::new(),
            sonidos: Sonidos::crear(almacen.altavoz),
            modelos: Modelos::cargar(almacen)?,
        })
    }

    fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) {
        self.regular_turbo(entrada, delta);
        self.nave.actualizar(entrada.direccion(), delta);
        self.disparar(entrada, delta);
        self.mover_el_mundo(delta);
        self.resolver_laseres();
        self.resolver_golpes_a_la_nave();
        self.cerrar_sucesos(altavoz);
        self.persecucion.actualizar(self.nave.posicion(), delta);
        if self.nave.termino_de_caer() {
            self.reiniciar();
        }
    }

    fn componer(&self, escena: &mut Escena) {
        let modelos = &self.modelos;
        let amenazas = &self.amenazas;
        escena.camara = self.persecucion.camara(self.turbo.nivel());
        escena.interfaz = self.interfaz();
        escena.ambiente = Ambiente {
            direccion_de_luz: DIRECCION_DE_LUZ,
            color_de_niebla: COLOR_DE_NIEBLA,
            distancia_de_niebla: DISTANCIA_DE_NIEBLA,
        };
        if self.nave.es_visible() {
            escena.agregar(modelos.nave, self.nave.transformacion());
        }
        if !self.nave.esta_derribada() {
            escena.agregar(modelos.laser, self.transformacion_de_la_mira());
        }
        let centro_de_camara = self.persecucion.centro();
        escena.agregar(modelos.cosechadora, amenazas.cosechadora(centro_de_camara));
        escena.agregar_varios(modelos.punto_debil, amenazas.seniales_de_puntos_debiles());
        escena.agregar_varios(modelos.silo, self.silos.transformaciones());
        escena.agregar_varios(modelos.segador, amenazas.segadores());
        escena.agregar_varios(modelos.trillador, amenazas.jefes());
        escena.agregar_varios(modelos.laser, self.laseres.transformaciones());
        escena.agregar_varios(modelos.tiro_enemigo, self.tiros_enemigos.transformaciones());
        escena.agregar_varios(modelos.chispa, self.efectos.chispas());
        escena.agregar_varios(modelos.semilla, self.efectos.semillas());
    }
}
