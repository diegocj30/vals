//! Las acciones: la unica tabla entre las teclas y botones y lo que hacen.
//!
//! Antes cada escena miraba teclas y botones a su manera: el circulo era
//! "reintentar" en el KO y "salir" en la tienda, el triangulo era ESC fuera del
//! combate, y la ayuda de cada pantalla decidia por su cuenta si hablaba de
//! teclas o de botones. El resultado era una ayuda que decia "Z" con el mando
//! en la mano y una R sin equivalente en el mando.
//!
//! Aqui hay dos clases de acciones, y la diferencia importa:
//!
//! - **Las de menu** (`Accion`): aceptar, atras, pausa... Son fijas, como en
//!   cualquier juego: el boton de abajo acepta aunque se haya movido el salto,
//!   y asi nunca te quedas sin poder salir de un menu.
//! - **Las de juego** (`Juego`): disparar, saltar, dash, parry, super, focus.
//!   Son las que se pueden cambiar (`Controles`), y las que llegan a la
//!   simulacion como `InputFrame`. Moverse no se cambia: flechas y WASD, stick
//!   y cruceta.
//!
//! Y se recuerda **con que se jugo lo ultimo** (`Dispositivo`): toda ayuda en
//! pantalla sale de `Nombres`, que habla del teclado, del mando o de la
//! pantalla tactil segun eso, y lo dice con el dibujo de cada boton (ver
//! `glifos`). La pantalla tactil no tiene teclas que cambiar: sus dedos se
//! convierten en estas mismas acciones en `tactil`.

use macroquad::prelude::{KeyCode, Vec2, get_last_key_pressed, is_key_down, is_key_pressed};
use vals_core::InputFrame;

use crate::glifos::{self, Boton, Dir, Forma, Trozo, txg};
use crate::idioma::{Texto, tx};
use crate::mando::{self, Mando, boton};
use crate::tactil::Tactil;

/// Con que se esta jugando.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dispositivo {
    Teclado,
    Mando,
    Tactil,
}

/// Con que se jugo lo ultimo, visto lo que ha pasado este frame.
///
/// Gana el ultimo que se toco. Enchufar un mando cuenta como tocarlo —es lo
/// que se espera al conectarlo con el juego abierto—, y desenchufarlo devuelve
/// la ayuda al teclado. Con la pantalla tactil no hay nada que desenchufar.
pub fn ultimo_usado(
    antes: Dispositivo,
    tecla: bool,
    boton: bool,
    dedo: bool,
    conectado: bool,
) -> Dispositivo {
    if dedo {
        Dispositivo::Tactil
    } else if boton {
        Dispositivo::Mando
    } else if tecla || antes == Dispositivo::Mando && !conectado {
        Dispositivo::Teclado
    } else {
        antes
    }
}

/// Lo que se hace en los menus y entre partidas. Fijo, no se cambia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    Aceptar,
    Atras,
    /// La R de toda la vida, y Select en el mando.
    Reintentar,
    /// ESC y Start: en un baile o un paseo abre el entreacto; en el titulo,
    /// las opciones.
    Pausa,
    Arriba,
    Abajo,
    Izquierda,
    Derecha,
    /// Volver a andar un paseo ya andado, desde la pista.
    Pasear,
    /// Abrir y cerrar el libro de baile, desde el titulo. En el KO de un
    /// baile, practicar la figura en que se ha caido, que es cosa del libro.
    Libro,
    /// Volver a ver el prologo, desde el titulo. Es el mismo boton secundario
    /// que pasear en la pista.
    Historia,
    /// Volver a ver el final, desde el titulo, cuando ya se ha ganado. Es el
    /// boton del super, como la historia es el del dash.
    Final,
    /// Toda la noche, desde el titulo, cuando ya se ha ganado todo. Es el
    /// gatillo de disparar, que en el titulo no hace nada.
    Noche,
    /// Los primeros pasos, desde el titulo.
    Pasos,
}

