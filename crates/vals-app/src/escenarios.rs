//! Los escenarios: lo que hay detras de cada baile.
//!
//! Hasta ahora los cuatro bailes se bailaban delante de la misma pared, y eso
//! los hacia parecer el mismo nivel con otro jefe. En Cuphead cada jefe tiene
//! su decorado, y es media razon de que cada combate se recuerde.
//!
//! Cada uno es el sitio de su baile y de su epoca: **Viena** para el vals, un
//! **arrabal** de Buenos Aires para el tango, un **club** de jazz para el
//! charleston, **el Moulin Rouge** para el cancan y **Sevilla** para el
//! flamenco. Y no tienen la misma luz: el vals y el tango son de noche, el
//! club es dorado, el Moulin Rouge es rojo y Sevilla es de atardecer. La
//! variedad sale de ahi mas que del dibujo.
//!
//! Todo es fondo: se dibuja en la franja de encima del horizonte, detras del
//! jefe, y no hay nada aqui que sea informacion. Las balas pasan por encima.
//! Y laten con el compas: `brillo` es el mismo pulso que ya mueve los focos.

use macroquad::prelude::*;
use vals_core::ARENA_W;
use vals_core::math::{PI, sin_cos};
use vals_core::rng::Pcg32;

use crate::draw::Layout;
use crate::luz::{self, draw_circle, draw_ellipse, draw_ellipse_lines, fade, mezcla};
use crate::paleta::{LUZ, TINTA};

/// El decorado de un baile, en la franja de `alto` unidades de arriba.
///
/// `t` son ticks continuos y `brillo` el pulso del compas, de 0 a 1.
pub fn dibujar(l: &Layout, baile: usize, alto: f32, t: f32, brillo: f32) {
    match baile {
        0 => viena(l, alto, brillo),
        1 => arrabal(l, alto, brillo),
        2 => club(l, alto, t, brillo),
        3 => moulin_rouge(l, alto, t, brillo),
        _ => sevilla(l, alto, t, brillo),
    }
}

// ---------------------------------------------------------------------------
// Lo que comparten: un cielo, un telon y una bombilla.
// ---------------------------------------------------------------------------

/// Un degradado de `paradas` en unidades de arena, salpicado: lo que mas pesa
/// en un cielo es que no se le vean las franjas.
fn fondo(l: &Layout, x: f32, y: f32, w: f32, h: f32, paradas: &[(f32, Color)]) {
    let p = l.to_screen(x, y);
    luz::degradado(p.x, p.y, l.len(w), l.len(h), paradas);
}

fn salpicar(l: &Layout, x: f32, y: f32, w: f32, h: f32, arriba: Color, abajo: Color) {
    let p = l.to_screen(x, y);
    luz::salpicar(p.x, p.y, l.len(w), l.len(h), arriba, abajo);
}

/// Un resplandor redondo alrededor de algo que alumbra.
pub(crate) fn resplandor(l: &Layout, x: f32, y: f32, r: f32, c: Color) {
    luz::halo(l.to_screen(x, y), l.len(r), l.len(r), c);
}

/// Una bombilla: su halo, el vidrio y el punto blanco del filamento.
pub(crate) fn bombilla(l: &Layout, x: f32, y: f32, r: f32, c: Color, brillo: f32) {
    resplandor(l, x, y, r * 5.0, fade(c, 0.34 * brillo));
    circulo(l, x, y, r + 1.0, TINTA);
    circulo(l, x, y, r, mezcla(color_u8!(96, 70, 44, 255), c, brillo));
    circulo(
        l,
        x,
        y,
        r * 0.45,
        fade(color_u8!(255, 250, 230, 255), brillo),
    );
}

/// Estrellas sembradas, que titilan con el compas.
fn estrellas(l: &Layout, semilla: u64, r: (f32, f32, f32, f32), n: usize, brillo: f32) {
    let mut rng = Pcg32::new(semilla);
    let (x, y, w, h) = r;
    for i in 0..n {
        let (px, py) = (x + rng.next_f32() * w, y + rng.next_f32().powf(1.4) * h);
        let talla = 0.5 + rng.next_f32().powi(3) * 1.1;
        let titila = if i % 3 == 0 { 0.4 * brillo } else { 0.0 };
        let c = fade(
            color_u8!(244, 236, 214, 255),
            0.35 + 0.35 * rng.next_f32() + titila,
        );
        circulo(l, px, py, talla, c);
    }
}

/// Un trozo de terciopelo colgado de `x0` a `x1`, con sus pliegues: cada uno
/// va de sombra a luz y vuelta, que es lo que lo hace caer y no ser un muro.
/// `recoge` es cuanto se cine a media altura, como un telon abierto.
pub(crate) fn telon(
    l: &Layout,
    x0: f32,
    x1: f32,
    alto: f32,
    pliegues: usize,
    tela: Color,
    recoge: f32,
) {
    let (oscuro, claro) = (mezcla(tela, TINTA, 0.62), mezcla(tela, WHITE, 0.10));
    let filas = 8;
    // La cintura: ancho entero arriba, cenido al 70 % y algo abierto al pie.
    let borde = |f: f32| {
        let s = (f / 0.72).min(1.0);
        let k = s * s * (3.0 - 2.0 * s);
        1.0 - recoge
            * k
            * if f > 0.72 {
                1.0 - (f - 0.72) * 1.1
            } else {
                1.0
            }
    };
    for i in 0..pliegues {
        for (a, b, ca, cb) in [
            (0.0, 0.42, oscuro, tela),
            (0.42, 0.60, tela, claro),
            (0.60, 1.0, claro, oscuro),
        ] {
            for j in 0..filas {
                let (g0, g1) = (j as f32 / filas as f32, (j + 1) as f32 / filas as f32);
                let en = |f: f32, g: f32| {
                    let k = (i as f32 + f) / pliegues as f32;
                    l.to_screen(x0 + (x1 - x0) * k * borde(g), alto * g)
                };
                let sombra = |c: Color, g: f32| mezcla(c, TINTA, 0.45 * g);
                luz::cuad(
                    [en(a, g0), en(b, g0), en(b, g1), en(a, g1)],
                    [
                        sombra(ca, g0),
                        sombra(cb, g0),
                        sombra(cb, g1),
                        sombra(ca, g1),
                    ],
                );
            }
        }
    }
    let orilla = |g: f32| x0 + (x1 - x0) * borde(g);
    for j in 0..filas {
        let (g0, g1) = (j as f32 / filas as f32, (j + 1) as f32 / filas as f32);
        linea(
            l,
            (orilla(g0), alto * g0),
            (orilla(g1), alto * g1),
            2.2,
            TINTA,
        );
    }
}

/// La cortinilla de arriba: ondas de terciopelo con su fleco de oro.
pub(crate) fn bambalina(l: &Layout, ondas: usize, cae: f32, tela: Color, oro: Color) {
    let w = ARENA_W / ondas as f32;
    for i in 0..ondas {
        let x = (i as f32 + 0.5) * w;
        let c = l.to_screen(x, 0.0);
        let (rx, ry) = (l.len(w * 0.56), l.len(cae));
        draw_ellipse(c.x, c.y, rx, ry + l.len(3.6), 0.0, TINTA);
        draw_ellipse(c.x, c.y, rx, ry + l.len(2.4), 0.0, oro);
        draw_ellipse(c.x, c.y, rx, ry, 0.0, mezcla(tela, TINTA, 0.15));
        draw_ellipse(
            c.x,
            c.y,
            rx * 0.72,
            ry * 0.74,
            0.0,
            fade(mezcla(tela, WHITE, 0.10), 0.5),
        );
    }
}

// ---------------------------------------------------------------------------
// El Vals: un salon de Viena, de noche.
// ---------------------------------------------------------------------------

