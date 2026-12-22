//! El libro de baile: lo que queda apuntado de cada intento.
//!
//! Son tres cosas y van juntas porque son la misma informacion vista desde
//! tres sitios:
//!
//! - **Las marcas**: el mejor tiempo y la mejor nota de cada baile y de cada
//!   paseo, cuantas veces se ha intentado, en que figura se cae y cuanto se
//!   lleva jugado. Van en el guardado.
//! - **La tarjeta de resultado**, al ganar un baile o llegar a la puerta de un
//!   paseo. Es la de Cuphead, impresa como una tarjeta de baile, con la nota
//!   estampada encima.
//! - **La pagina del libro**, que se abre desde el menu. Desde ella se elige
//!   una figura de un baile ya pisado y se practica sola (ver
//!   `World::practicar`). La practica no apunta nada: ni marcas, ni golpes,
//!   ni tiempo jugado.
//!
//! La nota se calcula en `vals_core::nota`, sin ventana y con sus tests; aqui
//! solo se apunta y se pinta. Nada de esto toca la simulacion: se lee de los
//! `Events`, que no entran en la huella.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use macroquad::prelude::*;
use vals_core::boss::BossDef;
use vals_core::nota::{self, Marcador, Nota};
use vals_core::paseo::{PaseoDef, VISTA_W};
use vals_core::{ARENA_H, ARENA_W, TICK_HZ};
use vals_core::{Dificultad, Events, World};

use crate::acciones::{Accion, Entrada, Nombres};
use crate::carton;
use crate::draw::{Layout, fade, paspartu};
use crate::fuentes::{self, Cara};
use crate::glifos;
use crate::guardado::Guardado;
use crate::idioma::{Texto, nombre, tx};
use crate::jefes;
use crate::luz::{draw_circle, draw_circle_lines};
use crate::paleta::{self, PAPEL, TINTA, TINTA_TENUE};

/// Todo lo que se lee en pantalla, junto: los textos estan en `idioma`, y
/// aqui los que llevan algo de logica (plurales, huecos).
mod textos {
    use vals_core::nota::Nota;

    use crate::glifos::{Trozo, txg};
    use crate::idioma::{Texto, tx, txf};

    pub fn volver(ok: &[Trozo], otra: &[Trozo]) -> Vec<Trozo> {
        txg(Texto::TarjetaVolver, &[ok, otra])
    }
    pub fn volver_al_libro(ok: &[Trozo], otra: &[Trozo]) -> Vec<Trozo> {
        txg(Texto::PracticaVolver, &[ok, otra])
    }
    pub fn practicar(mover: &[Trozo], ok: &[Trozo], figura: &str) -> Vec<Trozo> {
        txg(Texto::Practicar, &[mover, ok, &crate::glifos::txt(figura)])
    }
    pub fn seguir(ok: &[Trozo]) -> Vec<Trozo> {
        txg(Texto::Seguir, &[ok])
    }
    pub fn intentos(n: u32) -> String {
        txf(
            if n == 1 {
                Texto::Intento
            } else {
                Texto::Intentos
            },
            &[&n],
        )
    }
    pub fn mejor(t: &str) -> String {
        txf(Texto::Mejor, &[&t])
    }
    pub fn donde_caes(figura: &str, n: u32) -> String {
        txf(Texto::DondeCaes, &[&figura, &n])
    }
    pub fn jugado(t: &str) -> String {
        txf(Texto::Jugado, &[&t])
    }
    pub fn cerrar(atras: &[Trozo]) -> Vec<Trozo> {
        txg(Texto::CerrarLibro, &[atras])
    }
    /// Lo que hace el publico con cada nota.
    pub fn publico(n: Nota) -> &'static str {
        tx(match n {
            Nota::APlus => Texto::Ovacion,
            Nota::A => Texto::Repitan,
            Nota::B => Texto::Aplausos,
            Nota::C => Texto::Palmas,
            Nota::D => Texto::Silbidos,
        })
    }
}

/// La tinta de los sellos: el rojo de un tampon de goma. Es la misma en todos
/// los bailes a proposito: la mostaza del charleston sobre el papel no se lee.
const ROJO: Color = color_u8!(158, 40, 44, 255);

/// Ticks minimos que se ve la tarjeta del paseo antes de poder saltarla, y los
/// que tarda en seguir sola. Seguir sola es lo de siempre: el paseo lleva al
/// baile sin pedir permiso, y la tarjeta no puede convertirse en un peaje.
pub const LEER: u64 = 90;
pub const TARJETA_PASEO: u64 = 330;

/// Lo apuntado de un baile o de un paseo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marca {
    pub intentos: u32,
    /// El mejor tiempo ganado, en ticks.
    pub mejor: Option<u64>,
    pub nota: Option<Nota>,
    /// Golpes recibidos en cada figura. Un paseo tiene una sola.
    pub caidas: Vec<u32>,
    /// Si el mejor tiempo y la nota se sacaron en sencillo. Se dice en el
    /// libro, para que no pasen por los de la normal.
    pub sencillo: bool,
}

impl Marca {
    /// Apunta un intento ganado. **Solo mejora**: un tiempo peor o una nota
    /// peor no borran lo que habia. Devuelve si se ha batido una marca que ya
    /// existia (la primera vez no es un record, es la primera vez).
    ///
    /// Lo de la sencilla no pisa nunca lo de la normal, y lo de la normal pisa
    /// siempre lo de la sencilla, como si no hubiera nada: no se comparan
    /// tiempos de bailes que no duran lo mismo.
    pub fn mejorar(&mut self, ticks: u64, nota: Option<Nota>, sencillo: bool) -> (bool, bool) {
        if sencillo && !self.sencillo && self.mejor.is_some() {
            return (false, false);
        }
        if !sencillo && self.sencillo {
            (self.mejor, self.nota) = (None, None);
        }
        self.sencillo = sencillo;
        let tiempo = self.mejor.is_none_or(|t| ticks < t);
        let habia_tiempo = self.mejor.is_some();
        if tiempo {
            self.mejor = Some(ticks);
        }
        let mejor_nota = nota.is_some_and(|n| self.nota.is_none_or(|v| n > v));
        let habia_nota = self.nota.is_some();
        if mejor_nota {
            self.nota = nota;
        }
        (tiempo && habia_tiempo, mejor_nota && habia_nota)
    }

    /// La figura donde mas se cae y cuantas veces, si se ha caido alguna.
    fn peor_figura(&self) -> Option<(usize, u32)> {
        let (i, n) = self
            .caidas
            .iter()
            .enumerate()
            .max_by_key(|(i, n)| (**n, usize::MAX - i))?;
        (*n > 0).then_some((i, *n))
    }

