use glam::{Mat4, Vec2};

use super::Simulacion;
use crate::juego::arena::{Arena, InicioDeArena, Orden, PasoDeArena};
use crate::juego::drenadora::Fase;
use crate::juego::maniobra::Maniobra;
use crate::juego::nave::LIMITE_DEL_CAMPO;
use crate::juego::nivel::{Aguamansa, Nivel, Sector};
use crate::juego::sucesos::Suceso;
use crate::motor::{Entrada, Interfaz, Tecla};

const TECLA_DE_LA_VUELTA: Tecla = Tecla::KeyC;
const LIMITE_EN_CAMPO_ABIERTO: Vec2 = Vec2::new(120.0, 120.0);
const RADIO_DEL_DESVIO: f32 = 5.5;
const ANCHO_DEL_AVISO: f32 = 60.0;

impl Simulacion {
    pub fn desde_la_arena(inicio: InicioDeArena) -> Self {
        let (sector, arena) = match inicio {
            InicioDeArena::Riel => (Sector::Arena, Arena::desde_el_riel()),
            InicioDeArena::Trillador => (Sector::Arena, Arena::ante_el_trillador()),
            InicioDeArena::Salida => (Sector::Arena, Arena::ya_despejada()),
            InicioDeArena::Flotilla => (Sector::Arena, Arena::ante_la_flotilla()),
            InicioDeArena::Nodriza => (Sector::Cosechadora, Arena::ante_la_nodriza()),
            InicioDeArena::Tambor => (Sector::Cosechadora, Arena::ante_el_tambor()),
            InicioDeArena::Agua => return Self::empezar(Nivel::de(&Aguamansa, false)),
            InicioDeArena::Esclusas => return Self::en_las_esclusas(),
            InicioDeArena::Drenadora => return Self::ante_la_drenadora(Fase::Llegada),
            InicioDeArena::Patas => return Self::ante_la_drenadora(Fase::SeLevanta),
            InicioDeArena::Deposito => return Self::ante_la_drenadora(Fase::Caida),
            InicioDeArena::Bombas => return Self::entre_las_bombas(),
            InicioDeArena::Minas => return Self::empezar(Nivel::desde(Sector::Silos)),
            InicioDeArena::Escolta => {
                let mut simulacion = Self::empezar(Nivel::desde(Sector::Campos));
                simulacion.rescate.empezar_sin_perseguidores();
                return simulacion;
            }
            InicioDeArena::Rescate => {
                let mut simulacion = Self::empezar(Nivel::desde(Sector::Campos));
                simulacion.sucesos.push(Suceso::MateoPideAyuda);
                return simulacion;
            }
        };
        let mut simulacion = Self::empezar(Nivel::desde(sector));
        simulacion.entrar_en(arena);
        simulacion
    }

    pub fn vuela_en_la_arena(&self) -> bool {
        self.arena
            .as_ref()
            .is_some_and(|arena| !arena.volvio_al_riel())
    }

    pub(super) fn seguir_al_nivel(&mut self) {
        let sector = self.nivel.sector();
        if sector == self.sector_conocido {
            return;
        }
        self.sector_conocido = sector;
        self.puntos_del_sector = self.puntaje.actual();
        if sector == Sector::Arena {
            self.entrar_en(Arena::desde_el_riel());
            self.tiros_enemigos.vaciar();
        }
        if sector == Sector::Esclusas {
            self.acercar_las_esclusas();
        }
        if sector == Sector::Laguna {
            self.entrar_en_la_laguna(false);
            self.tiros_enemigos.vaciar();
        }
        if sector == Sector::Cosechadora {
            self.preparar_el_asedio();
            self.tiros_enemigos.vaciar();
        }
    }

    pub(super) fn entrar_en(&mut self, mut arena: Arena) {
        arena.ajustar_densidad(self.presupuesto.densidad_de_particulas);
        self.arena = Some(arena);
    }

    pub(super) fn preparar_el_asedio(&mut self) {
        self.entrar_en(Arena::ante_la_nodriza());
        self.amenazas.esconder_la_cosechadora();
    }

    pub fn hay_asedio(&self) -> bool {
        self.arena.as_ref().is_some_and(Arena::hay_asedio)
    }

    pub fn forma_de_la_cosechadora(&self) -> Mat4 {
        let en_la_arena = self
            .arena
            .as_ref()
            .and_then(Arena::formas_de_la_nodriza)
            .map(|formas| formas.casco);
        en_la_arena.unwrap_or_else(|| self.amenazas.cosechadora(self.persecucion.centro()))
    }