fn viena(l: &Layout, alto: f32, brillo: f32) {
    let (muro, bajo) = (color_u8!(22, 26, 54, 255), color_u8!(40, 44, 84, 255));
    fondo(l, 0.0, 0.0, ARENA_W, alto, &[(0.0, muro), (1.0, bajo)]);
    let oro = color_u8!(206, 164, 96, 255);
    let marfil = color_u8!(118, 122, 166, 255);

    let (ancho, arriba) = (108.0, alto * 0.34);
    let r = ancho * 0.5;
    let noche = [
        (0.0, color_u8!(18, 28, 70, 255)),
        (0.55, color_u8!(38, 62, 126, 255)),
        (1.0, color_u8!(104, 128, 188, 255)),
    ];
    for (i, cx) in [118.0, 320.0, 522.0].into_iter().enumerate() {
        let x0 = cx - r;
        // El marco de piedra, y dentro el cristal con la noche aclarando
        // hacia los tejados.
        circulo(l, cx, arriba, r + 9.0, TINTA);
        circulo(l, cx, arriba, r + 7.5, marfil);
        rect(l, x0 - 9.0, arriba, ancho + 18.0, alto - arriba, TINTA);
        fondo(
            l,
            x0 - 7.5,
            arriba,
            ancho + 15.0,
            alto - arriba,
            &[(0.0, marfil), (1.0, color_u8!(66, 70, 116, 255))],
        );
        circulo(l, cx, arriba, r + 1.2, TINTA);
        circulo(l, cx, arriba, r, noche[0].1);
        fondo(l, x0, arriba, ancho, alto - arriba, &noche);
        estrellas(
            l,
            0x51A5 + i as u64,
            (x0 + 10.0, arriba - 26.0, ancho - 20.0, alto * 0.42),
            13,
            brillo,
        );
        if i == 2 {
            resplandor(
                l,
                cx - 8.0,
                arriba + 8.0,
                62.0,
                fade(color_u8!(190, 206, 250, 255), 0.42),
            );
            circulo(
                l,
                cx - 8.0,
                arriba + 8.0,
                15.0,
                color_u8!(240, 234, 214, 255),
            );
            circulo(
                l,
                cx - 12.0,
                arriba + 4.0,
                3.2,
                color_u8!(222, 214, 196, 255),
            );
            circulo(
                l,
                cx - 4.0,
                arriba + 12.0,
                2.2,
                color_u8!(222, 214, 196, 255),
            );
        }
        ciudad(l, 0xC1DA + i as u64, x0, ancho, alto);
        // La carpinteria: fina, en marfil sobre su sombra.
        for k in [1.0f32, 0.0] {
            let c = if k > 0.0 { TINTA } else { marfil };
            let g = 1.6 + k * 2.0;
            linea(l, (cx, arriba - r), (cx, alto), g, c);
            for y in [arriba, alto * 0.64] {
                linea(l, (x0, y), (x0 + ancho, y), g, c);
            }
            for a in [-0.62f32, 0.62] {
                let (s, co) = sin_cos(PI * 1.5 + a);
                linea(l, (cx, arriba), (cx + co * r, arriba + s * r), g, c);
            }
        }
        // Las cortinas, recogidas a los lados.
        let tela = color_u8!(52, 74, 138, 255);
        for lado in [-1.0, 1.0] {
            for k in 0..5 {
                let f = k as f32 / 5.0;
                let x = cx + lado * (r + 6.0 - f * 20.0);
                let cae = alto * (0.98 - 0.10 * f);
                let cintura = cx + lado * (r + 5.0 - f * 7.0);
                let c = mezcla(tela, TINTA, 0.12 + 0.34 * (k % 2) as f32);
                let y = alto * 0.60;
                linea(l, (x, arriba - r * (0.8 - f * 0.25)), (cintura, y), 6.4, c);
                linea(
                    l,
                    (cintura, y),
                    (x + lado * 2.0, cae),
                    6.4,
                    mezcla(c, TINTA, 0.2),
                );
            }
            circulo(l, cx + lado * (r + 1.0), alto * 0.60, 4.4, TINTA);
            circulo(l, cx + lado * (r + 1.0), alto * 0.60, 3.2, oro);
        }
        // Y la clave del arco, en oro.
        circulo(l, cx, arriba - r - 6.0, 6.0, TINTA);
        circulo(l, cx, arriba - r - 6.0, 4.6, oro);
    }

    // Las pilastras, con el capitel dorado y su aplique de velas.
    for x in [16.0, 219.0, 421.0, 624.0] {
        let p = l.to_screen(x - 15.0, 0.0);
        let (w, h) = (l.len(15.0), l.len(alto));
        let (canto, luz_) = (color_u8!(38, 42, 80, 255), color_u8!(76, 82, 134, 255));
        luz::de_lado(p.x, p.y, w, h, canto, luz_);
        luz::de_lado(p.x + w, p.y, w, h, luz_, canto);
        for d in [-15.0, 15.0] {
            linea(l, (x + d, 0.0), (x + d, alto), 1.8, TINTA);
        }
        for d in [-6.0, 0.0, 6.0] {
            linea(
                l,
                (x + d, alto * 0.19),
                (x + d, alto),
                1.0,
                fade(TINTA, 0.40),
            );
        }
        for (y, a, h) in [(alto * 0.095, 19.0, 5.0), (alto * 0.12, 17.0, 11.0)] {
            rect(l, x - a - 1.2, y - 1.2, a * 2.0 + 2.4, h + 2.4, TINTA);
            fondo(
                l,
                x - a,
                y,
                a * 2.0,
                h,
                &[(0.0, oro), (1.0, mezcla(oro, TINTA, 0.45))],
            );
        }
        let y = alto * 0.50;
        resplandor(l, x, y - 8.0, 70.0, fade(LUZ, 0.20 + 0.16 * brillo));
        for d in [-7.0, 7.0] {
            linea(l, (x, y + 9.0), (x + d, y + 3.0), 2.0, oro);
            rect(
                l,
                x + d - 1.6,
                y - 5.0,
                3.2,
                9.0,
                color_u8!(236, 226, 202, 255),
            );
            let q = l.to_screen(x + d, y - 8.5);
            draw_ellipse(q.x, q.y, l.len(1.7), l.len(3.6), 0.0, LUZ);
        }
        circulo(l, x, y + 9.0, 3.2, oro);
    }
    // El friso de arriba.
    fondo(
        l,
        0.0,
        0.0,
        ARENA_W,
        15.0,
        &[
            (0.0, color_u8!(26, 28, 58, 255)),
            (1.0, color_u8!(58, 62, 108, 255)),
        ],
    );
    linea(l, (0.0, 15.0), (ARENA_W, 15.0), 2.2, oro);
    linea(l, (0.0, 17.0), (ARENA_W, 17.0), 1.6, TINTA);
    salpicar(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto,
        fade(TINTA, 0.40),
        fade(TINTA, 0.10),
    );

    // Y la orquesta del salon, a contraluz de la noche.
    musico(l, 270.0, alto, Instrumento::Violin, brillo);
    musico(l, 372.0, alto, Instrumento::Violonchelo, brillo);
}

/// Los tejados de Viena por la ventana: una fila lejana y azul, con su aguja.
fn ciudad(l: &Layout, semilla: u64, x0: f32, ancho: f32, alto: f32) {
    let mut rng = Pcg32::new(semilla);
    let lejos = color_u8!(48, 66, 122, 255);
    let mut x = x0;
    while x < x0 + ancho - 1.0 {
        let w = (12.0 + rng.next_f32() * 16.0).min(x0 + ancho - x);
        let h = alto * (0.07 + 0.08 * rng.next_f32());
        rect(l, x, alto - h, w + 0.4, h, lejos);
        tri(
            l,
            (x, alto - h),
            (x + w * 0.5, alto - h - 7.0),
            (x + w, alto - h),
            lejos,
        );
        if rng.next_f32() < 0.6 && w > 8.0 {
            rect(l, x + w * 0.4, alto - h + 5.0, 2.2, 3.2, fade(LUZ, 0.75));
        }
        x += w;
    }
    let sx = x0 + ancho * (0.25 + 0.5 * rng.next_f32());
    tri(
        l,
        (sx - 6.0, alto * 0.86),
        (sx, alto * 0.62),
        (sx + 6.0, alto * 0.86),
        lejos,
    );
}

// ---------------------------------------------------------------------------
// El Tango: un arrabal de Buenos Aires, de noche, con luna y farolas.
// ---------------------------------------------------------------------------

