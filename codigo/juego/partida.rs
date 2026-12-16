use super::arena::inicio_en_la_arena;
use super::armas::{componer_el_armamento, escribir_el_armamento};
use super::arrozal::{Arrozal, componer_el_arrozal};
use super::brillos;
use super::carga::ModoDeDisparo;
use super::depuracion_de_retratos::{forzar_gesto, gesto_de_depuracion};
use super::hangar::{Aeronave, Figura, componer_la_aeronave};
use super::incursion::{componer_incursion, inicio_de_depuracion};
use super::lunas::{Cuaderno, Luna, cuaderno_de_depuracion};
use super::medallas::Medalla;
use super::mira::EstadoDeLaMira;
use super::modelos::Modelos;
use super::pantalla_de_resultados::{Balance, componer_resultados};
use super::puntaje::Puntaje;
use super::resaltes::{
    RESALTE_DE_SEMILLA, RESALTE_DE_SILO, RESALTE_DEL_CAMPO, RESALTE_ENEMIGO, resalte_de_cobre,
};
use super::retratos::poner_retrato;
use super::simulacion::Simulacion;
use super::sonidos::Sonidos;
use super::sucesos::Suceso;
use super::tablero::escribir_nombre_del_jefe;
use super::vista_de_la_arena::{componer_la_arena, horizonte_de};
use super::vista_de_la_carga::componer_la_carga;
use super::vista_de_las_amenazas::{componer_el_rescate, componer_la_cosechadora, componer_piezas};
use super::vista_de_los_silos::componer_los_silos;
use crate::motor::{Almacen, Altavoz, Entrada, Escena, Interfaz, Presupuesto};
use crate::utilidades::Resultado;

const PESO_DEL_MOVIMIENTO: f32 = 0.5;

pub struct Partida {
    simulacion: Simulacion,
    sonidos: Sonidos,
    modelos: Modelos,
    luna: Luna,
    cuaderno: Cuaderno,
    mira: EstadoDeLaMira,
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

    pub fn fuerza_del_roce(&self) -> f32 {
        self.simulacion
            .arrozal
            .as_ref()
            .map_or(0.0, Arrozal::fuerza_del_roce)
    }

    pub fn cuaderno(&self) -> &Cuaderno {
        &self.cuaderno
    }

    pub fn tomar_la_luna_recien_abierta(&mut self) -> Option<Luna> {
        self.cuaderno.tomar_la_recien_abierta()
    }