    /// `nombre|i3|t4321|nB|c0.2.1|s`. Clave y valor y no posiciones: lo que se
    /// anada mas adelante entra sin romper lo guardado, y lo que no se conozca
    /// se ignora.
    fn a_texto(&self, nombre: &str) -> String {
        let mut s = nombre.replace('|', " ");
        let _ = write!(s, "|i{}", self.intentos);
        if let Some(t) = self.mejor {
            let _ = write!(s, "|t{t}");
        }
        if let Some(n) = self.nota {
            let _ = write!(s, "|n{}", n.letra());
        }
        if !self.caidas.is_empty() {
            let c: Vec<String> = self.caidas.iter().map(u32::to_string).collect();
            let _ = write!(s, "|c{}", c.join("."));
        }
        if self.sencillo {
            s.push_str("|s");
        }
        s
    }

    fn desde_texto(s: &str) -> Option<(String, Self)> {
        let mut trozos = s.split('|');
        let nombre = trozos.next().filter(|n| !n.is_empty())?.to_owned();
        let mut m = Self::default();
        for t in trozos {
            let Some((k, v)) = t.split_at_checked(1) else {
                continue;
            };
            // Un numero ilegible se queda en lo de serie: mejor perder una
            // marca que el guardado entero.
            match k {
                "i" => m.intentos = v.parse().unwrap_or(0),
                "t" => m.mejor = v.parse().ok(),
                "n" => m.nota = Nota::por_letra(v),
                "c" => m.caidas = v.split('.').map(|x| x.parse().unwrap_or(0)).collect(),
                "s" => m.sencillo = true,
                _ => {}
            }
        }
        Some((nombre, m))
    }
}

/// Todas las marcas, por nombre como el resto del guardado.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marcas {
    pub por_nombre: BTreeMap<String, Marca>,
    /// Ticks bailados o paseados, en total. Los menus no cuentan.
    pub jugado: u64,
}

impl Marcas {
    /// Empieza un intento de `nombre`, y lo cuenta.
    pub fn empezar(&mut self, nombre: &str) -> Intento {
        self.marca(nombre).intentos += 1;
        Intento {
            nombre: nombre.to_owned(),
            ..Default::default()
        }
    }

    pub fn nota(&self, nombre: &str) -> Option<Nota> {
        self.por_nombre.get(nombre)?.nota
    }

    fn marca(&mut self, nombre: &str) -> &mut Marca {
        self.por_nombre.entry(nombre.to_owned()).or_default()
    }

    /// Una entrada del guardado por marca, sin el prefijo.
    pub(crate) fn lineas(&self) -> impl Iterator<Item = String> + '_ {
        self.por_nombre.iter().map(|(n, m)| m.a_texto(n))
    }

    pub(crate) fn leer(&mut self, linea: &str) {
        if let Some((n, m)) = Marca::desde_texto(linea) {
            self.por_nombre.insert(n, m);
        }
    }
}

/// El intento en curso: su marcador y, al acabar, su tarjeta.
#[derive(Default)]
pub struct Intento {
    nombre: String,
    pub marcador: Marcador,
    /// Saltado con F3. Se ve la tarjeta, pero no cuenta para las marcas: si
    /// no, el mejor tiempo de todos seria el de la trampa.
    pub trampa: bool,
    /// Una practica: lleva su marcador para la tarjeta, y nada mas.
    practica: bool,
    pub tarjeta: Option<Tarjeta>,
}

impl Intento {
    /// El intento de una practica. No pasa por `Marcas::empezar`: no es un
    /// intento del baile.
    pub fn de_practica() -> Self {
        Self {
            practica: true,
            ..Default::default()
        }
    }

    /// Un tick bailado: al marcador, al tiempo jugado y, si ha habido golpe, a
    /// la figura donde ha sido.
    pub fn apuntar(&mut self, marcas: &mut Marcas, e: &Events, figura: usize) {
        self.marcador.sumar(e);
        if self.practica {
            return;
        }
        marcas.jugado += 1;
        if e.player_died && !self.nombre.is_empty() {
            let c = &mut marcas.marca(&self.nombre).caidas;
            if c.len() <= figura {
                c.resize(figura + 1, 0);
            }
            c[figura] += 1;
        }
    }

    /// Baile ganado: su nota, sus marcas y su tarjeta.
    pub fn cerrar_baile(&mut self, marcas: &mut Marcas, d: Dificultad) {
        // Una figura sola no tiene par con el que ponerle nota.
        let n = (!self.practica).then(|| nota::nota_en(&self.marcador, nota::par(&self.nombre), d));
        self.cerrar(marcas, n, None, d == Dificultad::Sencillo);
    }

    /// Paseo andado hasta la puerta, con las fichas que son tuyas de las que
    /// tiene.
    pub fn cerrar_paseo(&mut self, marcas: &mut Marcas, fichas: (usize, usize), d: Dificultad) {
        self.cerrar(marcas, None, Some(fichas), d == Dificultad::Sencillo);
    }

    fn cerrar(
        &mut self,
        marcas: &mut Marcas,
        nota: Option<Nota>,
        fichas: Option<(usize, usize)>,
        sencillo: bool,
    ) {
        let (record, _) = if self.trampa || self.practica {
            (false, false)
        } else {
            marcas
                .marca(&self.nombre)
                .mejorar(self.marcador.ticks, nota, sencillo)
        };
        self.tarjeta = Some(Tarjeta {
            marcador: self.marcador,
            nota,
            record,
            fichas,
            sencillo,
            noche: self.nombre == vals_core::nota::NOCHE,
            practica: self.practica,
            desde: ahora(),
        });
    }
}

/// Lo que se ensena al acabar.
pub struct Tarjeta {
    marcador: Marcador,
    nota: Option<Nota>,
    /// Si se ha batido el mejor tiempo que habia.
    record: bool,
    fichas: Option<(usize, usize)>,
    /// Ganado en sencillo: lo dice debajo del titulo.
    sencillo: bool,
    /// La de toda la noche: otro titulo, y los bailes que lleva.
    noche: bool,
    /// La de una practica: otro titulo, y se vuelve al libro.
    practica: bool,
    /// Reloj de pared al ganar: la tarjeta se presenta sola, sin estado.
    desde: f64,
}

impl Tarjeta {
    fn edad(&self) -> f32 {
        (ahora() - self.desde) as f32
    }

