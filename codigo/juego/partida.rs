use super::arena::inicio_en_la_arena;
use super::brillos;
use super::carga::ModoDeDisparo;
use super::depuracion_de_retratos::{forzar_gesto, gesto_de_depuracion};
use super::incursion::{componer_incursion, inicio_de_depuracion};
use super::medallas::{Medalla, Palmares};
use super::mira::EstadoDeLaMira;
use super::modelos::Modelos;
use super::nave::CASCO_COMPLETO;
use super::pantalla_de_resultados::{Balance, componer_resultados};
use super::puntaje::Puntaje;
use super::resaltes::{
    RESALTE_DE_SEMILLA, RESALTE_DE_SILO, RESALTE_DEL_CAMPO, RESALTE_ENEMIGO, resalte_con_impacto,
    resalte_de_cobre,
};
use super::retratos::poner_retrato;
use super::simulacion::Simulacion;
use super::sonidos::Sonidos;
use super::sucesos::Suceso;
use super::tablero::escribir_nombre_del_jefe;
use super::vista_de_la_arena::{componer_la_arena, horizonte_de};
use super::vista_de_la_carga::componer_la_carga;
use super::vista_de_las_amenazas::{componer_la_cosechadora, componer_piezas};
use crate::motor::{
    Almacen, Altavoz, Entrada, Escena, Interfaz, Presupuesto, guardar_numero, leer_numero,
};
use crate::utilidades::Resultado;

const ARCHIVO_DEL_RECORD: &str = "mejor_puntaje.txt";
const PESO_DEL_MOVIMIENTO: f32 = 0.5;

pub struct Partida {
    simulacion: Simulacion,
    sonidos: Sonidos,
    modelos: Modelos,
    mejor_guardado: u32,
    mira: EstadoDeLaMira,
    palmares: Palmares,
    quieta: bool,
}

impl Partida {
    pub fn modelos(&self) -> Modelos {
        self.modelos
    }

    pub fn sonidos(&self) -> &Sonidos {
        &self.sonidos
    }

    pub fn intensidad_del_motor(&self) -> Option<f32> {
        let simulacion = &self.simulacion;
        let vuela = !simulacion.nave.esta_derribada() && !simulacion.nivel.esta_terminado();
        vuela.then(|| {
            simulacion
                .turbo
                .nivel()
                .max(simulacion.nave.empuje() * PESO_DEL_MOVIMIENTO)
        })
    }

    pub fn mejor_puntaje(&self) -> u32 {
        self.simulacion.puntaje.mejor()
    }

    pub fn aplicar_presupuesto(&mut self, presupuesto: Presupuesto) {
        self.simulacion.aplicar_presupuesto(presupuesto);
    }

    pub fn arranca_directo() -> bool {
        inicio_en_la_arena().is_some() || inicio_de_depuracion().is_some()
    }

    pub fn fijar_efectos_de_velocidad(&mut self, activos: bool) {
        self.simulacion.fijar_efectos_de_velocidad(activos);
    }

    pub fn fijar_sensibilidad(&mut self, sensibilidad: f32) {
        self.simulacion.fijar_sensibilidad(sensibilidad);
    }

    pub fn fijar_disparo_continuo(&mut self, activo: bool) {
        let modo = if activo {
            ModoDeDisparo::Continuo
        } else {
            ModoDeDisparo::Rafaga
        };
        self.simulacion.fijar_modo_de_disparo(modo);
    }

    pub fn volver_a_empezar(&mut self) {
        self.guardar_el_record();
        self.simulacion.volver_a_empezar();
        self.sonidos.seguir_el_interior(false);
    }

    fn guardar_el_record(&mut self) {
        let mejor = self.mejor_puntaje();
        if mejor > self.mejor_guardado && guardar_numero(ARCHIVO_DEL_RECORD, mejor).is_ok() {
            self.mejor_guardado = mejor;
        }
    }

    fn interfaz(&self) -> Interfaz {
        let simulacion = &self.simulacion;
        let mut interfaz = Interfaz {
            avisos_de_borde: simulacion.nave.avisos_de_borde(),
            destello: simulacion.efectos.destello(),
            barra: simulacion.nave.casco_restante(),
            segmentos_de_barra: CASCO_COMPLETO,
            barra_superior: simulacion.vida_del_jefe(),
            marcador: simulacion.puntaje.actual(),
            marcador_secundario: simulacion.puntaje.mejor(),
            ..Interfaz::default()
        };
        simulacion.arsenal.anotar_en(&mut interfaz);
        simulacion.anotar_efectos_en(&mut interfaz);
        self.mira.anotar_en(&mut interfaz, simulacion);
        interfaz
    }
}