impl Accion {
    /// Las teclas. La primera es la que se nombra en pantalla.
    pub fn teclas(self) -> &'static [KeyCode] {
        use KeyCode::*;
        match self {
            Accion::Aceptar => &[Z, Enter, Space],
            Accion::Atras => &[Escape, Backspace],
            Accion::Reintentar => &[R],
            Accion::Pausa => &[Escape, P],
            Accion::Arriba => &[Up, W],
            Accion::Abajo => &[Down, S],
            Accion::Izquierda => &[Left, A],
            Accion::Derecha => &[Right, D],
            Accion::Pasear | Accion::Historia => &[X],
            Accion::Libro => &[L],
            Accion::Final => &[V],
            Accion::Noche => &[N],
            Accion::Pasos => &[C],
        }
    }

    /// Los botones crudos del mando.
    pub fn botones(self) -> u32 {
        match self {
            Accion::Aceptar => boton::SUR,
            Accion::Atras => boton::ESTE,
            Accion::Reintentar => boton::SELECT,
            Accion::Pausa => boton::START,
            Accion::Arriba => boton::ARRIBA,
            Accion::Abajo => boton::ABAJO,
            Accion::Izquierda => boton::IZQUIERDA,
            Accion::Derecha => boton::DERECHA,
            Accion::Pasear | Accion::Historia => boton::OESTE,
            // El gatillo de focus, que en el titulo no hace nada.
            Accion::Libro => boton::L1,
            Accion::Final => boton::NORTE,
            Accion::Noche => boton::R1,
            // Reintentar, que en el titulo no hay que.
            Accion::Pasos => boton::SELECT,
        }
    }
}

/// Lo que se hace bailando. Esto si se cambia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Juego {
    Disparar,
    Saltar,
    Dash,
    Parry,
    Super,
    Focus,
}

impl Juego {
    pub const TODAS: [Juego; 6] = [
        Juego::Disparar,
        Juego::Saltar,
        Juego::Dash,
        Juego::Parry,
        Juego::Super,
        Juego::Focus,
    ];

    /// El bit que le llega a la simulacion.
    pub fn bit(self) -> u16 {
        match self {
            Juego::Disparar => InputFrame::SHOOT,
            Juego::Saltar => InputFrame::JUMP,
            Juego::Dash => InputFrame::DASH,
            Juego::Parry => InputFrame::PARRY,
            Juego::Super => InputFrame::SUPER,
            Juego::Focus => InputFrame::FOCUS,
        }
    }

    /// Como se llama en el guardado. No se traduce nunca: es formato, no
    /// texto.
    fn clave(self) -> &'static str {
        match self {
            Juego::Disparar => "disparar",
            Juego::Saltar => "saltar",
            Juego::Dash => "dash",
            Juego::Parry => "parry",
            Juego::Super => "super",
            Juego::Focus => "focus",
        }
    }

    /// Como se llama en pantalla.
    pub fn nombre(self) -> &'static str {
        tx(match self {
            Juego::Disparar => Texto::Disparar,
            Juego::Saltar => Texto::Saltar,
            Juego::Dash => Texto::Dash,
            Juego::Parry => Texto::Parry,
            Juego::Super => Texto::Super,
            Juego::Focus => Texto::Focus,
        })
    }
}

/// Lo que se ensena de una accion sin tecla. No pasa con lo de serie.
const NADA: &str = "-";