    /// Si la del baile ya se ha leido lo bastante para dejar seguir. Sin esto,
    /// la Z que se lleva machacando para disparar se la saltaba sin verla.
    pub fn lista(&self) -> bool {
        self.edad() > jefes::CAIDA + 1.6
    }
}

/// El reloj de pared. El de miniquad y no `get_time`, que pide la ventana y
/// los tests no la tienen.
fn ahora() -> f64 {
    macroquad::miniquad::date::now()
}

/// Minutos y segundos, con la decima: "1:42.3".
pub(crate) fn reloj(ticks: u64) -> String {
    let hz = u64::from(TICK_HZ);
    let s = ticks / hz;
    format!("{}:{:02}.{}", s / 60, s % 60, ticks % hz * 10 / hz)
}

/// El tiempo jugado, en horas y minutos.
pub(crate) fn horas(ticks: u64) -> String {
    let min = ticks / u64::from(TICK_HZ) / 60;
    match min / 60 {
        0 => format!("{min} min"),
        h => format!("{h} h {:02} min", min % 60),
    }
}

/// Un sello de tampon con la nota: dos aros y la letra, en rojo.
///
/// `fondo` lo hace macizo, rojo con la letra en papel, para cuando no se
/// estampa sobre papel (en el mapa va sobre la tarima). `golpe` es de 0 a 1 lo que lleva de
/// caer: llega grande y transparente y se aplasta en su sitio, que es lo que
/// hace que se lea como un golpe de tampon y no como un texto que aparece.
pub fn sello(c: Vec2, r: f32, n: Nota, fondo: bool, golpe: f32) {
    if golpe <= 0.0 {
        return;
    }
    let k = 1.0 - golpe.min(1.0);
    let r = r * (1.0 + 1.4 * k * k);
    let a = golpe.min(1.0);
    let letra = n.letra();
    if fondo {
        // Sobre la tarima, macizo: un aro fino no se leeria a este tamano.
        draw_circle(c.x, c.y, r + 1.5, fade(TINTA, a));
        draw_circle(c.x, c.y, r, fade(ROJO, a));
        draw_circle_lines(c.x, c.y, r * 0.8, 1.0, fade(PAPEL, a * 0.8));
        let tam = r * if letra.len() > 1 { 1.0 } else { 1.25 };
        fuentes::centrado(
            letra,
            c.x,
            c.y + tam * 0.36,
            tam,
            Cara::Cuerpo,
            fade(PAPEL, a),
        );
        return;
    }
    draw_circle_lines(c.x, c.y, r * 0.92, r * 0.11, fade(ROJO, a * 0.9));
    draw_circle_lines(c.x, c.y, r * 0.72, r * 0.04, fade(ROJO, a * 0.8));
    let tam = r * if letra.len() > 1 { 0.95 } else { 1.15 };
    // Dos pasadas separadas: la tinta de un tampon carga, y la Barlow sola a
    // este tamano quedaba fina.
    for dx in [0.0, r * 0.03] {
        fuentes::centrado(
            letra,
            c.x + dx,
            c.y + tam * 0.36,
            tam,
            Cara::Cuerpo,
            fade(ROJO, a),
        );
    }
}

/// Una tarjeta de papel con su titulo y filas de "nombre ..... valor".
/// Devuelve la `y` de debajo de la ultima fila. Todo en unidades de lamina.
fn tarjeta(l: &Layout, r: Rect, titulo: &str, sub: &str, filas: &[(&str, String)], a: f32) -> f32 {
    let p = |x: f32, y: f32| l.to_screen(x, y);
    let (o, w, h) = (p(r.x, r.y), l.len(r.w), l.len(r.h));
    draw_rectangle(
        o.x + l.len(6.0),
        o.y + l.len(6.0),
        w,
        h,
        fade(TINTA, a * 0.45),
    );
    draw_rectangle(o.x, o.y, w, h, fade(PAPEL, a));
    draw_rectangle_lines(o.x, o.y, w, h, l.len(3.0), fade(TINTA, a));
    let m = l.len(7.0);
    draw_rectangle_lines(
        o.x + m,
        o.y + m,
        w - 2.0 * m,
        h - 2.0 * m,
        l.len(1.0),
        fade(TINTA, a * 0.6),
    );

    let cx = r.x + r.w * 0.5;
    let s = p(cx, r.y + 42.0);
    carton::gordo(titulo, s.x, s.y, l.len(24.0), l.len(0.45), fade(TINTA, a));
    let mut y = r.y + 52.0;
    if !sub.is_empty() {
        let s = p(cx, y + 14.0);
        fuentes::centrado(
            sub,
            s.x,
            s.y,
            l.len(14.0),
            Cara::Cuerpo,
            fade(TINTA_TENUE, a),
        );
        y += 18.0;
    }
    let (i, d) = (p(r.x + 30.0, y + 6.0), p(r.x + r.w - 30.0, y + 6.0));
    draw_line(i.x, i.y, d.x, d.y, l.len(1.5), fade(TINTA, a));
    y += 44.0;
    // Las filas ocupan la izquierda: la derecha es del sello.
    let fin = r.x + if filas.len() > 3 { 250.0 } else { r.w - 40.0 };
    for (nombre, valor) in filas {
        let s = p(r.x + 34.0, y);
        fuentes::texto(nombre, s.x, s.y, l.len(19.0), Cara::Cuerpo, fade(TINTA, a));
        let ancho_n = fuentes::medir(nombre, l.len(19.0), Cara::Cuerpo).width;
        let ancho_v = fuentes::medir(valor, l.len(19.0), Cara::Cuerpo).width;
        // Los puntos de un programa de mano, del nombre al valor.
        let (x0, x1) = (
            s.x + ancho_n + l.len(8.0),
            p(fin, y).x - ancho_v - l.len(8.0),
        );
        let mut x = x0;
        while x < x1 {
            draw_circle(x, s.y - l.len(3.0), l.len(1.0), fade(TINTA_TENUE, a));
            x += l.len(7.0);
        }
        let s = p(fin, y);
        fuentes::derecha(valor, s.x, s.y, l.len(19.0), Cara::Cuerpo, fade(TINTA, a));
        y += 36.0;
    }
    y
}