impl Partida {
    pub fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        let mejor_guardado = leer_numero(ARCHIVO_DEL_RECORD).unwrap_or(0);
        let inicio = inicio_de_depuracion();
        let mut simulacion = match (inicio, inicio_en_la_arena()) {
            (Some(inicio), _) => Simulacion::desde_la_incursion(inicio.acto, inicio.segundos),
            (None, Some(inicio)) => Simulacion::desde_la_arena(inicio),
            (None, None) => Simulacion::nueva(),
        };
        simulacion.puntaje = Puntaje::con_mejor(mejor_guardado);
        if let Some(forzado) = gesto_de_depuracion() {
            forzar_gesto(&mut simulacion.transmisiones, forzado);
        }
        Ok(Self {
            simulacion,
            mejor_guardado,
            sonidos: Sonidos::crear(almacen.altavoz),
            modelos: Modelos::cargar(almacen)?,
            mira: EstadoDeLaMira::default(),
            palmares: Palmares::cargar(),
            quieta: inicio.is_some_and(|inicio| inicio.quieta),
        })
    }

    pub fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) {
        if self.quieta {
            return;
        }
        let sucesos = self.simulacion.avanzar(entrada, delta);
        self.sonidos
            .seguir_el_interior(self.simulacion.incursion.en_interior());
        self.mira.actualizar(&sucesos, &self.simulacion, delta);
        self.sonidos.anunciar(&sucesos, altavoz);
        let termino_un_intento = sucesos
            .iter()
            .any(|suceso| matches!(suceso, Suceso::NaveDerribada | Suceso::CosechadoraVencida));
        if termino_un_intento {
            self.guardar_el_record();
        }
        let lograda = self.medalla_lograda();
        self.palmares.anotar(lograda);
    }

    fn medalla_lograda(&self) -> Option<Medalla> {
        let simulacion = &self.simulacion;
        simulacion
            .nivel
            .muestra_los_resultados()
            .then(|| Medalla::para(simulacion.puntaje.actual(), &simulacion.estadisticas))
    }

    pub fn componer(&self, escena: &mut Escena) {
        let modelos = &self.modelos;
        let simulacion = &self.simulacion;
        let amenazas = &simulacion.amenazas;
        let arsenal = &simulacion.arsenal;
        let recolectables = &simulacion.recolectables;
        escena.camara = simulacion.camara();
        escena.interfaz = self.interfaz();
        escena.ambiente = simulacion.ambiente();
        modelos.laminas.poner_gigante_en_el_horizonte(escena);
        let nave = &simulacion.nave;
        escena.agregar_resaltado(
            modelos.nave,
            nave.transformacion(),
            resalte_de_cobre(nave.marca_del_golpe()),
        );
        simulacion.efectos.propulsor().componer(escena);
        componer_la_cosechadora(simulacion, modelos, horizonte_de(simulacion), escena);
        escena.agregar_varios(modelos.punto_debil, amenazas.seniales_de_puntos_debiles());
        escena.agregar_varios_resaltados(
            modelos.silo,
            simulacion.silos.transformaciones(),
            RESALTE_DE_SILO,
        );
        componer_piezas(&amenazas.piezas(), modelos, escena);
        componer_la_arena(simulacion, modelos, escena);
        if !simulacion.incursion.en_interior() {
            escena.agregar_varios(modelos.panel_claro, simulacion.tunel.paneles(true));
            escena.agregar_varios(modelos.panel_oscuro, simulacion.tunel.paneles(false));
            escena.agregar_varios(modelos.luz_de_riego, simulacion.tunel.luces());
        }
        componer_incursion(simulacion, modelos, escena);
        escena.agregar_varios_resaltados(
            modelos.escenario.anillo_de_riego,
            simulacion.riego.transformaciones(),
            RESALTE_DEL_CAMPO,
        );
        escena.agregar_resplandores(simulacion.riego.chorros());
        escena.agregar_varios_resaltados(modelos.segador, amenazas.segadores(), RESALTE_ENEMIGO);
        let resalte_del_jefe = resalte_con_impacto(RESALTE_ENEMIGO, amenazas.destello_del_jefe());
        escena.agregar_varios_resaltados(modelos.trillador, amenazas.jefes(), resalte_del_jefe);
        escena.agregar_varios(modelos.semilla, arsenal.semillas_en_vuelo());
        modelos.enredaderas.componer(escena, arsenal.ramaje());
        escena.agregar_varios(modelos.chispa, simulacion.efectos.chispas());
        escena.agregar_varios(modelos.bidon, recolectables.bidones());
        let semillas = recolectables
            .semillas()
            .chain(simulacion.efectos.semillas());
        escena.agregar_varios_resaltados(modelos.semilla_dorada, semillas, RESALTE_DE_SEMILLA);
        escena.agregar_resplandores(recolectables.brillos());
        escena.agregar_resplandores(amenazas.balizas());
        escena.agregar_resplandores(amenazas.humo());
        escena.agregar_resplandores(brillos::de_laseres(arsenal.rayos()));
        escena.agregar_resplandores(brillos::de_tiros_enemigos(
            simulacion.tiros_enemigos.trazos(),
        ));
        escena.agregar_resplandores(simulacion.efectos.brillos());
        componer_la_carga(simulacion, escena);
        simulacion.transmisiones.escribir(escena);
        if let Some(semblante) = simulacion.transmisiones.semblante() {
            poner_retrato(escena, &semblante, modelos);
        }
        if simulacion.vida_del_jefe() > 0.0 {
            escribir_nombre_del_jefe(escena, simulacion.amenazas.hay_trillador());
        }
        let esta_derribada = simulacion.nave.esta_derribada();
        simulacion.nivel.escribir(escena, esta_derribada);
        if let Some(medalla) = self.medalla_lograda() {
            let balance = Balance {
                puntos: simulacion.puntaje.actual(),
                estadisticas: &simulacion.estadisticas,
                medalla,
                palmares: &self.palmares,
            };
            componer_resultados(escena, &balance);
        }
    }
}