/// El nombre en pantalla de una tecla, en el idioma de ahora. Los de `TECLAS`
/// son tambien los del guardado, asi que no se tocan: se traducen aqui, al
/// ensenarlos. Los que no estan se dicen igual en los dos.
fn en_pantalla(n: &'static str) -> &'static str {
    let t = match n {
        "ESPACIO" => Texto::Espacio,
        "SHIFT DCHO" => Texto::ShiftDcho,
        "CTRL DCHO" => Texto::CtrlDcho,
        "INTRO" => Texto::Intro,
        "BORRAR" => Texto::Borrar,
        _ => return n,
    };
    tx(t)
}

/// Las teclas que se pueden dar a una accion de juego, con su nombre en
/// pantalla y en el guardado.
///
/// Las que faltan faltan a proposito: flechas y WASD mueven, ESC y P pausan,
/// R reintenta, M quita el sonido, T para el trazo, y las F son de depurar.
/// Darle una de esas a disparar haria dos cosas a la vez. Los nombres no
/// pueden llevar `;`, `=` ni `+`, que son los separadores del guardado.
///
/// El sitio en la lista es el bit de la mascara (`Controles::teclado`), asi
/// que caben 64; el guardado va por nombre y no por sitio.
const TECLAS: [(KeyCode, &str); 37] = [
    // El espacio el primero: entre las de una accion se ensena la primera de
    // la lista, y el super es "ESPACIO" aunque la V tambien valga.
    (KeyCode::Space, "ESPACIO"),
    (KeyCode::Z, "Z"),
    (KeyCode::X, "X"),
    (KeyCode::C, "C"),
    (KeyCode::V, "V"),
    (KeyCode::B, "B"),
    (KeyCode::N, "N"),
    (KeyCode::Q, "Q"),
    (KeyCode::E, "E"),
    (KeyCode::Y, "Y"),
    (KeyCode::U, "U"),
    (KeyCode::I, "I"),
    (KeyCode::O, "O"),
    (KeyCode::F, "F"),
    (KeyCode::G, "G"),
    (KeyCode::H, "H"),
    (KeyCode::J, "J"),
    (KeyCode::K, "K"),
    (KeyCode::L, "L"),
    (KeyCode::Key0, "0"),
    (KeyCode::Key1, "1"),
    (KeyCode::Key2, "2"),
    (KeyCode::Key3, "3"),
    (KeyCode::Key4, "4"),
    (KeyCode::Key5, "5"),
    (KeyCode::Key6, "6"),
    (KeyCode::Key7, "7"),
    (KeyCode::Key8, "8"),
    (KeyCode::Key9, "9"),
    (KeyCode::LeftShift, "SHIFT"),
    (KeyCode::RightShift, "SHIFT DCHO"),
    (KeyCode::LeftControl, "CTRL"),
    (KeyCode::RightControl, "CTRL DCHO"),
    (KeyCode::LeftAlt, "ALT"),
    (KeyCode::RightAlt, "ALT GR"),
    (KeyCode::Tab, "TAB"),
    (KeyCode::Enter, "INTRO"),
];

/// Los botones que se pueden dar a una accion de juego. Start y Select son
/// de la pausa y del reintento, y la cruceta mueve.
const BOTONES_LIBRES: u32 = boton::SUR
    | boton::ESTE
    | boton::OESTE
    | boton::NORTE
    | boton::L1
    | boton::R1
    | boton::L2
    | boton::R2
    | boton::L3
    | boton::R3;

/// El bit de una tecla en las mascaras del teclado, si se puede asignar.
pub fn bit_tecla(k: KeyCode) -> Option<u64> {
    TECLAS.iter().position(|(t, _)| *t == k).map(|i| 1 << i)
}

/// El bit de un boton crudo en las mascaras del mando, si se puede asignar.
/// Si se pulsan dos a la vez, cuenta el primero.
pub fn bit_boton(nuevos: u32) -> Option<u64> {
    let libres = nuevos & BOTONES_LIBRES;
    (libres != 0).then(|| 1 << libres.trailing_zeros())
}

/// Como se dibuja una tecla cualquiera, de las asignables o de las fijas de
/// los menus: las flechas con su flecha y las demas con su nombre.
fn glifo_tecla(k: KeyCode) -> Boton {
    Boton::Tecla(en_pantalla(match k {
        KeyCode::Up => return Boton::Flecha(Dir::Arriba),
        KeyCode::Down => return Boton::Flecha(Dir::Abajo),
        KeyCode::Left => return Boton::Flecha(Dir::Izquierda),
        KeyCode::Right => return Boton::Flecha(Dir::Derecha),
        KeyCode::Escape => "ESC",
        KeyCode::Backspace => "BORRAR",
        KeyCode::R => "R",
        KeyCode::P => "P",
        KeyCode::L => "L",
        _ => TECLAS.iter().find(|(t, _)| *t == k).map_or("?", |(_, n)| n),
    }))
}

/// Como se dibuja un boton crudo en este mando. Si `bit` lleva varios, el
/// primero. El sitio en `mando::NOMBRES` dice que clase de boton es, y el
/// nombre, lo que lleva escrito.
fn glifo_boton(bit: u32, playstation: bool) -> Boton {
    const CARA: [Forma; 4] = [
        Forma::Cruz,
        Forma::Circulo,
        Forma::Cuadrado,
        Forma::Triangulo,
    ];
    const CRUCETA: [Dir; 4] = [Dir::Arriba, Dir::Abajo, Dir::Izquierda, Dir::Derecha];
    let i = bit.trailing_zeros() as usize % mando::NOMBRES.len();
    let (ps, xbox) = mando::NOMBRES[i];
    let nombre = if playstation { ps } else { xbox };
    match i {
        0..=3 if playstation => Boton::Ps(CARA[i]),
        0..=3 => Boton::Xbox(xbox),
        4..=7 => Boton::Hombro(nombre),
        10 | 11 => Boton::Stick(nombre, None),
        12..=15 => Boton::Cruceta(Some(CRUCETA[i - 12])),
        _ => Boton::Pastilla(nombre),
    }
}

/// Como se dibuja una accion de menu en la pantalla tactil: volver y la pausa
/// tienen su boton, pasear el suyo cuando sale, y todo lo demas es tocar.
fn glifo_tactil(a: Accion) -> Boton {
    match a {
        Accion::Atras => Boton::Volver,
        Accion::Pausa => Boton::Pausa,
        Accion::Pasear => Boton::Toque(tx(Texto::TocaPasear)),
        _ => Boton::Dedo,
    }
}

/// Las acciones de juego, cada una con sus teclas y sus botones.
///
/// Son **mascaras**: una accion puede tener varias (disparar va en R1 y R2, el
/// super en ESPACIO y V), y asi asignar, quitar y guardar es lo mismo en el
/// teclado que en el mando.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controles {
    /// Por accion, los bits de `TECLAS`.
    pub teclado: [u64; 6],
    /// Por accion, los botones crudos de `mando::boton`.
    pub mando: [u64; 6],
}