fn arrabal(l: &Layout, alto: f32, brillo: f32) {
    fondo(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto,
        &[
            (0.0, color_u8!(20, 12, 32, 255)),
            (0.45, color_u8!(54, 26, 50, 255)),
            (0.80, color_u8!(122, 50, 56, 255)),
            (1.0, color_u8!(168, 78, 58, 255)),
        ],
    );
    estrellas(l, 0x7A_A5, (0.0, 0.0, ARENA_W, alto * 0.55), 46, brillo);

    // Una luna enorme, que es la mitad de un tango.
    let luna = color_u8!(246, 226, 184, 255);
    let (lx, ly) = (470.0, alto * 0.36);
    resplandor(l, lx, ly, 150.0, fade(color_u8!(255, 190, 130, 255), 0.42));
    circulo(l, lx, ly, 43.0, luna);
    for (dx, dy, r) in [
        (-14.0, -8.0, 9.0),
        (10.0, 12.0, 12.0),
        (16.0, -14.0, 5.0),
        (-10.0, 18.0, 6.0),
    ] {
        circulo(
            l,
            lx + dx,
            ly + dy,
            r,
            fade(color_u8!(222, 188, 146, 255), 0.55),
        );
    }
    // Dos nubes finas que la cruzan.
    for (x, y, w) in [
        (438.0, ly + 13.0, 74.0),
        (512.0, ly - 15.0, 52.0),
        (120.0, alto * 0.24, 90.0),
    ] {
        let p = l.to_screen(x, y);
        draw_ellipse(
            p.x,
            p.y,
            l.len(w),
            l.len(4.2),
            0.0,
            fade(color_u8!(74, 34, 54, 255), 0.85),
        );
        draw_ellipse(
            p.x + l.len(w * 0.3),
            p.y - l.len(3.5),
            l.len(w * 0.5),
            l.len(4.0),
            0.0,
            fade(color_u8!(74, 34, 54, 255), 0.85),
        );
    }

    // El puerto, detras de todo: gruas y mastiles de La Boca.
    let puerto = color_u8!(74, 32, 50, 255);
    for (x, h, brazo) in [(208.0, 0.60, 58.0), (590.0, 0.66, -70.0)] {
        let y = alto * (1.0 - h);
        linea(l, (x - 10.0, alto), (x, y), 3.0, puerto);
        linea(l, (x + 10.0, alto), (x, y), 3.0, puerto);
        linea(
            l,
            (x - brazo * 0.35, y + 10.0),
            (x + brazo, y - 22.0),
            3.0,
            puerto,
        );
        linea(l, (x + brazo, y - 22.0), (x + brazo, y + 26.0), 1.2, puerto);
    }
    for (x, h) in [(262.0, 0.50), (286.0, 0.58), (306.0, 0.46)] {
        linea(l, (x, alto), (x, alto * (1.0 - h)), 2.0, puerto);
        linea(
            l,
            (x - 11.0, alto * (1.12 - h)),
            (x + 11.0, alto * (1.12 - h)),
            1.4,
            puerto,
        );
    }

    // Los conventillos: chapa pintada con lo que sobraba de los barcos, cada
    // uno de un color, con sus ventanas encendidas y su balcon.
    let chapas = [
        color_u8!(92, 40, 48, 255),
        color_u8!(48, 60, 92, 255),
        color_u8!(110, 72, 44, 255),
        color_u8!(44, 74, 68, 255),
    ];
    let luz_ = color_u8!(255, 194, 104, 255);
    let mut rng = Pcg32::new(0x7A_4763);
    let (mut x, mut i) = (-14.0, 0usize);
    while x < ARENA_W {
        let w = 66.0 + rng.next_f32() * 42.0;
        let h = alto * (0.33 + rng.next_f32() * 0.17);
        let y = alto - h;
        let c = chapas[i % chapas.len()];
        rect(l, x - 1.6, y - 1.6, w + 3.2, h + 2.0, TINTA);
        fondo(
            l,
            x,
            y,
            w,
            h,
            &[(0.0, mezcla(c, TINTA, 0.30)), (1.0, mezcla(c, TINTA, 0.62))],
        );
        let mut cx = x + 5.0;
        while cx < x + w {
            linea(l, (cx, y), (cx, alto), 0.9, fade(TINTA, 0.42));
            cx += 5.5;
        }
        // El tejado, de una agua, con su alero.
        tri(
            l,
            (x - 5.0, y + 1.0),
            (x + w + 5.0, y + 1.0),
            (x + w + 5.0, y - 11.0),
            TINTA,
        );
        for col in 0..2 {
            let vx = x + w * (0.20 + 0.42 * col as f32);
            let encendida = rng.next_f32() < 0.62;
            let vy = y + 15.0;
            rect(l, vx - 1.6, vy - 1.6, 17.2, 22.2, TINTA);
            if encendida {
                resplandor(
                    l,
                    vx + 7.0,
                    vy + 9.0,
                    34.0,
                    fade(luz_, 0.26 + 0.10 * brillo),
                );
                fondo(
                    l,
                    vx,
                    vy,
                    14.0,
                    19.0,
                    &[(0.0, luz_), (1.0, color_u8!(214, 118, 60, 255))],
                );
                // Alguien, detras del visillo.
                if rng.next_f32() < 0.5 {
                    circulo(l, vx + 7.0, vy + 9.0, 3.0, fade(TINTA, 0.8));
                    rect(l, vx + 3.0, vy + 12.0, 8.0, 7.0, fade(TINTA, 0.8));
                }
            } else {
                rect(l, vx, vy, 14.0, 19.0, color_u8!(30, 22, 40, 255));
            }
            linea(l, (vx + 7.0, vy), (vx + 7.0, vy + 19.0), 1.2, TINTA);
            // El balcon de hierro.
            linea(l, (vx - 5.0, vy + 15.0), (vx + 19.0, vy + 15.0), 1.6, TINTA);
            for b in 0..7 {
                let bx = vx - 5.0 + b as f32 * 4.0;
                linea(l, (bx, vy + 15.0), (bx, vy + 23.0), 1.0, TINTA);
            }
            linea(l, (vx - 6.0, vy + 23.0), (vx + 20.0, vy + 23.0), 2.0, TINTA);
        }
        x += w + 3.0;
        i += 1;
    }
    // La ropa tendida de lado a lado.
    let comba = |x: f32| alto * 0.60 + ((x / ARENA_W * 2.0 - 1.0).powi(2) - 1.0) * -13.0;
    let mut x = 0.0;
    while x < ARENA_W {
        linea(l, (x, comba(x)), (x + 20.0, comba(x + 20.0)), 1.0, TINTA);
        x += 20.0;
    }
    for (k, x) in [176.0, 204.0, 240.0, 350.0, 384.0, 412.0]
        .into_iter()
        .enumerate()
    {
        let c = mezcla(
            [
                color_u8!(214, 200, 176, 255),
                color_u8!(176, 62, 62, 255),
                color_u8!(104, 124, 158, 255),
            ][k % 3],
            TINTA,
            0.28,
        );
        let y = comba(x);
        let v = brillo * 1.6;
        tri(l, (x, y), (x + 15.0, y), (x + 13.0 + v, y + 17.0), c);
        tri(
            l,
            (x, y),
            (x + 13.0 + v, y + 17.0),
            (x + 1.0 + v, y + 17.0),
            c,
        );
    }
    salpicar(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto,
        fade(TINTA, 0.55),
        fade(TINTA, 0.12),
    );

    // Dos farolas, y su luz late con el compas.
    for fx in [118.0, 522.0] {
        farola(l, fx, alto * 0.30, alto, luz_, brillo);
    }
    // Y bajo la farola de la izquierda, el bandoneonista: el tango lo toca
    // alguien, y ese alguien esta en la esquina.
    musico(l, 152.0, alto, Instrumento::Bandoneon, brillo);
}

