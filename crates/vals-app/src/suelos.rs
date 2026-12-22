//! El suelo de cada baile.
//!
//! La tarima era la misma en los cinco —un trapecio de madera con dos
//! triangulos negros a los lados— y ocupa dos tercios de la pantalla: por mucho
//! decorado que hubiera arriba, los cinco sitios parecian uno. Ahora cada baile
//! pisa lo suyo: **parque en espiga** en Viena, **adoquines mojados** en el
//! arrabal, una **pista Art Deco** en el club, las **tablas** del Moulin Rouge
//! con sus candilejas y un **patio de barro y olambrillas** en Sevilla.
//!
//! Dos reglas, y las dos son de juego y no de dibujo:
//!
//! - **Oscuro y con poco contraste.** Encima van las balas, y un suelo que se
//!   mira es una bala que no se ve. Cada dibujo se queda en dos tonos vecinos
//!   y lo claro es luz, que se mueve despacio y no tiene bordes.
//! - **Quieto.** Lo unico que cambia es la luz, con el compas. Un suelo que
//!   corre bajo un danmaku marea.
//!
//! Todo es geometria con la perspectiva ya hecha en `Planta::punto`, a todo lo
//! ancho de la lamina: lo que se sale lo tapa el paspartu.

use macroquad::prelude::*;
use macroquad::window::get_internal_gl;
use vals_core::rng::Pcg32;
use vals_core::{ARENA_H, ARENA_W};

use crate::draw::Layout;
use crate::luz::{self, fade, halo, haz, mezcla};
use crate::paleta::{LUZ, TINTA};

/// Lo que se estrecha el suelo al fondo respecto a delante.
const FONDO: f32 = 0.34;

/// El plano del suelo: de donde empieza (el horizonte) hasta el borde de
/// delante, con su punto de fuga en el centro.
pub(crate) struct Planta<'a> {
    pub l: &'a Layout,
    pub horizonte: f32,
}

impl Planta<'_> {
    /// Un punto del suelo, en pixeles. `x` en unidades de arena medidas
    /// delante, y `z` la hondura: 0 en el borde de delante y 1 al fondo.
    ///
    /// Es perspectiva de verdad: lo que mide lo mismo en el suelo se encoge
    /// como se encoge una baldosa, y por eso los dibujos parecen tumbados.
    pub fn punto(&self, x: f32, z: f32) -> Vec2 {
        let k = 1.0 / (1.0 + z * (1.0 / FONDO - 1.0));
        let y = ARENA_H - (ARENA_H - self.horizonte) * (1.0 - k) / (1.0 - FONDO);
        let c = ARENA_W * 0.5;
        self.l.to_screen(c + (x - c) * k, y)
    }

    /// Lo que mide a esa hondura una unidad de delante.
    fn talla(&self, z: f32) -> f32 {
        self.l.len(1.0 / (1.0 + z * (1.0 / FONDO - 1.0)))
    }

    /// Un charco de luz tumbado en el suelo.
    fn charco(&self, x: f32, z: f32, r: f32, c: Color) {
        let k = self.talla(z);
        halo(self.punto(x, z), r * k, r * k * 0.36, c);
    }

    /// Un reflejo: la mancha alargada que deja una luz en un suelo que brilla.
    fn reflejo(&self, x: f32, desde: f32, hasta: f32, ancho: f32, c: Color) {
        let (a, b) = (self.punto(x, desde), self.punto(x, hasta));
        haz(
            a,
            b,
            ancho * self.talla(desde),
            ancho * self.talla(hasta),
            c,
            (1.0, 0.0),
        );
    }
}

/// Cuadrilateros de un color, juntados en lotes. Un suelo son cientos de
/// piezas, y mandarlas una a una era lo que mas costaba de dibujarlo.
#[derive(Default)]
struct Piezas {
    v: Vec<Vertex>,
    i: Vec<u16>,
}