impl Default for Controles {
    fn default() -> Self {
        let t = |ks: &[KeyCode]| {
            ks.iter()
                .filter_map(|k| bit_tecla(*k))
                .fold(0, |a, b| a | b)
        };
        Self {
            // El salto del teclado es la K, y ademas arriba (ver
            // `del_teclado`): en el suelo arriba no mueve.
            teclado: [
                t(&[KeyCode::Z]),
                t(&[KeyCode::K]),
                t(&[KeyCode::X]),
                t(&[KeyCode::C]),
                t(&[KeyCode::Space, KeyCode::V]),
                t(&[KeyCode::LeftShift, KeyCode::RightShift]),
            ],
            // Disparar en el gatillo: se mantiene con el indice y el pulgar
            // queda libre para saltar, que va en el boton de abajo.
            mando: [
                (boton::R1 | boton::R2) as u64,
                boton::SUR as u64,
                boton::OESTE as u64,
                boton::ESTE as u64,
                boton::NORTE as u64,
                (boton::L1 | boton::L2) as u64,
            ],
        }
    }
}

impl Controles {
    pub fn de(&mut self, d: Dispositivo) -> &mut [u64; 6] {
        match d {
            Dispositivo::Teclado => &mut self.teclado,
            Dispositivo::Mando => &mut self.mando,
            Dispositivo::Tactil => unreachable!("lo tactil no se cambia"),
        }
    }

    /// Le da `bit` a la accion `j`, y solo ese.
    ///
    /// Si otra accion lo tenia, lo pierde; y si se queda sin nada, se lleva
    /// lo que tenia `j`. Es decir: **se intercambian**. Es lo que menos
    /// sorprende, y sobre todo no deja nunca una accion sin tecla, que con el
    /// parry significa no poder jugar.
    pub fn asignar(&mut self, d: Dispositivo, j: Juego, bit: u64) {
        let m = self.de(d);
        let viejo = m[j as usize];
        for (i, otra) in m.iter_mut().enumerate() {
            if i != j as usize && *otra & bit != 0 {
                *otra &= !bit;
                if *otra == 0 {
                    *otra = viejo & !bit;
                }
            }
        }
        m[j as usize] = bit;
    }

    /// Los de serie, solo los de un aparato.
    pub fn restaurar(&mut self, d: Dispositivo) {
        *self.de(d) = *Self::default().de(d);
    }

    /// Lo que mandan las teclas apretadas. `abajo` dice si una tecla esta
    /// apretada: es `is_key_down`, y en los tests, lo que haga falta.
    pub fn del_teclado(&self, abajo: impl Fn(KeyCode) -> bool) -> InputFrame {
        let algo = |a: Accion| a.teclas().iter().any(|k| abajo(*k));
        let mut f = InputFrame::NONE;
        f.set(InputFrame::UP, algo(Accion::Arriba));
        f.set(InputFrame::DOWN, algo(Accion::Abajo));
        f.set(InputFrame::LEFT, algo(Accion::Izquierda));
        f.set(InputFrame::RIGHT, algo(Accion::Derecha));
        for j in Juego::TODAS {
            let m = self.teclado[j as usize];
            let apretada = TECLAS
                .iter()
                .enumerate()
                .any(|(i, (k, _))| m & (1 << i) != 0 && abajo(*k));
            f.set(j.bit(), apretada);
        }
        // El salto reutiliza arriba: en el modo con gravedad el eje vertical no
        // mueve, asi que la tecla queda libre para lo que toca en un
        // plataformas. Con el mando no, que alli arriba en diagonal saltaba
        // sin querer.
        if algo(Accion::Arriba) {
            f.set(InputFrame::JUMP, true);
        }
        f
    }

