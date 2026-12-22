//! Los rotulos y los cartones: la letra grande del juego.
//!
//! La Poiret es la letra justa —Art Deco, de 1930— pero es de un trazo tan
//! fino que en grande no manda: "SE ACABO" a sesenta puntos se leia menos que
//! la barra de debajo. Un cartel de la epoca la engordaria, la perfilaria y le
//! pondria canto, y eso es lo que hace esto, con la misma fuente y a base de
//! pasadas: engordar una letra es pintarla corrida un poco hacia cada lado.

use macroquad::prelude::*;

use crate::draw::{self, rombo};
use crate::fuentes::{self, Cara};
use crate::luz::{self, fade, mezcla};
use crate::paleta::{ORO, TINTA};

/// La crema de la cara de los rotulos.
const CREMA: Color = color_u8!(255, 246, 222, 255);

/// Un texto centrado en `cx` con el trazo `r` pixeles mas gordo por cada lado.
pub(crate) fn gordo(s: &str, cx: f32, y: f32, tam: f32, r: f32, c: Color) {
    let n = if r > 2.5 { 14 } else { 8 };
    for i in 0..n {
        let d = Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU) * r;
        fuentes::centrado(s, cx + d.x, y + d.y, tam, Cara::Titulo, c);
    }
}

/// El tamano al que `s` cabe en `ancho`, sin pasar de `tam`.
pub(crate) fn a_medida(s: &str, tam: f32, ancho: f32, cara: Cara) -> f32 {
    tam * (ancho / fuentes::medir(s, tam, cara).width.max(1.0)).min(1.0)
}

/// Un rotulo con todo: sombra, canto de `canto`, contorno de tinta y la cara en
/// crema. `y` es la base de la letra, en pixeles.
pub(crate) fn rotulo(s: &str, cx: f32, y: f32, tam: f32, canto: Color, a: f32) {
    let u = tam / 100.0;
    gordo(
        s,
        cx + 7.0 * u,
        y + 9.0 * u,
        tam,
        4.6 * u,
        fade(TINTA, 0.10 * a),
    );
    let hondo = mezcla(canto, TINTA, 0.42);
    // El canto, a pasos de dos pixeles o menos: mas largos se ven los escalones.
    let n = (3.3 * u).ceil().max(3.0);
    for k in (1..=n as u32).rev() {
        let d = k as f32 / n * 6.6 * u;
        gordo(s, cx + d * 0.8, y + d, tam, 5.6 * u, fade(TINTA, a));
        gordo(s, cx + d * 0.8, y + d, tam, 3.8 * u, fade(hondo, a));
    }
    gordo(s, cx, y, tam, 5.4 * u, fade(TINTA, a));
    gordo(s, cx, y, tam, 3.0 * u, fade(canto, a));
    gordo(s, cx, y, tam, 1.5 * u, fade(CREMA, a));
}

/// Un carton de cartel centrado en `c`: rayos en la `tinta` del baile y una
/// franja negra al pie, donde va la letra pequena. `franja` es lo que ocupa, de
/// 0 a 1. Devuelve donde empieza.
pub(crate) fn carton(c: Vec2, medio: Vec2, tinta: Color, franja: f32, giro: f32, u: f32) -> f32 {
    let r = Rect::new(c.x - medio.x, c.y - medio.y, medio.x * 2.0, medio.y * 2.0);
    let marco = |g: f32, c: Color| {
        draw_rectangle(r.x - g, r.y - g, r.w + g * 2.0, r.h + g * 2.0, c);
    };
    luz::halo(
        c + vec2(0.0, 10.0 * u),
        medio.x * 1.35,
        medio.y * 1.7,
        fade(TINTA, 0.9),
    );
    marco(9.0 * u, TINTA);
    marco(6.5 * u, ORO);
    marco(4.0 * u, TINTA);
    let corte = r.y + r.h * (1.0 - franja);
    let arriba = Rect::new(r.x, r.y, r.w, corte - r.y);
    draw::rayos(
        arriba,
        arriba.center(),
        mezcla(tinta, TINTA, 0.12),
        giro,
        0.3,
    );
    luz::degradado(
        r.x,
        corte,
        r.w,
        r.y + r.h - corte,
        &[
            (0.0, color_u8!(40, 25, 30, 255)),
            (1.0, color_u8!(24, 15, 20, 255)),
        ],
    );
    draw_rectangle(r.x, corte - 1.5 * u, r.w, 3.0 * u, TINTA);
    draw_rectangle(r.x, corte + 1.5 * u, r.w, 1.6 * u, ORO);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = c + vec2(sx * (medio.x + 6.0 * u), sy * (medio.y + 6.0 * u));
        rombo(p, 13.0 * u, TINTA);
        rombo(p, 10.5 * u, ORO);
        rombo(p, 5.0 * u, tinta);
    }
    corte
}

/// Dos filetes de oro con un rombo en medio, para partir un carton.
pub(crate) fn filete(cx: f32, y: f32, medio: f32, u: f32, a: f32) {
    for s in [-1.0, 1.0] {
        draw_line(
            cx + s * 12.0 * u,
            y,
            cx + s * medio,
            y,
            1.6 * u,
            fade(ORO, a),
        );
    }
    rombo(vec2(cx, y), 5.0 * u, fade(ORO, a));
}

/// Rayos de luz que giran despacio detras de un rotulo.
pub(crate) fn gloria(c: Vec2, r: f32, tinta: Color, giro: f32, a: f32) {
    let n = 12;
    for i in 0..n {
        let d = Vec2::from_angle(giro + i as f32 / n as f32 * std::f32::consts::TAU);
        luz::haz(
            c,
            c + d * r,
            r * 0.01,
            r * 0.13,
            fade(tinta, 0.55 * a),
            (1.0, 0.0),
        );
    }
    luz::halo(c, r * 0.8, r * 0.5, fade(tinta, 0.55 * a));
}