impl Piezas {
    fn pon(&mut self, p: [Vec2; 4], c: Color) {
        if self.i.len() + 6 > 4_800 {
            self.acaba();
        }
        let n = self.v.len() as u16;
        self.v
            .extend(p.map(|q| Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, c)));
        self.i
            .extend_from_slice(&[n, n + 1, n + 2, n, n + 2, n + 3]);
    }

    fn acaba(&mut self) {
        let gl = unsafe { get_internal_gl() }.quad_gl;
        gl.texture(None);
        gl.draw_mode(DrawMode::Triangles);
        gl.geometry(&self.v, &self.i);
        self.v.clear();
        self.i.clear();
    }
}

/// El suelo de un baile con su luz. `brillo` es el pulso del compas y `t` los
/// ticks.
pub(crate) fn dibujar(l: &Layout, baile: usize, horizonte: f32, t: f32, brillo: f32) {
    let p = Planta { l, horizonte };
    match baile {
        0 => parque(&p, brillo),
        1 => adoquines(&p, brillo),
        2 => abanico(&p, brillo),
        3 => tablas(&p, t, brillo),
        _ => patio(&p, brillo),
    }
    remate(&p, t, brillo);
}

/// El fondo liso de un suelo: mas claro al fondo, donde le da el decorado.
fn base(p: &Planta, fondo: Color, medio: Color, delante: Color) {
    let (a, b) = (p.l.to_screen(0.0, p.horizonte), p.l.len(ARENA_W));
    let h = p.l.len(ARENA_H - p.horizonte);
    luz::degradado(
        a.x,
        a.y,
        b,
        h,
        &[(0.0, fondo), (0.35, medio), (1.0, delante)],
    );
}

/// Lo que llevan todos: el salpicado, la sombra de delante y un par de focos
/// que se pasean despacio, para que la sala no parezca una foto.
fn remate(p: &Planta, t: f32, brillo: f32) {
    let a = p.l.to_screen(0.0, p.horizonte);
    let (w, h) = (p.l.len(ARENA_W), p.l.len(ARENA_H - p.horizonte));
    for i in 0..2 {
        let vaiven = (t * 0.005 + i as f32 * 2.6).sin();
        let (x, z) = (ARENA_W * (0.30 + 0.40 * i as f32) + vaiven * 90.0, 0.22);
        p.charco(x, z, 190.0, fade(LUZ, 0.055 + 0.045 * brillo));
    }
    luz::salpicar(a.x, a.y, w, h, fade(TINTA, 0.10), fade(TINTA, 0.42));
    // El canto con el decorado: una sombra corta, que es lo que lo apoya.
    luz::degradado(
        a.x,
        a.y,
        w,
        h * 0.07,
        &[(0.0, fade(TINTA, 0.55)), (1.0, fade(TINTA, 0.0))],
    );
}