/// La tarjeta de un baile ganado, encima del sello de victoria. Espera a que
/// el sello este puesto, y la nota se estampa un momento despues: primero se
/// leen las cuentas y luego cae el veredicto, como en Cuphead.
pub fn tarjeta_de_baile(t: &Tarjeta, l: &Layout, teclas: &Nombres) {
    let edad = t.edad() - jefes::CAIDA;
    let a = jefes::suave(jefes::tramo(edad, 0.3, 0.7));
    if a <= 0.0 {
        return;
    }
    let r = Rect::new(110.0, 300.0 + 20.0 * (1.0 - a), 420.0, 300.0);
    let m = &t.marcador;
    let mut tiempo = reloj(m.ticks);
    if t.record {
        tiempo = format!("{}  {tiempo}", tx(Texto::Record));
    }
    let mut filas = vec![
        (tx(Texto::Tiempo), tiempo),
        (tx(Texto::Golpes), m.golpes.to_string()),
        (tx(Texto::Parries), m.parries.to_string()),
        (tx(Texto::Supers), m.supers.to_string()),
    ];
    let mut titulo = tx(Texto::TarjetaDeBaile);
    if t.noche {
        let n = vals_core::boss::BAILES;
        filas.insert(1, (tx(Texto::BailesFila), format!("{n} / {n}")));
        titulo = tx(Texto::TarjetaDeLaNoche);
    }
    if t.practica {
        titulo = tx(Texto::FiguraSuperada);
    }
    let sub = if t.sencillo {
        tx(Texto::EnSencillo)
    } else {
        ""
    };
    tarjeta(l, r, titulo, sub, &filas, a);
    if let Some(n) = t.nota {
        let c = l.to_screen(r.x + 345.0, r.y + 165.0);
        sello(c, l.len(52.0), n, false, jefes::tramo(edad, 1.1, 1.3));
        let k = jefes::tramo(edad, 1.4, 1.8);
        let s = l.to_screen(r.x + 345.0, r.y + 240.0);
        let tam = l.len(15.0);
        fuentes::centrado(
            textos::publico(n),
            s.x,
            s.y,
            tam,
            Cara::Cuerpo,
            fade(ROJO, k),
        );
    }
    if t.lista() {
        let s = l.to_screen(r.x + r.w * 0.5, r.y + r.h - 22.0);
        let ayuda = if t.practica {
            textos::volver_al_libro(&teclas.aceptar, &teclas.reintentar)
        } else {
            textos::volver(&teclas.aceptar, &teclas.reintentar)
        };
        glifos::encajado(
            &ayuda,
            s.x,
            s.y,
            l.len(15.0),
            l.len(r.w - 24.0),
            TINTA_TENUE,
        );
    }
}

/// La tarjeta de la puerta de un paseo: menos cosas, y sin nota.
pub fn tarjeta_de_paseo(t: &Tarjeta, nombre: &str, l: &Layout, teclas: &Nombres) {
    let edad = t.edad();
    let a = jefes::suave(jefes::tramo(edad, 0.2, 0.6));
    if a <= 0.0 {
        return;
    }
    let (w, h) = (380.0, 260.0);
    let r = Rect::new((VISTA_W - w) * 0.5, 120.0 + 16.0 * (1.0 - a), w, h);
    let m = &t.marcador;
    let mut tiempo = reloj(m.ticks);
    if t.record {
        tiempo = format!("{}  {tiempo}", tx(Texto::Record));
    }
    let (tuyas, total) = t.fichas.unwrap_or_default();
    let filas = [
        (tx(Texto::Tiempo), tiempo),
        (tx(Texto::FichasFila), format!("{tuyas} / {total}")),
        (tx(Texto::Golpes), m.golpes.to_string()),
    ];
    let mut sub = tx(Texto::HastaLaPuerta).to_owned();
    if t.sencillo {
        sub = format!("{sub} - {}", tx(Texto::EnSencillo));
    }
    let y = tarjeta(l, r, nombre, &sub, &filas, a);
    if edad > LEER as f32 / TICK_HZ as f32 {
        let s = l.to_screen(r.x + w * 0.5, y + 2.0);
        let ayuda = textos::seguir(&teclas.aceptar);
        glifos::centrado(&ayuda, s.x, s.y, l.len(15.0), TINTA_TENUE);
    }
}

/// Donde empiezan las columnas de golpes de cada baile, y lo que ocupa cada
/// una con su hueco.
const COLUMNAS: f32 = 470.0;
const COLUMNA: f32 = 30.0;

/// Lo alto de cada fila de bailes. Se aprietan para que quepa lo que haya:
/// con cuatro bailes van a 92, y con el quinto ya no cabian.
fn fila_de_baile(bailes: usize) -> f32 {
    (390.0 / bailes.max(1) as f32).min(92.0)
}

/// Cuantas figuras se pueden practicar de cada baile: todas las de los que ya
/// se han pisado, ganados o solo intentados, y ninguna de los demas. Lo que
/// no se ha visto no se ensaya: seria hacerse el spoiler.
pub fn practicables(g: &Guardado, bailes: &[BossDef]) -> Vec<usize> {
    bailes
        .iter()
        .map(|d| {
            let intentado = g
                .marcas
                .por_nombre
                .get(&d.name)
                .is_some_and(|m| m.intentos > 0);
            if g.tiene(&d.name) || intentado {
                d.phases.len()
            } else {
                0
            }
        })
        .collect()
}

/// La figura en que se ha caido, para practicarla desde el KO. Solo en un
/// baile de los de siempre: toda la noche no se practica por figuras, y una
/// practica ya se reintenta a si misma.
pub fn practica_tras_caer(w: &World) -> Option<Eleccion> {
    (w.defeat && !w.noche && !w.practica).then_some(Eleccion {
        baile: w.baile,
        figura: w.boss.phase,
    })
}

/// La figura elegida en el libro para practicarla.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Eleccion {
    pub baile: usize,
    pub figura: usize,
}

impl Eleccion {
    /// Se mueve `dy` bailes y `dx` figuras sin salirse de lo que se puede
    /// practicar (`figuras`, de `practicables`). Si la de ahora no se puede,
    /// salta al primer baile que si. Sin ninguno, devuelve `false`.
    fn mover(&mut self, figuras: &[usize], dy: i32, dx: i32) -> bool {
        let abiertos: Vec<usize> = (0..figuras.len()).filter(|&i| figuras[i] > 0).collect();
        if abiertos.is_empty() {
            return false;
        }
        let k = match abiertos.iter().position(|&i| i == self.baile) {
            Some(k) => (k as i32 + dy).clamp(0, abiertos.len() as i32 - 1) as usize,
            None => 0,
        };
        self.baile = abiertos[k];
        let n = figuras[self.baile] as i32;
        self.figura = (self.figura as i32 + dx).clamp(0, n - 1) as usize;
        true
    }