    pub(super) fn preparar_la_arena(&mut self) {
        self.arena = Some(Arena::en_la_entrada());
        self.silos.vaciar();
        self.recolectables.abrir_el_campo(true);
    }

    pub(super) fn velocidad_de_avance(&self) -> f32 {
        let base = self
            .incursion
            .ajustar_avance(self.turbo.velocidad_de_avance() * self.nivel.factor_de_velocidad());
        base * self
            .arena
            .as_ref()
            .map_or(1.0, |arena| arena.factor_de_avance())
    }

    pub(super) fn pilotar_en_la_arena(&mut self, entrada: &Entrada, delta: f32) {
        let velocidad = self.velocidad_de_avance();
        let Some(arena) = &mut self.arena else {
            return;
        };
        let direccion = if self.nave.esta_derribada() {
            Vec2::ZERO
        } else {
            entrada.direccion()
        };
        let pide_la_vuelta = entrada.fue_pulsada(TECLA_DE_LA_VUELTA);
        if pide_la_vuelta && !self.nave.esta_derribada() && arena.dar_la_vuelta(direccion.x) {
            self.sucesos.push(Suceso::VueltaEnU);
        }
        let traslado = arena.pilotar(&Orden {
            direccion,
            velocidad,
            posicion: self.nave.posicion(),
            delta,
        });
        let paso = traslado.recentrado();
        self.nave.recentrar(paso);
        self.nave.inclinar(arena.alabeo());
        self.nave
            .fijar_limite(LIMITE_DEL_CAMPO.lerp(LIMITE_EN_CAMPO_ABIERTO, arena.libertad()));
        self.persecucion.recentrar(paso);
        if arena.volvio_al_riel() {
            return;
        }
        self.arsenal.trasladar(&traslado);
        self.tiros_enemigos.anclar_al_mundo(&traslado);
        self.recolectables.trasladar(&traslado);
        self.efectos.trasladar(&traslado);
    }

    pub(super) fn mover_la_arena(&mut self, velocidad: f32, delta: f32) {
        let trampa = self.arsenal.trampa();
        let Some(arena) = &mut self.arena else {
            return;
        };
        let termino = arena.actualizar(PasoDeArena {
            delta,
            posicion: self.nave.posicion(),
            velocidad,
            trampa,
            disparos: &mut self.tiros_enemigos,
            hay_tregua: self.nave.esta_derribada(),
            hace_sacacorchos: self.nave.desvia_los_tiros(),
            sucesos: &mut self.sucesos,
        });
        self.tiros_enemigos
            .retirar_si(|punto| arena.es_tierra(punto));
        let volvio = arena.volvio_al_riel();
        if arena.viene_por_el_riel() {
            self.silos.dejar_pasar(velocidad, delta);
        }
        if self.sucesos.contains(&Suceso::JefeAparece) {
            self.puntos_del_sector = self.puntaje.actual();
        }
        if self.sucesos.contains(&Suceso::ArenaAbierta) {
            self.silos.vaciar();
            self.amenazas.despejar();
        }
        self.recolectables.abrir_el_campo(!volvio);
        if termino {
            self.arena = None;
            self.nave.inclinar(0.0);
        }
    }

    pub(super) fn rozar_el_aire(&mut self, delta: f32) {
        let en_sacacorchos = matches!(self.nave.maniobra(), Some(Maniobra::Sacacorchos { .. }));
        if en_sacacorchos {
            self.efectos.trazar_el_sacacorchos(
                self.nave.transformacion(),
                self.aeronave.ficha().planta.puntas,
                delta,
            );
        } else if self.nave.esta_derrapando() {
            self.efectos.chispear(self.nave.posicion().extend(0.0));
        }
    }

    pub(super) fn desviar_los_tiros(&mut self) {
        if !self.nave.desvia_los_tiros() {
            return;
        }
        let centro = self.nave.posicion().extend(0.0);
        for lugar in self.tiros_enemigos.desviar(centro, RADIO_DEL_DESVIO) {
            self.efectos.rebotar(lugar);
            self.sucesos.push(Suceso::TiroDesviado);
        }
    }

    pub(super) fn anotar_la_arena_en(&self, interfaz: &mut Interfaz, intensidad: f32) {
        let Some(arena) = &self.arena else {
            return;
        };
        let fijado = self.arsenal.carga().fijado().map(|blanco| blanco.centro);
        interfaz.radar = arena.radar(fijado);
        if let Some(lugar) = arena.aviso_trasero() {
            interfaz.retaguardia = intensidad;
            interfaz.lado_de_retaguardia = (lugar.x / ANCHO_DEL_AVISO).clamp(-1.0, 1.0);
        }
    }
}