/// El Vals: parque en espiga, encerado, con la luna entrando por los tres
/// ventanales y la lampara encima.
fn parque(p: &Planta, brillo: f32) {
    let (claro, oscuro) = (color_u8!(66, 48, 56, 255), color_u8!(28, 20, 32, 255));
    base(p, claro, color_u8!(48, 34, 44, 255), oscuro);
    let mut piezas = Piezas::default();
    let mut rng = Pcg32::new(0x9A_2C0E);
    let (ancho, largo) = (58.0, 0.052);
    for col in -16..28 {
        let x = col as f32 * ancho - 26.0;
        let sube = col & 1 == 0;
        for fila in 0..20 {
            let tono = rng.next_f32();
            let z = fila as f32 * largo;
            // Lo que no se ve no se pinta: al fondo cabe el triple que delante.
            let k = 1.0 + z * (1.0 / FONDO - 1.0);
            if (x + ancho * 0.5 - 320.0).abs() > (330.0 + ancho) * k {
                continue;
            }
            let (z0, z1) = if sube { (z, z + largo) } else { (z + largo, z) };
            let c = if tono > 0.5 {
                fade(color_u8!(150, 108, 92, 255), (tono - 0.5) * 0.30)
            } else {
                fade(TINTA, (0.5 - tono) * 0.55)
            };
            let g = largo * 0.94;
            let techo = |z: f32| z.clamp(0.0, 1.0);
            piezas.pon(
                [
                    p.punto(x + 1.2, techo(z0)),
                    p.punto(x + ancho - 1.2, techo(z1)),
                    p.punto(x + ancho - 1.2, techo(z1 + g)),
                    p.punto(x + 1.2, techo(z0 + g)),
                ],
                c,
            );
        }
    }
    piezas.acaba();
    // Las juntas de las calles de la espiga.
    for col in -16..29 {
        let x = col as f32 * ancho - 26.0;
        let (a, b) = (p.punto(x, 0.0), p.punto(x, 1.0));
        draw_line(a.x, a.y, b.x, b.y, 1.0, fade(TINTA, 0.35));
    }

    // La luna por los ventanales: tres paños de luz con su cruceta, tumbados
    // en el suelo y torcidos, que es como cae la luz que entra de lado.
    let luna = color_u8!(124, 162, 236, 255);
    for cx in [118.0, 320.0, 522.0] {
        let centro = 320.0 + (cx - 320.0) / FONDO;
        for (a, b) in [(-0.95, -0.06), (0.06, 0.95)] {
            for (z0, z1, f) in [(0.98, 0.74, 0.20), (0.71, 0.44, 0.11)] {
                let x = |f: f32, z: f32| centro * 0.86 + f * 118.0 - (1.0 - z) * 150.0 + 44.0;
                let c = |k: f32| fade(luna, f * k * (0.85 + 0.15 * brillo));
                luz::cuad(
                    [
                        p.punto(x(a, z0), z0),
                        p.punto(x(b, z0), z0),
                        p.punto(x(b, z1), z1),
                        p.punto(x(a, z1), z1),
                    ],
                    [c(1.0), c(1.0), c(0.45), c(0.45)],
                );
            }
        }
    }
    // Y el dorado de la lampara, en el centro.
    p.reflejo(320.0, 0.92, 0.10, 90.0, fade(LUZ, 0.07 + 0.09 * brillo));
    p.charco(320.0, 0.55, 230.0, fade(LUZ, 0.10 + 0.10 * brillo));
}

/// El Tango: adoquines mojados, con las dos farolas y la luna reflejadas.
fn adoquines(p: &Planta, brillo: f32) {
    base(
        p,
        color_u8!(62, 36, 48, 255),
        color_u8!(40, 25, 36, 255),
        color_u8!(22, 14, 22, 255),
    );
    let mut piezas = Piezas::default();
    let mut rng = Pcg32::new(0xAD_0C1E);
    let mut z = 0.0;
    let mut fila = 0;
    while z < 1.0 {
        let fondo = 0.030;
        let k = 1.0 + z * (1.0 / FONDO - 1.0);
        let ancho = 46.0;
        let desvio = if fila & 1 == 0 { 0.0 } else { ancho * 0.5 };
        let mitad = 340.0 * k;
        let n = (mitad / ancho).ceil() as i32 + 1;
        for i in -n..=n {
            let tono = rng.next_f32();
            let x = 320.0 + i as f32 * ancho + desvio + (tono - 0.5) * 6.0;
            let c = mezcla(color_u8!(96, 62, 74, 255), color_u8!(30, 18, 28, 255), tono);
            let (a, b) = (x + 2.2, x + ancho - 2.2);
            let (z0, z1) = (z + fondo * 0.10, (z + fondo * 0.90).min(1.0));
            piezas.pon(
                [
                    p.punto(a, z0),
                    p.punto(b, z0),
                    p.punto(b - 1.5, z1),
                    p.punto(a + 1.5, z1),
                ],
                fade(c, 0.42),
            );
            // El canto de arriba de la piedra, que es el que coge la luz.
            piezas.pon(
                [
                    p.punto(a + 3.0, z1 - fondo * 0.16),
                    p.punto(b - 3.0, z1 - fondo * 0.16),
                    p.punto(b - 5.0, z1),
                    p.punto(a + 5.0, z1),
                ],
                fade(color_u8!(210, 160, 150, 255), 0.10 * tono),
            );
        }
        z += fondo;
        fila += 1;
    }
    piezas.acaba();

    // Lo mojado: las luces se alargan hacia ti, rotas por las juntas.
    let farol = color_u8!(255, 186, 96, 255);
    for x in [118.0, 522.0] {
        let x = 320.0 + (x - 320.0) / FONDO;
        p.reflejo(x, 1.0, 0.18, 74.0, fade(farol, 0.24 + 0.16 * brillo));
        p.charco(x, 0.94, 330.0, fade(farol, 0.22 + 0.16 * brillo));
    }
    let luna = 320.0 + (470.0 - 320.0) / FONDO;
    p.reflejo(
        luna,
        1.0,
        0.30,
        100.0,
        fade(color_u8!(236, 214, 190, 255), 0.13),
    );
}