    /// Las teclas, el mando y el dedo en el libro: arriba y abajo cambian de
    /// baile, los lados de figura, y aceptar la empieza. Con el dedo, tocar
    /// una columna la elige y tocar la elegida, o su boton de practicar, la
    /// empieza, como en la tienda.
    ///
    /// Devuelve la eleccion si hay que empezar a practicarla.
    pub fn entrada(&mut self, e: &Entrada, figuras: &[usize]) -> Option<Eleccion> {
        let eje = |menos, mas| i32::from(e.pulsado(mas)) - i32::from(e.pulsado(menos));
        let dy = eje(Accion::Arriba, Accion::Abajo);
        let dx = eje(Accion::Izquierda, Accion::Derecha);
        if !self.mover(figuras, dy, dx) {
            return None;
        }
        let toque = e.toque().map(|p| Layout::compute().to_world(p));
        if toque.is_some_and(|p| boton_practicar(*self, figuras.len()).contains(p)) {
            return Some(*self);
        }
        let tocada = toque
            .and_then(|p| figura_en(p, figuras.len()))
            .filter(|t| figuras.get(t.baile).is_some_and(|&n| t.figura < n));
        match tocada {
            Some(t) if t == *self => Some(t),
            Some(t) => {
                *self = t;
                None
            }
            None => e.pulsado(Accion::Aceptar).then_some(*self),
        }
    }
}

/// La columna de golpes que hay en `p`, en unidades de lamina: su baile y su
/// figura.
fn figura_en(p: Vec2, bailes: usize) -> Option<Eleccion> {
    let fila = fila_de_baile(bailes);
    let baile = ((p.y - 176.0) / fila).floor();
    let figura = ((p.x - COLUMNAS + 4.0) / COLUMNA).floor();
    (baile >= 0.0 && figura >= 0.0 && (baile as usize) < bailes).then_some(Eleccion {
        baile: baile as usize,
        figura: figura as usize,
    })
}

/// El boton de practicar la figura elegida, en unidades de lamina: en su
/// fila, a la izquierda de las columnas, donde no llega el texto del baile.
fn boton_practicar(e: Eleccion, bailes: usize) -> Rect {
    let y = 176.0 + e.baile as f32 * fila_de_baile(bailes);
    Rect::new(COLUMNAS - 104.0, y + 10.0, 94.0, 25.0)
}

/// El boton de practicar en `r` (unidades de lamina): un billete en la tinta
/// del baile, con su sombra, un "play" y la palabra. Late un poco, que es lo
/// que hay que tocar.
fn boton_de_practicar(l: &Layout, r: Rect, tinta: Color) {
    let alza = 1.5 * (1.0 + (get_time() as f32 * 4.0).sin());
    let o = l.to_screen(r.x + 3.0, r.y + 3.0);
    let (w, h) = (l.len(r.w), l.len(r.h));
    draw_rectangle(o.x, o.y, w, h, TINTA);
    let o = l.to_screen(r.x - alza, r.y - alza);
    draw_rectangle(o.x, o.y, w, h, tinta);
    draw_rectangle_lines(o.x, o.y, w, h, l.len(1.6).max(1.0), TINTA);
    // La letra, de papel en las tintas oscuras y de tinta en las claras.
    let letra = if 0.3 * tinta.r + 0.59 * tinta.g + 0.11 * tinta.b > 0.6 {
        TINTA
    } else {
        PAPEL
    };
    let c = l.to_screen(r.x - alza + 16.0, r.y - alza + r.h * 0.5);
    draw_triangle(
        c + vec2(-l.len(5.0), -l.len(6.0)),
        c + vec2(-l.len(5.0), l.len(6.0)),
        c + vec2(l.len(6.0), 0.0),
        letra,
    );
    let s = l.to_screen(r.x - alza + 28.0, r.y - alza + r.h * 0.5 + 5.5);
    let texto = tx(Texto::PracticarBoton);
    let tam = l.len(16.0);
    let tam = tam.min(tam * l.len(r.w - 34.0) / fuentes::medir(texto, tam, Cara::Cuerpo).width);
    fuentes::texto(texto, s.x, s.y, tam, Cara::Cuerpo, letra);
}

/// Un candado de tinta aguada con el centro del cuerpo en `c` (unidades de
/// lamina): lo que aun no se puede practicar.
fn candado(l: &Layout, c: Vec2) {
    let p = l.to_screen(c.x, c.y);
    draw_rectangle(
        p.x - l.len(7.0),
        p.y - l.len(5.0),
        l.len(14.0),
        l.len(11.0),
        TINTA_TENUE,
    );
    let a = l.to_screen(c.x, c.y - 5.0);
    draw_arc(
        a.x,
        a.y,
        24,
        l.len(4.5),
        180.0,
        l.len(2.0).max(1.0),
        180.0,
        TINTA_TENUE,
    );
}

