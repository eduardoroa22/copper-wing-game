use glam::Vec3;

use super::ficha::{Asiento, Ficha, Giro, Helice, Lanzadera, Montura, Motor, Planta};
use crate::juego::armas::{Pieza, TipoDeCanion, TipoDeMisil};

const TEAL: [f32; 3] = [0.1, 0.78, 0.7];
const AMBAR: [f32; 3] = [0.95, 0.45, 0.12];
const AGUA: [f32; 3] = [0.25, 0.6, 1.0];

const fn en(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const fn motor(lugar: Vec3, tamanio: f32, color: [f32; 3]) -> Motor {
    Motor {
        lugar,
        tamanio,
        color,
    }
}

const fn helice(lugar: Vec3, diametro: f32, giro: Giro) -> Helice {
    Helice {
        lugar,
        diametro,
        giro,
    }
}

pub const COBRE: Ficha = Ficha {
    nombre: "COBRE",
    oficio: "MOTOR DE TRACTOR",
    nivel: 0,
    precio: 0,
    modelo: "nave_cobre.glb",
    tamanio: 2.8,
    casco: 5,
    agilidad: 1.0,
    canion: TipoDeCanion::Laser,
    bocas: &[],
    montura: None,
    lanzaderas: &[Lanzadera {
        misil: TipoDeMisil::Buscador,
        puestos: &[en(0.33, -0.19, 0.08), en(-0.33, -0.19, 0.08)],
        recarga: 9.0,
    }],
    drones: 0,
    planta: Planta {
        motores: &[motor(en(0.0, -0.13, -0.42), 1.0, TEAL)],
        puntas: [en(0.495, -0.123, 0.03), en(-0.495, -0.123, 0.03)],
        chimenea: en(-0.03, 0.27, 0.17),
    },
    helices: &[],
    asiento: None,
    puesto_de_brujula: None,
};

pub const COLIBRI: Ficha = Ficha {
    nombre: "COLIBRÍ",
    oficio: "MOTOCULTOR",
    nivel: 1,
    precio: 40,
    modelo: "nave_colibri.glb",
    tamanio: 3.1,
    casco: 4,
    agilidad: 1.3,
    canion: TipoDeCanion::Ametralladora,
    bocas: &[en(0.29, -0.075, 0.26), en(-0.29, -0.075, 0.26)],
    montura: Some(Montura {
        pieza: Pieza::Ametralladora,
        lugares: &[en(0.29, -0.06, 0.16), en(-0.29, -0.06, 0.16)],
        tamanio: 0.17,
    }),
    lanzaderas: &[Lanzadera {
        misil: TipoDeMisil::Buscador,
        puestos: &[en(0.19, -0.075, 0.12), en(-0.19, -0.075, 0.12)],
        recarga: 7.0,
    }],
    drones: 1,
    planta: Planta {
        motores: &[
            motor(en(0.414, -0.01, 0.08), 0.42, TEAL),
            motor(en(-0.414, -0.01, 0.08), 0.42, TEAL),
        ],
        puntas: [en(0.49, 0.0, 0.1), en(-0.49, 0.0, 0.1)],
        chimenea: en(0.14, -0.08, 0.24),
    },
    helices: &[
        helice(en(0.414, -0.01, 0.185), 0.115, Giro::DeFrente),
        helice(en(-0.414, -0.01, 0.185), 0.115, Giro::DeFrente),
    ],
    asiento: Some(Asiento {
        lugar: en(0.0, 0.065, 0.045),
        tamanio: 0.37,
    }),
    puesto_de_brujula: Some(en(0.0, 0.1, -0.2)),
};

pub const AVISPA: Ficha = Ficha {
    nombre: "AVISPA",
    oficio: "AVIONETA DE SIEMBRA",
    nivel: 1,
    precio: 55,
    modelo: "nave_avispa.glb",
    tamanio: 3.7,
    casco: 4,
    agilidad: 1.1,
    canion: TipoDeCanion::DobleAmetralladora,
    bocas: &[en(0.41, -0.115, 0.28), en(-0.41, -0.115, 0.28)],
    montura: Some(Montura {
        pieza: Pieza::Ametralladora,
        lugares: &[en(0.41, -0.11, 0.16), en(-0.41, -0.11, 0.16)],
        tamanio: 0.17,
    }),
    lanzaderas: &[Lanzadera {
        misil: TipoDeMisil::Enjambre,
        puestos: &[
            en(0.16, -0.1, 0.15),
            en(-0.16, -0.1, 0.15),
            en(0.23, -0.1, 0.15),
            en(-0.23, -0.1, 0.15),
            en(0.3, -0.1, 0.15),
            en(-0.3, -0.1, 0.15),
        ],
        recarga: 14.0,
    }],
    drones: 0,
    planta: Planta {
        motores: &[
            motor(en(0.1, -0.07, 0.22), 0.2, AMBAR),
            motor(en(-0.1, -0.07, 0.22), 0.2, AMBAR),
        ],
        puntas: [en(0.49, 0.17, 0.12), en(-0.49, 0.17, 0.12)],
        chimenea: en(0.1, -0.07, 0.2),
    },
    helices: &[helice(en(0.0, -0.005, 0.365), 0.34, Giro::DeFrente)],
    asiento: Some(Asiento {
        lugar: en(0.0, 0.074, 0.07),
        tamanio: 0.3,
    }),
    puesto_de_brujula: Some(en(0.0, 0.11, -0.12)),
};

pub const COBRE_DOBLE: Ficha = Ficha {
    nombre: "COBRE DOBLE",
    oficio: "DOS MOTORES DE TRACTOR",
    nivel: 2,
    precio: 120,
    modelo: "nave_cobre_doble.glb",
    tamanio: 3.5,
    casco: 7,
    agilidad: 1.05,
    canion: TipoDeCanion::LaserGemelo,
    bocas: &[en(0.4, -0.07, 0.2), en(-0.4, -0.07, 0.2)],
    montura: None,
    lanzaderas: &[Lanzadera {
        misil: TipoDeMisil::Buscador,
        puestos: &[
            en(0.22, -0.12, 0.08),
            en(-0.22, -0.12, 0.08),
            en(0.33, -0.11, 0.06),
            en(-0.33, -0.11, 0.06),
        ],
        recarga: 8.0,
    }],
    drones: 1,
    planta: Planta {
        motores: &[
            motor(en(0.148, -0.03, -0.37), 0.72, TEAL),
            motor(en(-0.148, -0.03, -0.37), 0.72, TEAL),
        ],
        puntas: [en(0.49, -0.065, 0.06), en(-0.49, -0.065, 0.06)],
        chimenea: en(0.1, 0.07, 0.26),
    },
    helices: &[],
    asiento: None,
    puesto_de_brujula: Some(en(0.0, 0.11, -0.065)),
};

pub const BUEY: Ficha = Ficha {
    nombre: "BUEY",
    oficio: "TRACTOR DE ORUGAS",
    nivel: 2,
    precio: 140,
    modelo: "nave_buey.glb",
    tamanio: 3.7,
    casco: 9,
    agilidad: 0.78,
    canion: TipoDeCanion::Remachador,
    bocas: &[en(0.2, 0.07, 0.44), en(-0.2, 0.07, 0.44)],
    montura: Some(Montura {
        pieza: Pieza::Remachador,
        lugares: &[en(0.2, 0.055, 0.28), en(-0.2, 0.055, 0.28)],
        tamanio: 0.25,
    }),
    lanzaderas: &[Lanzadera {
        misil: TipoDeMisil::Trueno,
        puestos: &[en(0.46, -0.09, -0.02), en(-0.46, -0.09, -0.02)],
        recarga: 11.0,
    }],
    drones: 2,
    planta: Planta {
        motores: &[motor(en(0.0, -0.12, -0.3), 0.85, AMBAR)],
        puntas: [en(0.49, -0.01, 0.0), en(-0.49, -0.01, 0.0)],
        chimenea: en(-0.148, 0.22, -0.09),
    },
    helices: &[
        helice(en(0.338, 0.03, 0.02), 0.105, Giro::Tumbado),
        helice(en(-0.338, 0.03, 0.02), 0.105, Giro::Tumbado),
    ],
    asiento: None,
    puesto_de_brujula: Some(en(0.0, 0.2, 0.02)),
};

pub const LIBELULA: Ficha = Ficha {
    nombre: "LIBÉLULA",
    oficio: "BRAZO DE RIEGO",
    nivel: 3,
    precio: 240,
    modelo: "nave_libelula.glb",
    tamanio: 4.6,
    casco: 6,
    agilidad: 1.2,
    canion: TipoDeCanion::Rayo,
    bocas: &[en(0.0, -0.09, 0.41)],
    montura: None,
    lanzaderas: &[Lanzadera {
        misil: TipoDeMisil::Racimo,
        puestos: &[
            en(0.17, -0.055, 0.12),
            en(-0.17, -0.055, 0.12),
            en(0.3, -0.05, 0.12),
            en(-0.3, -0.05, 0.12),
        ],
        recarga: 10.0,
    }],
    drones: 2,
    planta: Planta {
        motores: &[
            motor(en(0.1, -0.02, 0.05), 0.3, AGUA),
            motor(en(-0.1, -0.02, 0.05), 0.3, AGUA),
            motor(en(0.0, 0.0, -0.4), 0.24, AGUA),
        ],
        puntas: [en(0.49, 0.13, 0.12), en(-0.49, 0.13, 0.12)],
        chimenea: en(0.0, 0.07, 0.05),
    },
    helices: &[],
    asiento: None,
    puesto_de_brujula: Some(en(0.0, 0.09, 0.14)),
};

pub const CONDOR: Ficha = Ficha {
    nombre: "CÓNDOR",
    oficio: "COSECHADORA RESCATADA",
    nivel: 3,
    precio: 320,
    modelo: "nave_condor.glb",
    tamanio: 4.6,
    casco: 8,
    agilidad: 1.15,
    canion: TipoDeCanion::LaserTriple,
    bocas: &[
        en(0.24, -0.045, 0.17),
        en(-0.24, -0.045, 0.17),
        en(0.0, -0.06, 0.3),
    ],
    montura: None,
    lanzaderas: &[
        Lanzadera {
            misil: TipoDeMisil::Trueno,
            puestos: &[en(0.15, -0.085, 0.03), en(-0.15, -0.085, 0.03)],
            recarga: 12.0,
        },
        Lanzadera {
            misil: TipoDeMisil::Enjambre,
            puestos: &[
                en(0.25, -0.055, 0.05),
                en(-0.25, -0.055, 0.05),
                en(0.31, -0.05, 0.03),
                en(-0.31, -0.05, 0.03),
                en(0.37, -0.045, 0.01),
                en(-0.37, -0.045, 0.01),
            ],
            recarga: 10.0,
        },
    ],
    drones: 3,
    planta: Planta {
        motores: &[
            motor(en(0.068, -0.062, -0.27), 0.42, TEAL),
            motor(en(-0.068, -0.062, -0.27), 0.42, TEAL),
            motor(en(0.0, -0.062, -0.28), 0.5, TEAL),
        ],
        puntas: [en(0.5, 0.0, -0.06), en(-0.5, 0.0, -0.06)],
        chimenea: en(0.0, 0.04, -0.2),
    },
    helices: &[],
    asiento: None,
    puesto_de_brujula: Some(en(0.0, 0.09, -0.09)),
};