/// Una farola de gas con su cono de luz.
fn farola(l: &Layout, x: f32, arriba: f32, suelo: f32, luz_: Color, brillo: f32) {
    let (a, b) = (l.to_screen(x, arriba + 2.0), l.to_screen(x, suelo));
    luz::haz(
        a,
        b,
        l.len(8.0),
        l.len(92.0),
        fade(luz_, 0.34 + 0.20 * brillo),
        (1.0, 0.25),
    );
    resplandor(l, x, arriba - 6.0, 76.0, fade(luz_, 0.40 + 0.22 * brillo));
    rect(l, x - 2.4, arriba, 4.8, suelo - arriba, TINTA);
    rect(l, x - 6.0, suelo - 12.0, 12.0, 12.0, TINTA);
    circulo(l, x, arriba + 26.0, 4.2, TINTA);
    linea(
        l,
        (x - 13.0, arriba + 12.0),
        (x + 13.0, arriba + 12.0),
        2.2,
        TINTA,
    );
    // El fanal: mas ancho por arriba, con su sombrero.
    let fanal = |d: f32, c: Color| {
        let (y0, y1) = (arriba - 18.0 - d, arriba + 2.0 + d);
        tri(
            l,
            (x - 10.0 - d, y0),
            (x + 10.0 + d, y0),
            (x + 6.0 + d, y1),
            c,
        );
        tri(
            l,
            (x - 10.0 - d, y0),
            (x + 6.0 + d, y1),
            (x - 6.0 - d, y1),
            c,
        );
    };
    fanal(1.8, TINTA);
    fanal(0.0, mezcla(luz_, WHITE, 0.25 + 0.35 * brillo));
    linea(l, (x, arriba - 18.0), (x, arriba + 2.0), 1.4, TINTA);
    tri(
        l,
        (x - 14.0, arriba - 18.0),
        (x + 14.0, arriba - 18.0),
        (x, arriba - 30.0),
        TINTA,
    );
    circulo(l, x, arriba - 31.0, 2.4, TINTA);
}

// ---------------------------------------------------------------------------
// El Charleston: un club de jazz, con su sol Art Deco y su marquesina.
// ---------------------------------------------------------------------------

fn club(l: &Layout, alto: f32, t: f32, brillo: f32) {
    let muro = color_u8!(14, 30, 28, 255);
    fondo(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto,
        &[(0.0, muro), (1.0, color_u8!(34, 62, 52, 255))],
    );
    let oro = color_u8!(232, 186, 92, 255);
    // El muro, con sus columnas acanaladas y escalonadas.
    for lado in [-1.0, 1.0] {
        for (k, dx) in [312.0, 286.0, 262.0].into_iter().enumerate() {
            let x = 320.0 + lado * dx;
            let y = alto * (0.02 + 0.13 * k as f32);
            let c = mezcla(color_u8!(44, 84, 70, 255), TINTA, 0.18 * k as f32);
            rect(l, x - 12.0, y - 1.5, 24.0, alto - y + 2.0, TINTA);
            fondo(
                l,
                x - 10.8,
                y,
                21.6,
                alto - y,
                &[(0.0, c), (1.0, mezcla(c, TINTA, 0.55))],
            );
            for d in [-5.0, 0.0, 5.0] {
                linea(l, (x + d, y + 5.0), (x + d, alto), 1.1, fade(oro, 0.40));
            }
            rect(l, x - 12.0, y - 1.5, 24.0, 4.0, oro);
        }
    }

    // El sol Art Deco: rayos alternos desde el centro del escenario. Es EL
    // motivo de los anos veinte.
    let centro = (ARENA_W * 0.5, alto);
    let radio = alto * 0.97;
    resplandor(
        l,
        centro.0,
        centro.1,
        alto * 1.7,
        fade(oro, 0.24 + 0.16 * brillo),
    );
    circulo(l, centro.0, centro.1, radio + 7.0, TINTA);
    circulo(l, centro.0, centro.1, radio + 5.0, oro);
    circulo(l, centro.0, centro.1, radio + 1.2, TINTA);
    let rayos = 22;
    for i in 0..rayos {
        let (s0, c0) = sin_cos(PI + PI * i as f32 / rayos as f32);
        let (s1, c1) = sin_cos(PI + PI * (i + 1) as f32 / rayos as f32);
        let (dentro, fuera) = if i % 2 == 0 {
            (color_u8!(250, 208, 118, 255), color_u8!(158, 104, 42, 255))
        } else {
            (color_u8!(196, 138, 62, 255), color_u8!(82, 54, 32, 255))
        };
        let p = |c: f32, s: f32, r: f32| l.to_screen(centro.0 + c * r, centro.1 + s * r);
        let k = 0.72 + 0.28 * brillo;
        let r0 = alto * 0.10;
        luz::cuad(
            [
                p(c0, s0, r0),
                p(c1, s1, r0),
                p(c1, s1, radio),
                p(c0, s0, radio),
            ],
            [
                mezcla(fuera, dentro, k),
                mezcla(fuera, dentro, k),
                fuera,
                fuera,
            ],
        );
    }
    // La concha de la orquesta: arcos concentricos, con filo de oro.
    for k in [0.40, 0.56, 0.72] {
        arco(l, centro.0, centro.1, alto * k, 4.2, TINTA);
        arco(
            l,
            centro.0,
            centro.1,
            alto * k + 2.6,
            1.3,
            fade(color_u8!(255, 226, 150, 255), 0.75),
        );
    }

    // Las bombillas de la marquesina, corriendo. Una de cada tres encendida y
    // el patron avanza solo: es lo que hace que un club parezca abierto.
    let bombillas = 21;
    let paso = (t / 9.0) as usize;
    for i in 0..bombillas {
        let (s, c) = sin_cos(PI + PI * (i as f32 + 0.5) / bombillas as f32);
        let r = alto * 0.87;
        let viva = if (i + paso).is_multiple_of(3) {
            1.0
        } else {
            0.15
        };
        bombilla(
            l,
            centro.0 + c * r,
            centro.1 + s * r,
            3.4,
            color_u8!(255, 226, 150, 255),
            viva,
        );
    }
    salpicar(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto,
        fade(TINTA, 0.42),
        fade(TINTA, 0.16),
    );

    // El trio, delante del sol, cada uno en su grada con su atril.
    for (x, w, h) in [
        (210.0, 74.0, 10.0),
        (318.0, 60.0, 18.0),
        (414.0, 92.0, 10.0),
    ] {
        rect(
            l,
            x - w * 0.5 - 1.4,
            alto - h - 1.4,
            w + 2.8,
            h + 1.4,
            TINTA,
        );
        fondo(
            l,
            x - w * 0.5,
            alto - h,
            w,
            h,
            &[
                (0.0, color_u8!(52, 92, 76, 255)),
                (1.0, color_u8!(18, 36, 32, 255)),
            ],
        );
        linea(
            l,
            (x - w * 0.5, alto - h + 2.0),
            (x + w * 0.5, alto - h + 2.0),
            1.3,
            oro,
        );
    }
    musico(l, 204.0, alto - 10.0, Instrumento::Contrabajo, brillo);
    musico(l, 314.0, alto - 18.0, Instrumento::Trompeta, brillo);
    musico(l, 398.0, alto - 10.0, Instrumento::Bateria, brillo);
}

// ---------------------------------------------------------------------------
// El Cancan: el Moulin Rouge, con su molino y su telon.
// ---------------------------------------------------------------------------