    /// Lo que mandan los botones crudos apretados.
    pub fn del_mando(&self, crudo: u32) -> InputFrame {
        let mut f = InputFrame::NONE;
        let algo = |a: Accion| crudo & a.botones() != 0;
        f.set(InputFrame::UP, algo(Accion::Arriba));
        f.set(InputFrame::DOWN, algo(Accion::Abajo));
        f.set(InputFrame::LEFT, algo(Accion::Izquierda));
        f.set(InputFrame::RIGHT, algo(Accion::Derecha));
        for j in Juego::TODAS {
            f.set(j.bit(), self.mando[j as usize] & crudo as u64 != 0);
        }
        f
    }

    /// Lo que tiene la accion `j` en el aparato `d`, para dibujarlo: la
    /// primera de sus teclas o botones, que es la que se ensena.
    pub fn glifo(&self, d: Dispositivo, j: Juego, playstation: bool) -> Vec<Trozo> {
        let b = match d {
            Dispositivo::Teclado => {
                let m = self.teclado[j as usize];
                TECLAS
                    .iter()
                    .enumerate()
                    .find(|(i, _)| m & (1 << i) != 0)
                    .map(|(_, (_, n))| Boton::Tecla(en_pantalla(n)))
            }
            Dispositivo::Mando => {
                let m = self.mando[j as usize] as u32;
                (m != 0).then(|| glifo_boton(m, playstation))
            }
            Dispositivo::Tactil => Some(Boton::Toque(j.nombre())),
        };
        b.map_or_else(|| glifos::txt(NADA), glifos::boton)
    }

    /// Lo que se guarda: `teclado.disparar=Z`, `mando.super=3+5`... Solo lo
    /// que no es de serie, para que un guardado sin cambios se escriba igual
    /// que antes de que hubiera controles.
    pub fn a_texto(&self) -> Vec<String> {
        let serie = Self::default();
        let mut out = Vec::new();
        for j in Juego::TODAS {
            let i = j as usize;
            if self.teclado[i] != serie.teclado[i] {
                let nombres: Vec<&str> = TECLAS
                    .iter()
                    .enumerate()
                    .filter(|(b, _)| self.teclado[i] & (1 << b) != 0)
                    .map(|(_, (_, n))| *n)
                    .collect();
                out.push(format!("teclado.{}={}", j.clave(), nombres.join("+")));
            }
            if self.mando[i] != serie.mando[i] {
                let bits: Vec<String> = (0..17)
                    .filter(|b| self.mando[i] & (1 << b) != 0)
                    .map(|b| b.to_string())
                    .collect();
                out.push(format!("mando.{}={}", j.clave(), bits.join("+")));
            }
        }
        out
    }

    /// Lee una entrada de `a_texto`. Devuelve si era suya.
    ///
    /// Lo que no se entiende se ignora y deja lo de serie: un nombre de tecla
    /// de otra version, un boton que no se puede asignar, un guardado tocado a
    /// mano. Mejor jugar con lo de serie que quedarse sin parry.
    pub fn leer(&mut self, clave: &str, valor: &str) -> bool {
        let Some((aparato, accion)) = clave.split_once('.') else {
            return false;
        };
        let Some(j) = Juego::TODAS.into_iter().find(|j| j.clave() == accion) else {
            return false;
        };
        let mascara = match aparato {
            "teclado" => valor
                .split('+')
                .filter_map(|n| TECLAS.iter().position(|(_, t)| *t == n))
                .fold(0u64, |m, i| m | 1 << i),
            "mando" => valor
                .split('+')
                .filter_map(|n| n.parse::<u32>().ok())
                .filter(|b| *b < 17 && BOTONES_LIBRES & (1 << b) != 0)
                .fold(0u64, |m, b| m | 1 << b),
            _ => return false,
        };
        if mascara != 0 {
            let d = if aparato == "teclado" {
                Dispositivo::Teclado
            } else {
                Dispositivo::Mando
            };
            self.de(d)[j as usize] = mascara;
        }
        true
    }
}

