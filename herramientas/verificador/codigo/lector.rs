pub struct Lector {
    caracteres: Vec<char>,
    posicion: usize,
    linea: usize,
}

impl Lector {
    pub fn nuevo(texto: &str) -> Self {
        Self {
            caracteres: texto.chars().collect(),
            posicion: 0,
            linea: 1,
        }
    }

    pub fn linea(&self) -> usize {
        self.linea
    }

    pub fn actual(&self) -> Option<char> {
        self.ver(0)
    }

    pub fn ver(&self, desplazamiento: usize) -> Option<char> {
        self.caracteres.get(self.posicion + desplazamiento).copied()
    }

    pub fn ver_anterior(&self) -> Option<char> {
        self.posicion
            .checked_sub(1)
            .and_then(|indice| self.caracteres.get(indice).copied())
    }

    pub fn empieza_con(&self, patron: &str) -> bool {
        patron
            .chars()
            .enumerate()
            .all(|(indice, caracter)| self.ver(indice) == Some(caracter))
    }

    pub fn avanzar(&mut self, cantidad: usize) {
        for _ in 0..cantidad {
            let Some(caracter) = self.actual() else {
                return;
            };
            if caracter == '\n' {
                self.linea += 1;
            }
            self.posicion += 1;
        }
    }

    pub fn avanzar_hasta_incluir(&mut self, patron: &str) {
        while self.actual().is_some() && !self.empieza_con(patron) {
            self.avanzar(1);
        }
        self.avanzar(patron.chars().count());
    }

    pub fn avanzar_hasta_fin_de_linea(&mut self) {
        while self.actual().is_some_and(|caracter| caracter != '\n') {
            self.avanzar(1);
        }
    }
}