fn moulin_rouge(l: &Layout, alto: f32, t: f32, brillo: f32) {
    fondo(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto,
        &[
            (0.0, color_u8!(34, 16, 46, 255)),
            (0.5, color_u8!(96, 32, 68, 255)),
            (1.0, color_u8!(196, 74, 84, 255)),
        ],
    );
    estrellas(
        l,
        0xE57,
        (70.0, 20.0, ARENA_W - 140.0, alto * 0.5),
        40,
        brillo,
    );
    let oro = color_u8!(236, 184, 92, 255);
    // Los tejados de Montmartre, lejos, con el Sacre-Coeur a medio hacer.
    let lejos = color_u8!(74, 28, 58, 255);
    let mut rng = Pcg32::new(0x40_27A7);
    let mut x = 60.0;
    while x < ARENA_W - 60.0 {
        let w = 26.0 + rng.next_f32() * 26.0;
        let h = alto * (0.20 + rng.next_f32() * 0.14);
        rect(l, x, alto - h, w + 0.5, h, lejos);
        tri(
            l,
            (x, alto - h),
            (x + w * 0.5, alto - h - 9.0),
            (x + w, alto - h),
            lejos,
        );
        for k in 0..2 {
            if rng.next_f32() < 0.5 {
                rect(
                    l,
                    x + 6.0 + k as f32 * 10.0,
                    alto - h + 9.0,
                    3.0,
                    5.0,
                    fade(LUZ, 0.8),
                );
            }
        }
        x += w;
    }
    for (dx, r, h) in [(0.0, 15.0, 0.44), (-22.0, 7.0, 0.34), (22.0, 7.0, 0.34)] {
        let c = l.to_screen(150.0 + dx, alto * (1.0 - h));
        draw_ellipse(c.x, c.y, l.len(r), l.len(r * 1.5), 0.0, lejos);
        rect(
            l,
            150.0 + dx - r,
            alto * (1.0 - h),
            r * 2.0,
            alto * h,
            lejos,
        );
    }

    // El molino: la casa, el tejado y las cuatro aspas girando. Que giren es
    // lo que hace que se reconozca sin letrero.
    let (rojo, rojo_bajo) = (color_u8!(206, 48, 52, 255), color_u8!(112, 22, 38, 255));
    let (cx, techo) = (ARENA_W * 0.5, alto * 0.50);
    resplandor(
        l,
        cx,
        alto * 0.62,
        220.0,
        fade(color_u8!(255, 110, 90, 255), 0.30 + 0.16 * brillo),
    );
    let casa = |d: f32, c: [Color; 2]| {
        let p = |x: f32, y: f32| l.to_screen(x, y);
        luz::cuad(
            [
                p(cx - 38.0 - d, techo - d),
                p(cx + 38.0 + d, techo - d),
                p(cx + 50.0 + d, alto),
                p(cx - 50.0 - d, alto),
            ],
            [c[0], c[0], c[1], c[1]],
        );
    };
    casa(2.2, [TINTA, TINTA]);
    casa(0.0, [rojo, rojo_bajo]);
    for k in 1..5 {
        let y = techo + (alto - techo) * k as f32 / 5.0;
        linea(l, (cx - 48.0, y), (cx + 48.0, y), 1.0, fade(TINTA, 0.40));
    }
    for x in [cx - 27.0, cx + 15.0] {
        let y = techo + 26.0;
        resplandor(l, x + 6.0, y + 8.0, 30.0, fade(LUZ, 0.35));
        rect(l, x - 1.5, y - 1.5, 15.0, 20.0, TINTA);
        fondo(
            l,
            x,
            y,
            12.0,
            17.0,
            &[
                (0.0, color_u8!(255, 224, 150, 255)),
                (1.0, color_u8!(236, 150, 82, 255)),
            ],
        );
        linea(l, (x + 6.0, y), (x + 6.0, y + 17.0), 1.2, TINTA);
    }
    tri(
        l,
        (cx - 50.0, techo + 2.0),
        (cx + 50.0, techo + 2.0),
        (cx, alto * 0.25),
        TINTA,
    );
    tri(
        l,
        (cx - 45.0, techo),
        (cx + 45.0, techo),
        (cx, alto * 0.27),
        color_u8!(134, 28, 42, 255),
    );
    tri(
        l,
        (cx, techo),
        (cx + 45.0, techo),
        (cx, alto * 0.27),
        color_u8!(94, 18, 36, 255),
    );

    let eje = (cx, alto * 0.38);
    let giro = t * 0.012;
    let lona = color_u8!(240, 214, 170, 255);
    for k in 0..4 {
        let (s, c) = sin_cos(giro + PI * 0.5 * k as f32);
        let (ps, pc) = (c, -s);
        let (largo, ancho) = (104.0, 15.0);
        let en = |r: f32, d: f32| (eje.0 + c * r + pc * d, eje.1 + s * r + ps * d);
        let q = |r: f32, d: f32| {
            let p = en(r, d);
            l.to_screen(p.0, p.1)
        };
        luz::cuad(
            [q(16.0, 0.0), q(16.0, ancho), q(largo, ancho), q(largo, 0.0)],
            [
                lona,
                mezcla(lona, rojo, 0.30),
                mezcla(lona, rojo, 0.42),
                lona,
            ],
        );
        linea(l, en(0.0, 0.0), en(largo, 0.0), 3.2, TINTA);
        linea(l, en(16.0, ancho), en(largo, ancho), 1.8, TINTA);
        for f in 0..6 {
            let r = 16.0 + (largo - 16.0) * f as f32 / 5.0;
            linea(l, en(r, 0.0), en(r, ancho), 1.5, TINTA);
        }
        // Y las bombillas del aspa, que es lo que se ve de noche.
        for f in 0..5 {
            let p = en(26.0 + f as f32 * 18.0, 0.0);
            bombilla(
                l,
                p.0,
                p.1,
                1.9,
                color_u8!(255, 214, 140, 255),
                0.65 + 0.35 * brillo,
            );
        }
    }
    circulo(l, eje.0, eje.1, 9.5, TINTA);
    circulo(l, eje.0, eje.1, 6.5, oro);
    salpicar(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto,
        fade(TINTA, 0.45),
        fade(TINTA, 0.12),
    );

    // El telon, a los lados, con sus pliegues y su bambalina de ondas arriba.
    let terciopelo = color_u8!(158, 24, 40, 255);
    telon(l, -4.0, 104.0, alto, 5, terciopelo, 0.42);
    telon(l, ARENA_W + 4.0, ARENA_W - 104.0, alto, 5, terciopelo, 0.42);
    for x in [59.0, ARENA_W - 59.0] {
        circulo(l, x, alto * 0.70, 6.0, TINTA);
        circulo(l, x, alto * 0.70, 4.6, oro);
        tri(
            l,
            (x - 4.0, alto * 0.72),
            (x + 4.0, alto * 0.72),
            (x, alto * 0.86),
            TINTA,
        );
        tri(
            l,
            (x - 2.6, alto * 0.73),
            (x + 2.6, alto * 0.73),
            (x, alto * 0.84),
            oro,
        );
    }
    bambalina(l, 9, 26.0, terciopelo, mezcla(oro, TINTA, 0.10));

    publico(l, alto, t, brillo);
}