/// Todos los botones que salen en pantalla, en el aparato que se este usando.
///
/// Se monta una vez por frame y se pasa a quien dibuja ayuda: es **el unico
/// sitio** que decide si se ensena la Z o la cruz, y por eso ya no puede
/// pasar que el menu hable del mando y el KO del teclado. Cada uno es un
/// trozo de linea (`glifos`), casi siempre un boton solo, que va al hueco de
/// su plantilla.
#[derive(Clone, Debug)]
pub struct Nombres {
    pub aceptar: Vec<Trozo>,
    pub atras: Vec<Trozo>,
    pub reintentar: Vec<Trozo>,
    pub pausa: Vec<Trozo>,
    pub pasear: Vec<Trozo>,
    pub libro: Vec<Trozo>,
    pub historia: Vec<Trozo>,
    pub el_final: Vec<Trozo>,
    pub noche: Vec<Trozo>,
    pub pasos: Vec<Trozo>,
    pub mover: Vec<Trozo>,
    pub arriba: Vec<Trozo>,
    pub disparar: Vec<Trozo>,
    pub saltar: Vec<Trozo>,
    pub dash: Vec<Trozo>,
    pub parry: Vec<Trozo>,
    pub super_: Vec<Trozo>,
    pub focus: Vec<Trozo>,
}

impl Nombres {
    pub fn de(d: Dispositivo, playstation: bool, c: &Controles) -> Self {
        let accion = |a: Accion| {
            glifos::boton(match d {
                Dispositivo::Teclado => glifo_tecla(a.teclas()[0]),
                Dispositivo::Mando => glifo_boton(a.botones(), playstation),
                Dispositivo::Tactil => glifo_tactil(a),
            })
        };
        let juego = |j: Juego| c.glifo(d, j, playstation);
        let teclado = d == Dispositivo::Teclado;
        let tactil = d == Dispositivo::Tactil;
        // El stick que mueve es el izquierdo, y lleva su nombre dentro: un
        // circulo vacio, al lado del de PlayStation, se confundia con el.
        // En la pantalla no tiene nombre: es el que aparece bajo el pulgar.
        let stick = if tactil {
            ""
        } else if playstation {
            "L"
        } else {
            "LS"
        };
        let arriba = glifos::boton(if teclado {
            Boton::Flecha(Dir::Arriba)
        } else {
            Boton::Stick(stick, Some(Dir::Arriba))
        });
        Self {
            aceptar: accion(Accion::Aceptar),
            atras: accion(Accion::Atras),
            reintentar: accion(Accion::Reintentar),
            pausa: accion(Accion::Pausa),
            pasear: accion(Accion::Pasear),
            libro: accion(Accion::Libro),
            historia: accion(Accion::Historia),
            el_final: accion(Accion::Final),
            noche: accion(Accion::Noche),
            pasos: accion(Accion::Pasos),
            // La barra se lee igual en los dos idiomas.
            mover: if teclado {
                glifos::boton(Boton::Flechas)
            } else if tactil {
                glifos::boton(Boton::Stick(stick, None))
            } else {
                glifos::rellenar(
                    "{} / {}",
                    &[
                        &glifos::boton(Boton::Stick(stick, None)),
                        &glifos::boton(Boton::Cruceta(None)),
                    ],
                )
            },
            saltar: if teclado {
                txg(Texto::ArribaO, &[&arriba, &juego(Juego::Saltar)])
            } else {
                juego(Juego::Saltar)
            },
            arriba,
            disparar: juego(Juego::Disparar),
            dash: juego(Juego::Dash),
            parry: juego(Juego::Parry),
            super_: juego(Juego::Super),
            focus: juego(Juego::Focus),
        }
    }
}

/// El teclado, el mando y la pantalla juntos, y con cual se jugo lo ultimo.
pub struct Entrada {
    pub mando: Mando,
    pub tactil: Tactil,
    pub ultimo: Dispositivo,
    /// La tecla que se acaba de pulsar, si alguna. Para cambiar controles.
    tecla: Option<KeyCode>,
}

impl Entrada {
    pub fn new() -> Self {
        Self {
            mando: Mando::new(),
            tactil: Tactil::default(),
            ultimo: Dispositivo::Teclado,
            tecla: None,
        }
    }