/// La pagina del libro: cada baile con su sello, su mejor tiempo, sus
/// intentos y donde se cae; cada paseo con lo suyo; y el tiempo jugado.
///
/// Y es donde se practica, y tiene que verse: el sello de PRACTICAR arriba
/// con lo que hay que hacer, un triangulo de "play" sobre cada figura que se
/// puede bailar sola, un candado en los bailes aun no pisados y, con
/// `eleccion`, la figura elegida recuadrada y su boton de practicar.
pub fn pagina(
    l: &Layout,
    g: &Guardado,
    bailes: &[BossDef],
    paseos: &[PaseoDef],
    teclas: &Nombres,
    eleccion: Option<Eleccion>,
) {
    clear_background(PAPEL);
    let p = |x: f32, y: f32| l.to_screen(x, y);
    let o = p(0.0, 0.0);
    draw_rectangle(o.x, o.y, l.len(ARENA_W), l.len(ARENA_H), PAPEL);
    let a = p(20.0, 20.0);
    draw_rectangle_lines(
        a.x,
        a.y,
        l.len(600.0),
        l.len(760.0),
        l.len(1.2),
        TINTA_TENUE,
    );

    let s = p(320.0, 70.0);
    carton::gordo(tx(Texto::ElLibro), s.x, s.y, l.len(46.0), l.len(0.9), TINTA);
    let s = p(320.0, 95.0);
    fuentes::centrado(
        tx(Texto::Temporada),
        s.x,
        s.y,
        l.len(15.0),
        Cara::Cuerpo,
        TINTA_TENUE,
    );

    let seccion = |y: f32, titulo: &str| {
        let s = p(320.0, y);
        carton::gordo(titulo, s.x, s.y, l.len(19.0), l.len(0.35), TINTA);
        // Los filetes, hasta el titulo y no mas: "THE PROMENADES" no mide lo
        // que "LOS BAILES".
        let media = fuentes::medir(titulo, l.len(19.0), Cara::Titulo).width / l.len(1.0) * 0.5;
        let hueco = (media + 14.0).max(70.0);
        for (x0, x1) in [(50.0, 320.0 - hueco), (320.0 + hueco, 590.0)] {
            let (i, d) = (p(x0, y - 6.0), p(x1, y - 6.0));
            draw_line(i.x, i.y, d.x, d.y, l.len(1.0), TINTA);
        }
    };

    seccion(150.0, tx(Texto::LosBailes));
    let vacia = Marca::default();
    // Los paseos se aprietan como los bailes, a 40 como mucho. 488 es lo que
    // hay entre la primera fila de bailes y la ultima de paseos, menos los
    // titulos.
    let fila = fila_de_baile(bailes.len());
    let resto = 488.0 - bailes.len() as f32 * fila;
    let fila_paseo = (resto / paseos.len().saturating_sub(1).max(1) as f32).min(40.0);
    let abiertos = practicables(g, bailes);
    for (i, def) in bailes.iter().enumerate() {
        let y = 176.0 + i as f32 * fila;
        let m = g.marcas.por_nombre.get(&def.name).unwrap_or(&vacia);
        let abierto = abiertos.get(i).is_some_and(|&n| n > 0);
        let c = p(78.0, y + 34.0);
        match m.nota {
            Some(n) => sello(c, l.len(28.0), n, false, 1.0),
            None => draw_circle_lines(c.x, c.y, l.len(25.0), l.len(1.0), TINTA_TENUE),
        }
        let (tinta, _) = paleta::del_baile(i);
        let s = p(124.0, y + 26.0);
        // El nombre, con un filete en la tinta de su baile debajo. Aguado si
        // aun no se ha pisado.
        fuentes::texto(
            nombre(&def.name),
            s.x,
            s.y,
            l.len(27.0),
            Cara::Titulo,
            if abierto { TINTA } else { TINTA_TENUE },
        );
        let ancho = fuentes::medir(nombre(&def.name), l.len(27.0), Cara::Titulo).width;
        draw_line(
            s.x,
            s.y + l.len(5.0),
            s.x + ancho,
            s.y + l.len(5.0),
            l.len(2.5),
            tinta,
        );

        let resumen = match m.mejor {
            Some(t) if m.sencillo => format!(
                "{}   ·   {}   ·   {}",
                textos::mejor(&reloj(t)),
                textos::intentos(m.intentos),
                tx(Texto::EnSencillo)
            ),
            Some(t) => format!(
                "{}   ·   {}",
                textos::mejor(&reloj(t)),
                textos::intentos(m.intentos)
            ),
            None if m.intentos > 0 => textos::intentos(m.intentos),
            None => tx(Texto::SinBailar).to_owned(),
        };
        let s = p(124.0, y + 50.0);
        fuentes::texto(&resumen, s.x, s.y, l.len(16.0), Cara::Cuerpo, TINTA);
        let caes = match m.peor_figura() {
            Some((f, n)) => {
                let figura = def.phases.get(f).map_or("", |ph| nombre(&ph.name));
                textos::donde_caes(figura, n)
            }
            None if m.intentos > 0 => tx(Texto::SinCaidas).to_owned(),
            None => String::new(),
        };
        let s = p(124.0, y + 70.0);
        fuentes::texto(&caes, s.x, s.y, l.len(14.0), Cara::Cuerpo, TINTA_TENUE);
        if !abierto {
            // Lo que no se ha pisado no se ensaya: un candado y "aun no".
            candado(l, vec2(COLUMNAS + 14.0, y + 40.0));
            let s = p(COLUMNAS + 30.0, y + 45.0);
            fuentes::texto(
                tx(Texto::AunNo),
                s.x,
                s.y,
                l.len(15.0),
                Cara::Cuerpo,
                TINTA_TENUE,
            );
            continue;
        }
        caidas(l, m, def.phases.len(), vec2(COLUMNAS, y + 14.0));
        let elegida = eleccion.filter(|e| e.baile == i);
        // Un "play" sobre cada figura: cada columna se puede bailar sola.
        for f in 0..def.phases.len() {
            let x = COLUMNAS + f as f32 * COLUMNA + 11.0;
            let color = match elegida {
                Some(e) if e.figura == f => ROJO,
                _ => fade(tinta, 0.8),
            };
            let (a, b, c) = (
                p(x - 3.5, y + 3.0),
                p(x - 3.5, y + 11.0),
                p(x + 4.0, y + 7.0),
            );
            draw_triangle(a, b, c, color);
        }
        if let Some(e) = elegida {
            let c = p(COLUMNAS + e.figura as f32 * COLUMNA - 4.0, y);
            draw_rectangle_lines(c.x, c.y, l.len(30.0), l.len(78.0), l.len(2.0), ROJO);
            boton_de_practicar(l, boton_practicar(e, bailes.len()), tinta);
        }
    }

    let y0 = 176.0 + bailes.len() as f32 * fila + 22.0;
    seccion(y0, tx(Texto::LosPaseos));
    for (i, def) in paseos.iter().enumerate() {
        let y = y0 + 34.0 + i as f32 * fila_paseo;
        let m = g.marcas.por_nombre.get(&def.nombre).unwrap_or(&vacia);
        let s = p(60.0, y);
        fuentes::texto(
            nombre(&def.nombre),
            s.x,
            s.y,
            l.len(18.0),
            Cara::Cuerpo,
            TINTA,
        );
        let tuyas = (0..def.fichas.len())
            .filter(|k| g.tiene_ficha(&def.nombre, *k))
            .count();
        let detalle = match m.mejor {
            Some(t) => format!(
                "{}   ·   {} {tuyas}/{}   ·   {}",
                textos::mejor(&reloj(t)),
                tx(Texto::FichasFila).to_lowercase(),
                def.fichas.len(),
                textos::intentos(m.intentos)
            ),
            None if m.intentos > 0 => textos::intentos(m.intentos),
            None => tx(Texto::SinAndar).to_owned(),
        };
        let s = p(580.0, y);
        fuentes::derecha(&detalle, s.x, s.y, l.len(14.0), Cara::Cuerpo, TINTA_TENUE);
    }

    // Entre el subtitulo y los bailes, el sello de PRACTICAR y lo que hay que
    // hacer: abajo, con cinco paseos, no cabe. Sin nada practicable, el sello
    // sale aguado y dice como se abre.
    let figura = eleccion.and_then(|e| bailes.get(e.baile)?.phases.get(e.figura));
    let tinta = if figura.is_some() { ROJO } else { TINTA_TENUE };
    let sello = tx(Texto::PracticarSello);
    let tam = l.len(17.0);
    let ancho = fuentes::medir(sello, tam, Cara::Titulo).width / l.len(1.0) + 30.0;
    let (x0, y0) = (48.0, 108.0);
    let c = p(x0, y0);
    draw_rectangle(c.x, c.y, l.len(ancho), l.len(24.0), tinta);
    let c = p(x0 + 2.5, y0 + 2.5);
    draw_rectangle_lines(c.x, c.y, l.len(ancho - 5.0), l.len(19.0), l.len(1.0), PAPEL);
    let (a, b, c) = (
        p(x0 + 9.0, y0 + 7.0),
        p(x0 + 9.0, y0 + 17.0),
        p(x0 + 17.0, y0 + 12.0),
    );
    draw_triangle(a, b, c, PAPEL);
    let s = p(x0 + 22.0, y0 + 18.0);
    fuentes::texto(sello, s.x, s.y, tam, Cara::Titulo, PAPEL);
    let ayuda = match figura {
        Some(f) => textos::practicar(&teclas.mover, &teclas.aceptar, nombre(&f.name)),
        None => glifos::txt(tx(Texto::PracticarNada)),
    };
    let x = x0 + ancho + 12.0;
    let tam = glifos::encoger(&ayuda, l.len(14.0), l.len(592.0 - x));
    let s = p(x, y0 + 17.0);
    glifos::texto(&ayuda, s.x, s.y, tam, tinta);

    let s = p(48.0, 756.0);
    let jugado = textos::jugado(&horas(g.marcas.jugado));
    fuentes::texto(&jugado, s.x, s.y, l.len(15.0), Cara::Cuerpo, TINTA);
    let s = p(592.0, 756.0);
    let ayuda = textos::cerrar(&teclas.atras);
    glifos::derecha(&ayuda, s.x, s.y, l.len(15.0), TINTA_TENUE);

    paspartu(l);
}