/// El publico del Moulin Rouge, en primer termino y de espaldas.
///
/// Es EL recurso de Toulouse-Lautrec: la sala vista por detras de las cabezas
/// de los que miran, con sus chisteras y sus sombreros de plumas recortados en
/// negro. Aqui ademas cabecean al compas, que es lo que hace un publico que se
/// lo esta pasando bien. Y el escenario les dibuja el filo de luz.
fn publico(l: &Layout, alto: f32, t: f32, brillo: f32) {
    let filo = mezcla(TINTA, color_u8!(255, 120, 110, 255), 0.55 + 0.35 * brillo);
    for (c, d) in [(filo, -1.1), (TINTA, 0.0)] {
        let mut rng = Pcg32::new(0xA7_7E5D);
        let mut x = -6.0;
        let mut i = 0;
        while x < ARENA_W + 6.0 {
            let paso = 25.0 + rng.next_f32() * 13.0;
            let sombrero = rng.next_f32();
            // Cada uno cabecea a su aire, pero todos en el golpe.
            let vaiven = (t * 0.07 + i as f32 * 1.9).sin() * 1.5 + brillo * 2.0 * (i % 2) as f32;
            let (cx, cy) = (x + paso * 0.5, alto - 17.0 + vaiven + d);
            let hombros = l.to_screen(cx, alto + 3.0 + d);
            draw_ellipse(hombros.x, hombros.y, l.len(18.5), l.len(15.0), 0.0, c);
            let cabeza = l.to_screen(cx, cy);
            draw_ellipse(cabeza.x, cabeza.y, l.len(7.6), l.len(9.2), 0.0, c);
            if sombrero < 0.4 {
                // Chistera, algo mas ancha por arriba.
                rect(l, cx - 11.5, cy - 8.0, 23.0, 3.2, c);
                tri(
                    l,
                    (cx - 8.6, cy - 25.0),
                    (cx + 8.6, cy - 25.0),
                    (cx + 7.2, cy - 6.0),
                    c,
                );
                tri(
                    l,
                    (cx - 8.6, cy - 25.0),
                    (cx + 7.2, cy - 6.0),
                    (cx - 7.2, cy - 6.0),
                    c,
                );
            } else if sombrero < 0.75 {
                // El mono alto y las plumas, que se mecen.
                circulo(l, cx, cy - 11.0, 6.0, c);
                for (k, a) in [(0.0f32, 1.0f32), (0.45, 0.82), (0.9, 0.6)] {
                    let mut antes = (cx + 2.0, cy - 13.0);
                    for f in 1..=5 {
                        let f = f as f32 / 5.0;
                        let q = (
                            cx + 2.0 + (12.0 + 9.0 * k) * f + vaiven * f,
                            cy - 13.0 - 19.0 * a * (f * 2.4).sin(),
                        );
                        linea(l, antes, q, 3.4 * (1.2 - f * 0.8), c);
                        antes = q;
                    }
                }
            }
            x += paso;
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// El Flamenco: Sevilla al atardecer, con la Giralda y los farolillos.
// ---------------------------------------------------------------------------

fn sevilla(l: &Layout, alto: f32, t: f32, brillo: f32) {
    // El cielo de la tarde, de violeta a naranja: el unico decorado que no es
    // de noche ni de sala.
    fondo(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto * 0.66,
        &[
            (0.0, color_u8!(42, 22, 58, 255)),
            (0.40, color_u8!(116, 42, 66, 255)),
            (0.75, color_u8!(212, 92, 56, 255)),
            (1.0, color_u8!(248, 168, 88, 255)),
        ],
    );
    estrellas(l, 0x5E, (0.0, 0.0, ARENA_W, alto * 0.18), 16, brillo);
    let (sx, sy) = (170.0, alto * 0.52);
    resplandor(l, sx, sy, 230.0, fade(color_u8!(255, 206, 120, 255), 0.55));
    circulo(l, sx, sy, 27.0, color_u8!(255, 226, 156, 255));
    for (x, y, w) in [
        (250.0, 0.30, 80.0),
        (90.0, 0.36, 64.0),
        (380.0, 0.22, 70.0),
        (590.0, 0.34, 60.0),
    ] {
        let p = l.to_screen(x, alto * y);
        draw_ellipse(
            p.x,
            p.y,
            l.len(w),
            l.len(3.0),
            0.0,
            fade(color_u8!(255, 176, 120, 255), 0.45),
        );
        draw_ellipse(
            p.x + l.len(16.0),
            p.y - l.len(3.5),
            l.len(w * 0.6),
            l.len(3.4),
            0.0,
            fade(color_u8!(120, 44, 66, 255), 0.55),
        );
    }

    // La Giralda, a contraluz: la torre, el cuerpo de campanas, la linterna y
    // el Giraldillo arriba del todo. Con el filo de sol en el costado.
    let (piedra, sol) = (color_u8!(78, 32, 48, 255), color_u8!(240, 140, 84, 255));
    let (gx, luz_) = (468.0, color_u8!(255, 206, 120, 255));
    let cuerpo = |w: f32, a: f32, b: f32| {
        let p = l.to_screen(gx - w * 0.5, alto * a);
        let (pw, ph) = (l.len(w), l.len(alto * (b - a)));
        luz::de_lado(p.x, p.y, pw * 0.22, ph, sol, mezcla(piedra, sol, 0.25));
        luz::de_lado(
            p.x + pw * 0.22,
            p.y,
            pw * 0.78,
            ph,
            mezcla(piedra, sol, 0.18),
            piedra,
        );
    };
    cuerpo(48.0, 0.31, 0.75);
    cuerpo(54.0, 0.30, 0.325);
    cuerpo(34.0, 0.165, 0.31);
    cuerpo(39.0, 0.155, 0.175);
    cuerpo(20.0, 0.085, 0.16);
    let c = l.to_screen(gx, alto * 0.088);
    draw_ellipse(c.x, c.y, l.len(10.0), l.len(9.0), 0.0, piedra);
    linea(l, (gx, alto * 0.05), (gx, -3.0), 1.8, piedra);
    tri(l, (gx, -4.0), (gx + 9.0, 0.0), (gx, 3.0), sol);
    // Las campanas, con su arco encendido, y los ajimeces de la torre.
    for dx in [-10.0, 0.0, 10.0] {
        circulo(
            l,
            gx + dx,
            alto * 0.215,
            3.2,
            fade(luz_, 0.65 + 0.35 * brillo),
        );
        rect(
            l,
            gx + dx - 3.2,
            alto * 0.215,
            6.4,
            15.0,
            fade(luz_, 0.65 + 0.35 * brillo),
        );
    }
    for k in 0..2 {
        let y = alto * (0.38 + 0.12 * k as f32);
        for dx in [-4.0, 4.0] {
            circulo(l, gx + dx, y, 2.6, fade(luz_, 0.8));
            rect(l, gx + dx - 2.6, y, 5.2, 11.0, fade(luz_, 0.8));
        }
        for dx in [-15.0, 15.0] {
            rect(l, gx + dx - 5.0, y - 3.0, 10.0, 18.0, fade(TINTA, 0.22));
        }
    }
    // Las palmeras del Alcazar.
    let hoja = color_u8!(66, 30, 48, 255);
    for (px, py, r) in [(560.0, 0.30, 25.0), (606.0, 0.40, 20.0), (36.0, 0.34, 23.0)] {
        linea(l, (px + 3.0, alto * 0.70), (px, alto * py), 3.2, hoja);
        for k in 0..9 {
            let (s, c) = sin_cos(PI + PI * k as f32 / 8.0 + 0.04 * (t * 0.03 + px).sin());
            let mut antes = (px, alto * py);
            for f in 1..=4 {
                let f = f as f32 / 4.0;
                let q = (px + c * r * f, alto * py + s * r * 0.7 * f + 15.0 * f * f);
                linea(l, antes, q, 3.4 * (1.15 - f), hoja);
                antes = q;
            }
        }
    }

    // El patio, delante: el muro encalado de albero con sus arcos de
    // herradura, la cornisa de tejas y el zocalo de azulejo.
    let arriba = alto * 0.56;
    let (cal, cal_baja) = (color_u8!(204, 136, 74, 255), color_u8!(134, 70, 48, 255));
    fondo(
        l,
        0.0,
        arriba,
        ARENA_W,
        alto - arriba,
        &[(0.0, cal), (1.0, cal_baja)],
    );
    let teja = color_u8!(146, 58, 44, 255);
    let mut x = 0.0;
    while x < ARENA_W + 8.0 {
        circulo(l, x, arriba + 1.0, 6.4, TINTA);
        circulo(l, x, arriba, 5.2, mezcla(teja, sol, 0.25));
        x += 10.7;
    }
    rect(l, 0.0, arriba - 8.0, ARENA_W, 8.0, teja);
    linea(l, (0.0, arriba - 8.0), (ARENA_W, arriba - 8.0), 2.0, TINTA);
    let zocalo = alto - 20.0;
    rect(l, 0.0, zocalo, ARENA_W, 20.0, color_u8!(46, 66, 110, 255));
    let mut x = 5.0;
    while x < ARENA_W {
        let y = zocalo + 10.0;
        tri(
            l,
            (x - 5.0, y),
            (x, y - 7.0),
            (x + 5.0, y),
            color_u8!(196, 164, 112, 255),
        );
        tri(
            l,
            (x - 5.0, y),
            (x, y + 7.0),
            (x + 5.0, y),
            color_u8!(96, 132, 168, 255),
        );
        x += 10.0;
    }
    linea(l, (0.0, zocalo), (ARENA_W, zocalo), 1.8, TINTA);
    for cx in [64.0, 192.0, 320.0, 448.0, 576.0] {
        let (r, cy) = (29.0, arriba + 44.0);
        // Las dovelas, alternas: rojas y claras, como en la mezquita.
        for k in 0..11 {
            let a = |k: i32| sin_cos(PI * 0.88 + PI * 1.24 * k as f32 / 11.0);
            let ((s0, c0), (s1, c1)) = (a(k), a(k + 1));
            let p = |c: f32, s: f32, r: f32| l.to_screen(cx + c * r, cy + s * r);
            let c = if k % 2 == 0 {
                color_u8!(158, 50, 44, 255)
            } else {
                color_u8!(232, 196, 140, 255)
            };
            luz::cuad(
                [
                    p(c0, s0, r),
                    p(c1, s1, r),
                    p(c1, s1, r + 9.0),
                    p(c0, s0, r + 9.0),
                ],
                [c; 4],
            );
        }
        circulo(l, cx, cy, r + 1.0, TINTA);
        let hueco = [
            (0.0, color_u8!(66, 26, 44, 255)),
            (1.0, color_u8!(34, 16, 30, 255)),
        ];
        circulo(l, cx, cy, r - 0.6, hueco[0].1);
        rect(
            l,
            cx - r * 0.86 - 1.6,
            cy + 8.0,
            r * 1.72 + 3.2,
            alto - cy,
            TINTA,
        );
        fondo(
            l,
            cx - r * 0.86,
            cy + 4.0,
            r * 1.72,
            alto - cy - 4.0,
            &hueco,
        );
        // Un farol dentro, y su luz en el arco.
        resplandor(l, cx, cy - 4.0, 34.0, fade(luz_, 0.42 + 0.26 * brillo));
        linea(l, (cx, cy - r), (cx, cy - 9.0), 1.0, TINTA);
        rect(l, cx - 3.6, cy - 9.0, 7.2, 9.4, TINTA);
        rect(l, cx - 2.4, cy - 7.8, 4.8, 7.0, mezcla(luz_, WHITE, 0.4));
    }
    // La buganvilla que se descuelga del tejado.
    let mut rng = Pcg32::new(0xB06A);
    for (x, n) in [(124.0, 46), (508.0, 54)] {
        for _ in 0..n {
            let (a, b) = (rng.range_f32(-1.0, 1.0), rng.next_f32());
            let q = (x + a * 34.0 * (1.0 - b * 0.55), arriba - 9.0 + b * 40.0);
            let c = [
                color_u8!(196, 40, 92, 255),
                color_u8!(232, 82, 128, 255),
                color_u8!(66, 72, 48, 255),
            ][(b * 97.0) as usize % 3];
            circulo(l, q.0, q.1, 2.2 + a.abs() * 1.6, mezcla(c, TINTA, 0.18));
        }
    }
    salpicar(
        l,
        0.0,
        0.0,
        ARENA_W,
        alto,
        fade(TINTA, 0.34),
        fade(TINTA, 0.16),
    );

    // Los farolillos de la feria, colgando en guirnalda: rojos y blancos con
    // lunares, y se encienden en el golpe. Se mecen a su aire.
    let rojo = color_u8!(214, 40, 48, 255);
    let blanco = color_u8!(246, 232, 206, 255);
    for (fila, y0) in [(0usize, alto * 0.10), (1, alto * 0.30)] {
        let n = 9;
        let sitio = |i: f32| {
            let f = (i + 0.5) / n as f32;
            (f * ARENA_W, y0 + (f * PI).sin() * 16.0 - 11.0)
        };
        for i in -1..n {
            linea(l, sitio(i as f32), sitio(i as f32 + 1.0), 1.2, TINTA);
        }
        for i in 0..n {
            let (x, y) = sitio(i as f32);
            let (meneo, _) = sin_cos(t * 0.05 + i as f32 * 0.9 + fila as f32);
            let (x, y) = (x + meneo * 1.4, y + 11.0);
            let color = if (i as usize + fila).is_multiple_of(2) {
                rojo
            } else {
                blanco
            };
            let lunar = if color == rojo { blanco } else { rojo };
            resplandor(
                l,
                x,
                y,
                30.0,
                fade(mezcla(color, LUZ, 0.5), 0.26 + 0.24 * brillo),
            );
            let p = l.to_screen(x, y);
            draw_ellipse(p.x, p.y, l.len(9.4), l.len(8.6), 0.0, TINTA);
            draw_ellipse(
                p.x,
                p.y,
                l.len(8.0),
                l.len(7.2),
                0.0,
                mezcla(color, WHITE, 0.10 * brillo),
            );
            for d in [-4.6, 0.0, 4.6] {
                draw_ellipse_lines(
                    p.x,
                    p.y,
                    l.len(d + 0.01).abs().max(0.6),
                    l.len(7.2),
                    0.0,
                    1.0,
                    fade(TINTA, 0.25),
                );
            }
            for (dx, dy) in [(-3.4, -2.0), (3.0, 1.4), (-1.0, 4.0), (1.4, -4.4)] {
                circulo(l, x + dx, y + dy, 1.2, lunar);
            }
            rect(l, x - 3.4, y - 10.4, 6.8, 2.6, TINTA);
            rect(l, x - 2.6, y + 7.8, 5.2, 2.0, TINTA);
        }
    }

    // Y el cuadro, delante de los arcos: uno al cajon y otro dando palmas.
    musico(l, 196.0, alto, Instrumento::Cajon, brillo);
    musico(l, 286.0, alto, Instrumento::Palmas, brillo);
}

// ---------------------------------------------------------------------------
// Los musicos: siluetas de tinta que tocan al compas.
//
// Un decorado quieto es un papel pintado. Cuphead llena sus fondos de gente que
// se mueve, y aqui la gente obvia es la que toca: la musica que suena la esta
// tocando alguien. Son siluetas planas —cabeza, torso y el instrumento—, que es
// como un cartel resuelve una orquesta, y cabecean con el mismo pulso que
// mueve los focos.
// ---------------------------------------------------------------------------

/// Que toca cada uno. Cambia el instrumento y la postura, nada mas.
#[derive(Clone, Copy)]
pub(crate) enum Instrumento {
    Bandoneon,
    Contrabajo,
    Trompeta,
    Bateria,
    Violin,
    Violonchelo,
    /// Sentado encima y pegandole con las manos.
    Cajon,
    /// De pie, con las manos juntandose en el golpe.
    Palmas,
}

/// Un musico con los pies en `(x, suelo)`. `brillo` es el pulso del compas: en
/// el golpe cabecea, y es lo que hace que parezca que esta tocando.
///
/// Van a contraluz: la misma silueta debajo, corrida un pelo hacia la luz, les
/// dibuja un filo. Sin el, una figura negra sobre un decorado oscuro es un
/// agujero.
pub(crate) fn musico(l: &Layout, x: f32, suelo: f32, que: Instrumento, brillo: f32) {
    let filo = mezcla(TINTA, LUZ, 0.45 + 0.25 * brillo);
    silueta(l, x - 1.0, suelo - 1.0, que, brillo, filo);
    silueta(l, x, suelo, que, brillo, TINTA);
}

fn silueta(l: &Layout, x: f32, suelo: f32, que: Instrumento, brillo: f32, c: Color) {
    let golpe = brillo * 2.5;
    let sentado = matches!(
        que,
        Instrumento::Bandoneon
            | Instrumento::Bateria
            | Instrumento::Violonchelo
            | Instrumento::Cajon
    );
    // Sentado, las caderas bajan y se ve la silla.
    let cadera = if sentado { suelo - 20.0 } else { suelo - 30.0 };
    let hombros = cadera - 26.0;
    let cabeza = (x + golpe * 0.4, hombros - 9.0 + golpe);

    // Piernas y, si esta sentado, la silla. El del cajon se sienta en el.
    if matches!(que, Instrumento::Cajon) {
        rect(l, x - 11.0, cadera, 22.0, suelo - cadera, c);
        linea(l, (x + 4.0, cadera), (x + 16.0, cadera + 4.0), 4.0, c);
        linea(l, (x + 16.0, cadera + 4.0), (x + 16.0, suelo), 4.0, c);
    } else if sentado {
        rect(l, x - 12.0, cadera, 24.0, 4.0, c);
        linea(l, (x - 10.0, cadera), (x - 10.0, suelo), 2.5, c);
        linea(l, (x + 10.0, cadera), (x + 10.0, suelo), 2.5, c);
        linea(l, (x - 4.0, cadera), (x + 6.0, cadera + 4.0), 4.0, c);
        linea(l, (x + 6.0, cadera + 4.0), (x + 6.0, suelo), 4.0, c);
    } else {
        linea(l, (x - 4.0, cadera), (x - 6.0, suelo), 4.5, c);
        linea(l, (x + 4.0, cadera), (x + 6.0, suelo), 4.5, c);
    }
    // Los hombros redondos, el torso, un trapecio, y la cabeza.
    let h = l.to_screen(x, hombros + 1.5);
    draw_ellipse(h.x, h.y, l.len(9.6), l.len(4.4), 0.0, c);
    tri(
        l,
        (x - 9.0, hombros),
        (x + 9.0, hombros),
        (x + 6.0, cadera),
        c,
    );
    tri(
        l,
        (x - 9.0, hombros),
        (x + 6.0, cadera),
        (x - 6.0, cadera),
        c,
    );
    linea(l, (x, hombros), (cabeza.0, cabeza.1), 4.6, c);
    let h = l.to_screen(cabeza.0, cabeza.1 - 0.6);
    draw_ellipse(h.x, h.y, l.len(6.0), l.len(7.2), 0.0, c);

    match que {
        // El fuelle se abre y se cierra con el compas: es EL gesto del tango.
        Instrumento::Bandoneon => {
            let abre = 10.0 + brillo * 8.0;
            let y = cadera - 12.0;
            rect(l, x - abre - 7.0, y - 7.0, 7.0, 14.0, c);
            rect(l, x + abre, y - 7.0, 7.0, 14.0, c);
            let pliegues = 5;
            for k in 0..pliegues {
                let f0 = k as f32 / pliegues as f32;
                let f1 = (k as f32 + 0.5) / pliegues as f32;
                let xa = x - abre + 2.0 * abre * f0;
                let xb = x - abre + 2.0 * abre * f1;
                linea(l, (xa, y - 6.0), (xb, y + 6.0), 1.5, c);
                linea(
                    l,
                    (xb, y + 6.0),
                    (xb + abre / pliegues as f32, y - 6.0),
                    1.5,
                    c,
                );
            }
        }
        // El contrabajo, mas alto que el que lo toca, y el arco.
        Instrumento::Contrabajo => {
            let (bx, by) = (x + 14.0, suelo - 22.0);
            circulo(l, bx, by, 13.0, c);
            circulo(l, bx, by - 18.0, 10.0, c);
            linea(l, (bx, by - 26.0), (bx - 3.0, by - 62.0), 3.0, c);
            linea(l, (bx, suelo - 8.0), (bx, suelo), 2.0, c);
            let arco = (x - 2.0, cadera - 6.0 + golpe * 2.0);
            linea(l, arco, (bx + 16.0, by + 2.0), 1.5, c);
        }
        // La trompeta, apuntando arriba en el golpe.
        Instrumento::Trompeta => {
            let boca = (cabeza.0 + 6.0, cabeza.1 + 2.0);
            let pabellon = (boca.0 + 26.0, boca.1 - 6.0 - brillo * 10.0);
            linea(l, boca, pabellon, 3.0, c);
            let (dx, dy) = (pabellon.0 - boca.0, pabellon.1 - boca.1);
            let n = (dx * dx + dy * dy).sqrt().max(0.001);
            let (px, py) = (-dy / n * 7.0, dx / n * 7.0);
            tri(
                l,
                (pabellon.0 - dx / n * 8.0, pabellon.1 - dy / n * 8.0),
                (pabellon.0 + px, pabellon.1 + py),
                (pabellon.0 - px, pabellon.1 - py),
                c,
            );
        }
        // El violin, al hombro, y el arco que va y viene con el compas.
        Instrumento::Violin => {
            let hombro = (x - 4.0, hombros + 2.0);
            let voluta = (hombro.0 - 22.0, hombro.1 + 8.0);
            linea(l, hombro, voluta, 6.0, c);
            circulo(l, hombro.0 - 4.0, hombro.1 + 2.0, 5.0, c);
            let ida = brillo * 14.0;
            linea(
                l,
                (x - 20.0 + ida, hombro.1 - 10.0),
                (x + 8.0 + ida, hombro.1 + 8.0),
                1.5,
                c,
            );
        }
        // El violonchelo, entre las rodillas, y su arco en horizontal.
        Instrumento::Violonchelo => {
            let (bx, by) = (x - 8.0, suelo - 14.0);
            circulo(l, bx, by, 9.0, c);
            circulo(l, bx, by - 13.0, 7.0, c);
            linea(l, (bx, by - 18.0), (bx - 1.0, by - 44.0), 2.5, c);
            linea(l, (bx, suelo - 5.0), (bx, suelo), 2.0, c);
            let ida = brillo * 12.0;
            linea(
                l,
                (bx - 16.0 + ida, by - 8.0),
                (bx + 14.0 + ida, by - 11.0),
                1.5,
                c,
            );
        }
        // El cajon: las manos bajan a la tapa de delante en el golpe.
        Instrumento::Cajon => {
            let mano = (x + 6.0, cadera + 4.0 - (1.0 - brillo) * 6.0);
            linea(l, (x + 4.0, hombros + 4.0), mano, 2.5, c);
            linea(l, (x - 4.0, hombros + 4.0), (mano.0 - 6.0, mano.1), 2.5, c);
        }
        // Las palmas: los brazos se cierran delante del pecho en el golpe.
        Instrumento::Palmas => {
            let abre = 3.0 + (1.0 - brillo) * 9.0;
            let y = hombros + 8.0;
            linea(l, (x - 7.0, hombros + 3.0), (x - abre, y), 2.5, c);
            linea(l, (x + 7.0, hombros + 3.0), (x + abre, y), 2.5, c);
        }
        // La bateria: el bombo delante y el platillo, que salta en el golpe.
        Instrumento::Bateria => {
            circulo(l, x + 20.0, suelo - 13.0, 13.0, c);
            circulo(
                l,
                x + 20.0,
                suelo - 13.0,
                8.0,
                fade(color_u8!(214, 170, 84, 255), 0.8),
            );
            let platillo = suelo - 50.0 - golpe;
            linea(l, (x + 34.0, suelo), (x + 34.0, platillo), 2.0, c);
            linea(l, (x + 24.0, platillo), (x + 44.0, platillo - 2.0), 3.0, c);
            linea(
                l,
                (x + 6.0, hombros + 6.0),
                (x + 26.0, platillo + 4.0),
                2.5,
                c,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Primitivas en coordenadas de arena. Cuatro lineas cada una, y ahorran que
// cada decorado tenga que saber de pixeles.
// ---------------------------------------------------------------------------

pub(crate) fn rect(l: &Layout, x: f32, y: f32, w: f32, h: f32, c: Color) {
    let p = l.to_screen(x, y);
    draw_rectangle(p.x, p.y, l.len(w), l.len(h), c);
}

pub(crate) fn circulo(l: &Layout, x: f32, y: f32, r: f32, c: Color) {
    let p = l.to_screen(x, y);
    draw_circle(p.x, p.y, l.len(r), c);
}

pub(crate) fn tri(l: &Layout, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
    let p = |q: (f32, f32)| l.to_screen(q.0, q.1);
    draw_triangle(p(a), p(b), p(c), color);
}

pub(crate) fn linea(l: &Layout, a: (f32, f32), b: (f32, f32), g: f32, c: Color) {
    let (p, q) = (l.to_screen(a.0, a.1), l.to_screen(b.0, b.1));
    draw_line(p.x, p.y, q.x, q.y, l.len(g).max(1.0), c);
}

/// La mitad de arriba de un circulo: arcos, cupulas y conchas.
pub(crate) fn arco(l: &Layout, x: f32, y: f32, r: f32, g: f32, c: Color) {
    let p = l.to_screen(x, y);
    draw_arc(p.x, p.y, 40, l.len(r), 180.0, l.len(g).max(1.0), 180.0, c);
}