    /// Una vez por frame, antes de leer nada.
    pub fn actualizar(&mut self) {
        self.mando.actualizar();
        self.tactil.actualizar();
        self.tecla = get_last_key_pressed();
        self.ultimo = ultimo_usado(
            self.ultimo,
            self.tecla.is_some(),
            self.mando.algo_pulsado() || self.mando.recien_conectado(),
            self.tactil.algo(),
            self.mando.conectado(),
        );
    }

    /// Si se acaba de pulsar una accion de menu, con lo que sea.
    pub fn pulsado(&self, a: Accion) -> bool {
        a.teclas().iter().any(|k| is_key_pressed(*k))
            || self.mando.pulsado(a.botones())
            || self.tactil.pulsado(a)
    }

    /// Si se acaba de pulsar cualquier cosa.
    pub fn algo(&self) -> bool {
        self.tecla.is_some() || self.mando.algo_pulsado() || self.tactil.algo()
    }

    /// Donde se ha tocado la pantalla este frame, en las listas (ver
    /// `tactil::Modo::Lista`).
    pub fn toque(&self) -> Option<Vec2> {
        self.tactil.toque()
    }

    pub fn tecla(&self) -> Option<KeyCode> {
        self.tecla
    }

    /// Lo que le llega a la simulacion. Teclado y mando se suman en vez de
    /// elegir uno: soltar el mando a media partida no rompe nada. La pantalla
    /// solo cuenta si es lo ultimo que se ha tocado: el disparo que se queda
    /// puesto no puede seguir disparando con el teclado en la mano.
    pub fn juego(&self, c: &Controles) -> InputFrame {
        let dedos = if self.ultimo == Dispositivo::Tactil {
            self.tactil.bits()
        } else {
            0
        };
        InputFrame::from_bits(
            c.del_teclado(is_key_down).bits() | c.del_mando(self.mando.crudo()).bits() | dedos,
        )
    }