/// Los golpes por figura, en columnas de tinta: donde se cae se ve de lejos,
/// sin leer numeros. La columna mas alta es la de la figura que mas cuesta.
fn caidas(l: &Layout, m: &Marca, figuras: usize, esquina: Vec2) {
    let max = m.caidas.iter().copied().max().unwrap_or(0).max(1) as f32;
    let (ancho, alto) = (22.0, 46.0);
    for f in 0..figuras {
        let n = m.caidas.get(f).copied().unwrap_or(0);
        let x = esquina.x + f as f32 * (ancho + 8.0);
        let h = alto * n as f32 / max;
        let base = l.to_screen(x, esquina.y + alto);
        let arriba = l.to_screen(x, esquina.y + alto - h);
        draw_rectangle(arriba.x, arriba.y, l.len(ancho), base.y - arriba.y, TINTA);
        draw_line(
            base.x - l.len(2.0),
            base.y,
            base.x + l.len(ancho + 2.0),
            base.y,
            l.len(1.0),
            TINTA,
        );
        let s = l.to_screen(x + ancho * 0.5, esquina.y + alto + 16.0);
        fuentes::centrado(
            &n.to_string(),
            s.x,
            s.y,
            l.len(13.0),
            Cara::Cuerpo,
            TINTA_TENUE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_marcas_solo_mejoran() {
        let mut m = Marca::default();
        // La primera vez se apunta, pero no es un record: no habia nada.
        assert_eq!(m.mejorar(5000, Some(Nota::C), false), (false, false));
        assert_eq!((m.mejor, m.nota), (Some(5000), Some(Nota::C)));
        // Peor en las dos: no se toca nada.
        assert_eq!(m.mejorar(6000, Some(Nota::D), false), (false, false));
        assert_eq!((m.mejor, m.nota), (Some(5000), Some(Nota::C)));
        // Mejor tiempo y peor nota: cada una por su lado.
        assert_eq!(m.mejorar(4000, Some(Nota::D), false), (true, false));
        assert_eq!((m.mejor, m.nota), (Some(4000), Some(Nota::C)));
        assert_eq!(m.mejorar(4500, Some(Nota::A), false), (false, true));
        assert_eq!((m.mejor, m.nota), (Some(4000), Some(Nota::A)));
        // Un paseo no trae nota y no borra la que hubiera.
        m.mejorar(9000, None, false);
        assert_eq!(m.nota, Some(Nota::A));
    }

    #[test]
    fn lo_de_la_sencilla_no_pasa_por_lo_de_la_normal() {
        let mut m = Marca::default();
        // La primera vez en sencillo: se apunta, y se dice.
        m.mejorar(5000, Some(Nota::B), true);
        assert!(m.sencillo);
        assert_eq!((m.mejor, m.nota), (Some(5000), Some(Nota::B)));
        // Una normal peor la pisa igual: es otra cosa, no un tiempo peor.
        assert_eq!(m.mejorar(9000, Some(Nota::C), false), (false, false));
        assert!(!m.sencillo);
        assert_eq!((m.mejor, m.nota), (Some(9000), Some(Nota::C)));
        // Y una sencilla mejor ya no toca lo de la normal.
        assert_eq!(m.mejorar(3000, Some(Nota::B), true), (false, false));
        assert_eq!(
            (m.mejor, m.nota, m.sencillo),
            (Some(9000), Some(Nota::C), false)
        );
        // La marca de sencillo se guarda y se vuelve a leer.
        let s = Marca {
            sencillo: true,
            ..m
        };
        let texto = s.a_texto("El Vals");
        assert!(texto.ends_with("|s"), "{texto}");
        assert_eq!(Marca::desde_texto(&texto), Some(("El Vals".into(), s)));
    }

    #[test]
    fn en_sencillo_la_tarjeta_no_pasa_de_b_y_lo_dice() {
        let mut marcas = Marcas::default();
        let mut i = marcas.empezar("El Vals");
        i.apuntar(&mut marcas, &Events::default(), 0);
        i.cerrar_baile(&mut marcas, Dificultad::Sencillo);
        assert!(i.tarjeta.as_ref().is_some_and(|t| t.sencillo));
        assert_eq!(marcas.nota("El Vals"), Some(Nota::B), "rapidisimo, pero B");
        assert!(marcas.por_nombre["El Vals"].sencillo);
    }

    #[test]
    fn se_apuntan_intentos_golpes_por_figura_y_tiempo() {
        let mut marcas = Marcas::default();
        let mut i = marcas.empezar("El Vals");
        let golpe = Events {
            player_died: true,
            ..Default::default()
        };
        i.apuntar(&mut marcas, &golpe, 2);
        i.apuntar(&mut marcas, &Events::default(), 2);
        i.apuntar(&mut marcas, &golpe, 0);
        marcas.empezar("El Vals");
        let m = &marcas.por_nombre["El Vals"];
        assert_eq!(m.intentos, 2);
        assert_eq!(m.caidas, [1, 0, 1]);
        assert_eq!(m.peor_figura(), Some((0, 1)), "empate: la primera");
        assert_eq!(marcas.jugado, 3);
        assert_eq!(i.marcador.golpes, 2);
    }

    #[test]
    fn la_trampa_no_cuenta_para_las_marcas() {
        let mut marcas = Marcas::default();
        let mut i = marcas.empezar("El Vals");
        i.trampa = true;
        i.apuntar(&mut marcas, &Events::default(), 0);
        i.cerrar_baile(&mut marcas, Dificultad::Normal);
        assert!(i.tarjeta.is_some(), "la tarjeta se ve igual");
        assert_eq!(marcas.nota("El Vals"), None);
        assert_eq!(marcas.por_nombre["El Vals"].mejor, None);
    }

    #[test]
    fn una_marca_se_vuelve_a_leer_y_lo_roto_no_revienta() {
        let m = Marca {
            intentos: 7,
            mejor: Some(6123),
            nota: Some(Nota::APlus),
            caidas: vec![0, 3, 1],
            sencillo: false,
        };
        let texto = m.a_texto("El Vals");
        assert_eq!(texto, "El Vals|i7|t6123|nA+|c0.3.1");
        assert_eq!(Marca::desde_texto(&texto), Some(("El Vals".into(), m)));
        // Claves de una version futura, numeros rotos y nombres vacios.
        let (_, rara) = Marca::desde_texto("El Tango|i2|zzz|tabc|nQ|cx.4|ñ").unwrap();
        assert_eq!(rara.intentos, 2);
        assert_eq!((rara.mejor, rara.nota), (None, None));
        assert_eq!(rara.caidas, [0, 4]);
        assert_eq!(Marca::desde_texto("|i3"), None);
    }

    #[test]
    fn la_eleccion_no_se_sale_de_lo_practicable() {
        let figuras = [4, 0, 5, 0];
        // Desde un baile que no se puede, al primero que si.
        let mut e = Eleccion {
            baile: 1,
            figura: 2,
        };
        assert!(e.mover(&figuras, 0, 0));
        assert_eq!((e.baile, e.figura), (0, 2));
        // Abajo salta el cerrado, y no pasa del ultimo abierto.
        e.mover(&figuras, 1, 9);
        assert_eq!((e.baile, e.figura), (2, 4));
        e.mover(&figuras, 1, 0);
        assert_eq!(e.baile, 2);
        // Al subir, la figura se recorta a las que tiene.
        e.mover(&figuras, -1, 0);
        assert_eq!((e.baile, e.figura), (0, 3));
        e.mover(&figuras, -1, -9);
        assert_eq!((e.baile, e.figura), (0, 0));
        assert!(!e.mover(&[0, 0], 1, 1), "sin nada practicable");
    }

    #[test]
    fn se_toca_la_columna_de_cada_figura() {
        let fila = fila_de_baile(5);
        let en = |b: usize, f: usize| {
            vec2(
                COLUMNAS + f as f32 * COLUMNA + 11.0,
                176.0 + b as f32 * fila + 40.0,
            )
        };
        assert_eq!(
            figura_en(en(2, 3), 5),
            Some(Eleccion {
                baile: 2,
                figura: 3
            })
        );
        assert_eq!(figura_en(vec2(100.0, 100.0), 5), None);
        assert_eq!(figura_en(en(5, 0), 5), None, "debajo del ultimo baile");
    }

    #[test]
    fn el_boton_de_practicar_no_tapa_ninguna_columna() {
        for bailes in 1..=5 {
            for baile in 0..bailes {
                let r = boton_practicar(Eleccion { baile, figura: 2 }, bailes);
                for p in [r.point(), r.center(), r.point() + r.size()] {
                    assert_eq!(figura_en(p, bailes), None, "{bailes}: {baile}");
                }
                // Y queda en su fila.
                let y = 176.0 + baile as f32 * fila_de_baile(bailes);
                assert!(r.y > y && r.bottom() < y + fila_de_baile(bailes));
            }
        }
    }

    #[test]
    fn la_practica_no_apunta_nada() {
        let mut g = Guardado::default();
        g.marcas.empezar("El Vals");
        let antes = g.clone();
        let mut i = Intento::de_practica();
        let golpe = Events {
            player_died: true,
            ..Default::default()
        };
        i.apuntar(&mut g.marcas, &golpe, 1);
        i.apuntar(&mut g.marcas, &Events::default(), 1);
        i.cerrar_baile(&mut g.marcas, Dificultad::Normal);
        assert_eq!(g, antes, "el guardado no se toca");
        // Y la tarjeta sale con lo suyo, sin nota ni record.
        let t = i.tarjeta.as_ref().unwrap();
        assert!(t.practica && t.nota.is_none() && !t.record);
        assert_eq!((t.marcador.ticks, t.marcador.golpes), (2, 1));
    }

    #[test]
    fn se_practica_lo_que_se_ha_pisado() {
        let bailes = BossDef::default_bosses();
        let mut g = Guardado::default();
        assert!(practicables(&g, &bailes).iter().all(|&n| n == 0));
        g.marcas.empezar(&bailes[1].name);
        g.marcar(&bailes[3].name);
        let n = practicables(&g, &bailes);
        assert_eq!(n[1], bailes[1].phases.len());
        assert_eq!(n[3], bailes[3].phases.len());
        assert_eq!(n[0] + n[2] + n[4], 0);
    }

    #[test]
    fn tras_caer_se_practica_esa_figura() {
        let mut w = World::new(1);
        w.baile = 2;
        w.boss.phase = 1;
        assert_eq!(practica_tras_caer(&w), None, "sin caer no se ofrece");
        w.defeat = true;
        assert_eq!(
            practica_tras_caer(&w),
            Some(Eleccion {
                baile: 2,
                figura: 1
            })
        );
        // Ni en toda la noche ni en una practica.
        w.noche = true;
        assert_eq!(practica_tras_caer(&w), None);
        w.noche = false;
        w.practica = true;
        assert_eq!(practica_tras_caer(&w), None);
    }

    #[test]
    fn el_reloj_y_las_horas() {
        assert_eq!(reloj(0), "0:00.0");
        assert_eq!(reloj(60 * 102 + 18), "1:42.3");
        assert_eq!(horas(60 * 60 * 59), "59 min");
        assert_eq!(horas(60 * 60 * 72), "1 h 12 min");
    }
}