    pub fn pide_el_mapa(&self, entrada: &Entrada) -> bool {
        self.simulacion.nivel.pide_el_mapa(entrada)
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

    pub fn equipar(&mut self, aeronave: Aeronave) {
        self.simulacion.equipar(aeronave);
    }

    pub fn volver_a_empezar(&mut self) {
        self.guardar_el_record();
        self.simulacion.volver_a_empezar();
        self.sonidos.seguir_el_interior(false);
    }

    pub fn viajar_a(&mut self, luna: Luna) {
        let Some(itinerario) = luna.itinerario() else {
            return;
        };
        self.guardar_el_record();
        self.luna = luna;
        self.simulacion
            .empezar_en(itinerario, self.cuaderno.marca(luna).puntaje);
        self.sonidos.seguir_el_interior(false);
    }

    fn guardar_el_record(&mut self) {
        let mejor = self.simulacion.puntaje.mejor();
        if self.cuaderno.anotar_puntaje(self.luna, mejor) {
            self.cuaderno.guardar_puntaje(self.luna);
        }
    }

    fn interfaz(&self) -> Interfaz {
        let simulacion = &self.simulacion;
        let mut interfaz = Interfaz {
            avisos_de_borde: simulacion.nave.avisos_de_borde(),
            destello: simulacion.efectos.destello(),
            barra: simulacion.nave.casco_restante(),
            segmentos_de_barra: simulacion.nave.casco_completo(),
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
        let luna = Luna::Verdeluz;
        let cuaderno = cuaderno_de_depuracion().unwrap_or_else(Cuaderno::cargar);
        let inicio = inicio_de_depuracion();
        let mut simulacion = match (inicio, inicio_en_la_arena()) {
            (Some(inicio), _) => Simulacion::desde_la_incursion(inicio.acto, inicio.segundos),
            (None, Some(inicio)) => Simulacion::desde_la_arena(inicio),
            (None, None) => Simulacion::nueva(),
        };
        simulacion.puntaje = Puntaje::con_mejor(cuaderno.marca(luna).puntaje);
        if let Some(forzado) = gesto_de_depuracion() {
            forzar_gesto(&mut simulacion.transmisiones, forzado);
        }
        Ok(Self {
            simulacion,
            luna,
            cuaderno,
            sonidos: Sonidos::crear(almacen.altavoz),
            modelos: Modelos::cargar(almacen)?,
            mira: EstadoDeLaMira::default(),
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
        if self.cuaderno.anotar_medalla(self.luna, lograda) {
            self.cuaderno.guardar_medalla(self.luna);
        }
    }

    fn medalla_lograda(&self) -> Option<Medalla> {
        let simulacion = &self.simulacion;
        simulacion.nivel.muestra_los_resultados().then(|| {
            Medalla::para(
                simulacion.puntaje.actual(),
                &simulacion.estadisticas,
                simulacion.nivel.itinerario().umbrales(),
            )
        })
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
        let figura = Figura {
            aeronave: simulacion.aeronave,
            forma: nave.transformacion(),
            tiempo: nave.tiempo_de_vuelo(),
            resalte: resalte_de_cobre(nave.marca_del_golpe()),
            retroceso: self.mira.retroceso(),
        };
        componer_la_aeronave(&figura, modelos, escena);
        componer_el_armamento(arsenal.equipo(), figura.forma, modelos, escena);
        escribir_el_armamento(arsenal.equipo(), escena);
        componer_el_rescate(&simulacion.rescate, modelos, escena);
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
        componer_el_arrozal(simulacion, modelos, escena);
        componer_los_silos(simulacion, modelos, escena);
        componer_incursion(simulacion, modelos, escena);
        escena.agregar_varios_resaltados(
            modelos.escenario.anillo_de_riego,
            simulacion.riego.transformaciones(),
            RESALTE_DEL_CAMPO,
        );
        escena.agregar_resplandores(simulacion.riego.chorros());
        escena.agregar_varios_resaltados(modelos.segador, amenazas.segadores(), RESALTE_ENEMIGO);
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
        escena.agregar_resplandores(brillos::de_la_municion(
            arsenal.equipo().canion(),
            arsenal.rayos(),
        ));
        escena.agregar_resplandores(brillos::de_tiros_enemigos(
            simulacion.tiros_enemigos.trazos(),
        ));
        escena.agregar_resplandores(simulacion.efectos.brillos());
        let explosiones = simulacion.efectos.explosiones();
        explosiones
            .cintas()
            .for_each(|onda| escena.agregar_cinta(onda));
        escena.agregar_varios(modelos.chatarra, explosiones.metralla());
        componer_la_carga(simulacion, escena);
        simulacion.transmisiones.escribir(escena);
        if let Some(semblante) = simulacion.transmisiones.semblante() {
            poner_retrato(escena, &semblante, modelos);
        }
        if simulacion.vida_del_jefe() > 0.0 {
            escribir_nombre_del_jefe(escena, simulacion.nombre_en_la_barra());
        }
        let esta_derribada = simulacion.nave.esta_derribada();
        simulacion.nivel.escribir(escena, esta_derribada);
        if let Some(medalla) = self.medalla_lograda() {
            let balance = Balance {
                puntos: simulacion.puntaje.actual(),
                estadisticas: &simulacion.estadisticas,
                medalla,
                mejor: self.cuaderno.marca(self.luna).medalla,
                es_nueva: self.cuaderno.estrena_medalla(),
                luna: self.luna.nombre(),
            };
            componer_resultados(escena, &balance);
        }
    }
}