    pub fn nombres(&self, c: &Controles) -> Nombres {
        Nombres::de(self.ultimo, self.mando.playstation(), c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_acciones_de_menu_tienen_tecla_y_boton() {
        assert!(Accion::Aceptar.teclas().contains(&KeyCode::Z));
        assert_eq!(Accion::Pausa.botones(), boton::START);
        assert_eq!(Accion::Reintentar.botones(), boton::SELECT);
        assert_eq!(Accion::Reintentar.teclas(), &[KeyCode::R]);
        // Ninguna tecla de menu se puede dar a una accion de juego: haria dos
        // cosas a la vez.
        for a in [
            Accion::Atras,
            Accion::Reintentar,
            Accion::Pausa,
            Accion::Arriba,
        ] {
            for k in a.teclas() {
                assert_eq!(bit_tecla(*k), None, "{k:?}");
            }
        }
        assert_eq!(bit_boton(boton::START | boton::ARRIBA), None);
    }

    #[test]
    fn lo_de_serie_llega_a_la_simulacion() {
        let c = Controles::default();
        let f = c.del_teclado(|k| k == KeyCode::V || k == KeyCode::Left);
        assert!(f.is_down(InputFrame::SUPER) && f.is_down(InputFrame::LEFT));
        assert!(!f.is_down(InputFrame::SHOOT));
        // Arriba salta en el teclado.
        assert!(c.del_teclado(|k| k == KeyCode::W).is_down(InputFrame::JUMP));
        let f = c.del_mando(boton::R2 | boton::SUR | boton::DERECHA);
        assert!(f.is_down(InputFrame::SHOOT) && f.is_down(InputFrame::JUMP));
        assert!(f.is_down(InputFrame::RIGHT) && !f.is_down(InputFrame::PARRY));
        // Start y Select no son de la partida.
        assert_eq!(c.del_mando(boton::START | boton::SELECT).bits(), 0);
    }

    #[test]
    fn se_juega_con_lo_ultimo_que_se_toco() {
        use Dispositivo::*;
        assert_eq!(ultimo_usado(Teclado, false, true, false, true), Mando);
        assert_eq!(ultimo_usado(Mando, true, false, false, true), Teclado);
        assert_eq!(
            ultimo_usado(Mando, false, false, false, true),
            Mando,
            "sin nada, igual"
        );
        assert_eq!(
            ultimo_usado(Mando, false, false, false, false),
            Teclado,
            "desenchufado"
        );
        assert_eq!(ultimo_usado(Mando, false, false, true, true), Tactil);
        assert_eq!(
            ultimo_usado(Tactil, false, false, false, false),
            Tactil,
            "sin mando no se vuelve al teclado"
        );
        assert_eq!(ultimo_usado(Tactil, true, false, false, false), Teclado);
        // Y los nombres siguen al aparato.
        let c = Controles::default();
        let b = glifos::boton;
        let tecla = Nombres::de(Teclado, true, &c);
        assert_eq!(tecla.reintentar, b(Boton::Tecla("R")));
        assert_eq!(tecla.parry, b(Boton::Tecla("C")));
        assert_eq!(tecla.pausa, b(Boton::Tecla("ESC")));
        assert_eq!(tecla.mover, b(Boton::Flechas));
        let xbox = Nombres::de(Mando, false, &c);
        assert_eq!(xbox.reintentar, b(Boton::Pastilla("View")));
        assert_eq!(xbox.saltar, b(Boton::Xbox("A")));
        assert_eq!(xbox.disparar, b(Boton::Hombro("RB")));
        let ps = Nombres::de(Mando, true, &c);
        assert_eq!(ps.pausa, b(Boton::Pastilla("Options")));
        assert_eq!(ps.parry, b(Boton::Ps(Forma::Circulo)));
        assert_eq!(ps.aceptar, b(Boton::Ps(Forma::Cruz)));
        // En la pantalla, cada accion es su boton, y aceptar es tocar.
        let dedo = Nombres::de(Tactil, false, &c);
        assert_eq!(dedo.aceptar, b(Boton::Dedo));
        assert_eq!(dedo.atras, b(Boton::Volver));
        assert_eq!(dedo.pausa, b(Boton::Pausa));
        assert_eq!(dedo.parry, b(Boton::Toque("Parry")));
        assert_eq!(dedo.saltar, b(Boton::Toque("Saltar")));
    }

    #[test]
    fn asignar_una_tecla_ocupada_las_intercambia() {
        let mut c = Controles::default();
        let x = bit_tecla(KeyCode::X).unwrap();
        // El dash tenia la X: al darsela a disparar, el dash se queda la Z.
        c.asignar(Dispositivo::Teclado, Juego::Disparar, x);
        let tecla = |n| glifos::boton(Boton::Tecla(n));
        assert_eq!(
            c.glifo(Dispositivo::Teclado, Juego::Disparar, false),
            tecla("X")
        );
        assert_eq!(
            c.glifo(Dispositivo::Teclado, Juego::Dash, false),
            tecla("Z")
        );
        // Si la otra tenia dos, solo pierde esa y no se lleva nada.
        let v = bit_tecla(KeyCode::V).unwrap();
        c.asignar(Dispositivo::Teclado, Juego::Parry, v);
        assert_eq!(
            c.glifo(Dispositivo::Teclado, Juego::Super, false),
            tecla("ESPACIO")
        );

        assert_eq!(c.teclado[Juego::Super as usize].count_ones(), 1);
        // Nunca hay una tecla en dos sitios ni una accion sin nada.
        let todas = c.teclado.iter().fold(0, |a, m| {
            assert!(*m != 0);
            assert_eq!(a & m, 0);
            a | m
        });
        assert!(todas != 0);
        // Con el mando igual.
        c.asignar(Dispositivo::Mando, Juego::Parry, boton::R2 as u64);
        assert_eq!(c.mando[Juego::Disparar as usize], boton::R1 as u64);
        c.restaurar(Dispositivo::Mando);
        assert_eq!(c.mando, Controles::default().mando);
        assert_ne!(
            c.teclado,
            Controles::default().teclado,
            "el teclado no se toca"
        );
    }

    #[test]
    fn los_controles_se_guardan_y_se_leen() {
        let mut c = Controles::default();
        assert!(c.a_texto().is_empty(), "lo de serie no se escribe");
        c.asignar(
            Dispositivo::Teclado,
            Juego::Focus,
            bit_tecla(KeyCode::J).unwrap(),
        );
        c.asignar(Dispositivo::Mando, Juego::Super, boton::L3 as u64);
        let mut leido = Controles::default();
        for e in c.a_texto() {
            let (k, v) = e.split_once('=').unwrap();
            assert!(leido.leer(k, v));
        }
        assert_eq!(leido, c);
        // Lo que no se entiende deja lo de serie.
        let mut raro = Controles::default();
        assert!(raro.leer("teclado.parry", "TECLA DEL FUTURO"));
        assert!(raro.leer("mando.parry", "9"), "Start no se puede asignar");
        assert!(!raro.leer("raton.parry", "1"));
        assert_eq!(raro, Controles::default());
    }
}