/// El Charleston: la pista del club, un abanico Art Deco que sale del
/// escenario como sale el sol de detras de la orquesta.
fn abanico(p: &Planta, brillo: f32) {
    base(
        p,
        color_u8!(38, 58, 48, 255),
        color_u8!(22, 38, 33, 255),
        color_u8!(12, 21, 20, 255),
    );
    // Los rayos nacen por detras del horizonte, para que al llegar delante no
    // sean todos de un punto.
    let foco = p.l.to_screen(ARENA_W * 0.5, p.horizonte - 26.0);
    let abajo = p.l.to_screen(0.0, ARENA_H).y;
    let corte = p.l.to_screen(0.0, p.horizonte).y;
    let en = |x: f32, y: f32| {
        let k = (y - foco.y) / (abajo - foco.y);
        vec2(foco.x + (x - ARENA_W * 0.5) * p.l.scale() * k, y)
    };
    let rayos = 27;
    let paso = 3_600.0 / rayos as f32;
    let (verde, negro) = (color_u8!(58, 96, 78, 255), color_u8!(8, 14, 14, 255));
    let oro = color_u8!(222, 176, 84, 255);
    for i in 0..rayos {
        // Mas juntos en el centro y abriendose a los lados.
        let borde = |i: i32| {
            let f = i as f32 / rayos as f32 * 2.0 - 1.0;
            320.0 + f * (0.28 + 0.72 * f.abs()) * paso * rayos as f32 * 0.5
        };
        let (a, b) = (borde(i), borde(i + 1));
        let c = if i & 1 == 0 { verde } else { negro };
        luz::cuad(
            [en(a, corte), en(b, corte), en(b, abajo), en(a, abajo)],
            [fade(c, 0.62), fade(c, 0.62), fade(c, 0.26), fade(c, 0.26)],
        );
        let (q, r) = (en(a, corte), en(a, abajo));
        draw_line(q.x, q.y, r.x, r.y, p.l.len(1.1).max(1.0), fade(oro, 0.20));
    }
    // Y los aros del abanico, en oro, a hondura igual.
    for (k, g) in [
        (0.16, 2.0),
        (0.19, 1.0),
        (0.42, 2.4),
        (0.46, 1.0),
        (0.80, 3.0),
        (0.86, 1.2),
    ] {
        let ry = (abajo - corte) * k;
        let c = vec2(foco.x, corte);
        luz::draw_ellipse_lines(
            c.x,
            c.y,
            ry * 1.55,
            ry,
            0.0,
            p.l.len(g).max(1.0),
            fade(oro, 0.20 + 0.10 * brillo),
        );
    }
    // El sol del escenario, en el encerado.
    p.reflejo(320.0, 1.0, 0.05, 260.0, fade(oro, 0.18 + 0.14 * brillo));
}

/// El Cancan: las tablas del escenario, largas hacia ti, y las candilejas.
fn tablas(p: &Planta, t: f32, brillo: f32) {
    base(
        p,
        color_u8!(92, 40, 42, 255),
        color_u8!(58, 27, 32, 255),
        color_u8!(28, 14, 20, 255),
    );
    let mut piezas = Piezas::default();
    let mut rng = Pcg32::new(0x007A_B1A5);
    let ancho = 52.0;
    for i in -18..19 {
        let x = 320.0 + i as f32 * ancho;
        // Cada tabla son dos o tres, a tope una con otra.
        let mut z = -0.3 * rng.next_f32();
        while z < 1.0 {
            let largo = 0.30 + 0.35 * rng.next_f32();
            let tono = rng.next_f32();
            let (z0, z1) = (z.max(0.0), (z + largo - 0.006).clamp(0.0, 1.0));
            if z1 > z0 {
                let c = if tono > 0.5 {
                    fade(color_u8!(206, 108, 84, 255), (tono - 0.5) * 0.22)
                } else {
                    fade(TINTA, (0.5 - tono) * 0.50)
                };
                piezas.pon(
                    [
                        p.punto(x, z0),
                        p.punto(x + ancho, z0),
                        p.punto(x + ancho, z1),
                        p.punto(x, z1),
                    ],
                    c,
                );
            }
            z += largo;
        }
    }
    piezas.acaba();
    for i in -18..20 {
        let x = 320.0 + i as f32 * ancho;
        let (a, b) = (p.punto(x, 0.0), p.punto(x, 1.0));
        draw_line(a.x, a.y, b.x, b.y, 1.2, fade(TINTA, 0.42));
    }
    // El canon de luz del molino, que sigue el compas.
    let foco = color_u8!(255, 170, 160, 255);
    let x = 320.0 + (t * 0.009).sin() * 150.0;
    p.charco(x, 0.42, 300.0, fade(foco, 0.12 + 0.12 * brillo));
    // Las candilejas: una fila de llamas al pie, que alumbran hacia arriba.
    let suelo = p.l.to_screen(0.0, ARENA_H).y;
    for i in 0..9 {
        let x = p.l.to_screen((i as f32 + 0.5) * ARENA_W / 9.0, 0.0).x;
        let llama = 0.75 + 0.25 * (t * 0.05 + i as f32 * 1.7).sin();
        halo(
            vec2(x, suelo),
            p.l.len(64.0),
            p.l.len(104.0),
            fade(LUZ, 0.13 * llama + 0.05 * brillo),
        );
    }
}

/// El Flamenco: el patio, losas de barro al bies con sus olambrillas.
fn patio(p: &Planta, brillo: f32) {
    base(
        p,
        color_u8!(116, 58, 42, 255),
        color_u8!(66, 34, 32, 255),
        color_u8!(28, 16, 22, 255),
    );
    let mut piezas = Piezas::default();
    let mut rng = Pcg32::new(0x5E_7111A);
    // Las losas van al bies: media diagonal a lo ancho y otra a lo hondo.
    let (dx, dz) = (62.0, 0.066);
    let filas = (1.0 / dz) as i32 + 2;
    let azul = color_u8!(74, 122, 168, 255);
    for f in -1..filas {
        let z = f as f32 * dz;
        let k = 1.0 + z.max(0.0) * (1.0 / FONDO - 1.0);
        let n = (340.0 * k / (dx * 2.0)).ceil() as i32 + 1;
        for i in -n..=n {
            let tono = rng.next_f32();
            let x = 320.0 + (i as f32 * 2.0 + (f & 1) as f32) * dx;
            let en = |a: f32, b: f32| p.punto(x + a * dx, (z + b * dz).clamp(0.0, 1.0));
            let c = if tono > 0.5 {
                fade(color_u8!(214, 120, 74, 255), (tono - 0.5) * 0.26)
            } else {
                fade(TINTA, (0.5 - tono) * 0.46)
            };
            let g = 0.95;
            piezas.pon([en(-g, 0.0), en(0.0, -g), en(g, 0.0), en(0.0, g)], c);
            // La olambrilla: un azulejo pequeno donde se juntan cuatro losas.
            // Muy apagado y solo al fondo: delante, un rombo claro de ese
            // tamano se lee como una bala.
            let o = |a: f32, b: f32| p.punto(x + a * dx, (z + dz + b * dz).clamp(0.0, 1.0));
            let m = 0.22;
            let ve = ((z - 0.12) * 2.2).clamp(0.0, 1.0);
            piezas.pon(
                [o(-m, 0.0), o(0.0, -m), o(m, 0.0), o(0.0, m)],
                mezcla(fade(TINTA, 0.40), fade(azul, 0.42), ve),
            );
        }
    }
    piezas.acaba();
    // La tarde entra rasante por los arcos.
    let tarde = color_u8!(255, 150, 76, 255);
    p.reflejo(-180.0, 1.0, 0.0, 420.0, fade(tarde, 0.26));
    p.charco(320.0, 0.80, 560.0, fade(tarde, 0.13 + 0.10 * brillo));
}
