//! El aire de los paseos: lo que hay entre las cosas y la luz que les da.
//!
//! Las calles eran recortables: cielo a franjas, fachadas de un color y todo
//! igual de cerca. Lo que separa un plano de otro en una calle de noche no es
//! el dibujo, es el aire —lo lejano se aclara y se funde con el cielo— y la
//! luz: una ventana encendida alumbra la pared de al lado y una farola, la
//! acera.
//!
//! Son piezas sueltas que cada ciudad usa con sus colores. Ninguna sabe en que
//! calle esta.

use macroquad::prelude::*;
use vals_core::paseo::{PaseoDef, VISTA_H, VISTA_W};
use vals_core::rng::Pcg32;

use crate::draw::Layout;
use crate::luz::{self, draw_ellipse, fade, halo, haz, mezcla};
use crate::paleta::{LUZ, TINTA};

/// El cielo entero: el degradado de `paradas` (hasta abajo del todo), las
/// estrellas y el salpicado. Quieto: esta tan lejos que moverlo seria mentir.
pub(crate) fn cielo(l: &Layout, paradas: &[(f32, Color)], semilla: u64, n: usize, pulso: f32) {
    let o = l.to_screen(0.0, 0.0);
    let (w, h) = (l.len(VISTA_W), l.len(VISTA_H));
    luz::degradado(o.x, o.y, w, h, paradas);
    let mut rng = Pcg32::new(semilla);
    for i in 0..n {
        let x = rng.next_f32() * VISTA_W;
        let y = rng.next_f32().powf(1.5) * 280.0;
        let r = 0.6 + rng.next_f32().powi(4) * 1.7;
        // Se apagan hacia el horizonte, y una de cada cuatro titila.
        let titila = if i % 4 == 0 { 0.45 * pulso } else { 0.0 };
        let a = (0.30 + 0.45 * rng.next_f32() + titila) * (1.0 - y / 340.0);
        let p = l.to_screen(x, y);
        let c = color_u8!(246, 236, 212, 255);
        if r > 1.6 {
            halo(p, l.len(r * 5.0), l.len(r * 5.0), fade(c, 0.30 * a));
        }
        luz::draw_circle(p.x, p.y, l.len(r), fade(c, a));
    }
    luz::salpicar(o.x, o.y, w, h * 0.8, fade(TINTA, 0.42), fade(TINTA, 0.0));
}

/// La luna llena o el sol: el disco, su resplandor ancho y las manchas.
pub(crate) fn astro(l: &Layout, x: f32, y: f32, r: f32, c: Color, aura: Color) {
    let p = l.to_screen(x, y);
    halo(p, l.len(r * 5.2), l.len(r * 5.2), fade(aura, 0.40));
    halo(p, l.len(r * 2.1), l.len(r * 2.1), fade(aura, 0.55));
    luz::draw_circle(p.x, p.y, l.len(r), c);
    let mancha = fade(mezcla(c, aura, 0.55), 0.50);
    for (dx, dy, k) in [
        (-0.34, -0.20, 0.24),
        (0.22, 0.28, 0.30),
        (0.38, -0.34, 0.13),
        (-0.22, 0.42, 0.15),
        (0.02, -0.56, 0.10),
    ] {
        let q = p + vec2(dx, dy) * l.len(r);
        luz::draw_circle(q.x, q.y, l.len(r * k), mancha);
    }
}

/// Nubes finas y largas, en dos tonos: el cuerpo y el filo que coge la luz.
pub(crate) fn nubes(l: &Layout, sitios: &[(f32, f32, f32)], cuerpo: Color, filo: Color) {
    for &(x, y, w) in sitios {
        for (dx, dy, k, g) in [
            (0.0, 0.0, 1.0, 5.0),
            (0.34, -5.0, 0.55, 5.5),
            (-0.36, -3.0, 0.42, 4.0),
        ] {
            let p = l.to_screen(x + w * dx, y + dy);
            draw_ellipse(p.x, p.y - l.len(1.6), l.len(w * k), l.len(g), 0.0, filo);
            draw_ellipse(p.x, p.y, l.len(w * k), l.len(g), 0.0, cuerpo);
        }
    }
}

/// El aire que hay delante de un plano: se espesa hacia abajo, de `y0` a `y1`,
/// y es lo que manda ese plano para atras.
pub(crate) fn bruma(l: &Layout, y0: f32, y1: f32, c: Color, a: f32) {
    let o = l.to_screen(0.0, y0);
    let w = l.len(VISTA_W);
    luz::degradado(
        o.x,
        o.y,
        w,
        l.len(y1 - y0),
        &[(0.0, fade(c, 0.0)), (1.0, fade(c, a))],
    );
    if y1 < VISTA_H {
        let p = l.to_screen(0.0, y1);
        draw_rectangle(p.x, p.y, w, l.len(VISTA_H - y1), fade(c, a));
    }
}

/// Un muro: claro arriba, donde le da el cielo, oscuro al pie y salpicado. El
/// salpicado va con el muro y no con la pantalla: al andar, no resbala.
pub(crate) fn pared(l: &Layout, x: f32, y: f32, w: f32, h: f32, c: Color) {
    let p = l.to_screen(x, y);
    let (pw, ph) = (l.len(w), l.len(h));
    luz::degradado(
        p.x,
        p.y,
        pw,
        ph,
        &[
            (0.0, mezcla(c, WHITE, 0.09)),
            (0.45, c),
            (1.0, mezcla(c, TINTA, 0.48)),
        ],
    );
    // Sobre cal, la misma tinta mancha el doble: se carga menos el cepillo.
    let claro = (c.r + c.g + c.b) / 3.0;
    let k = c.a * (1.0 - claro).powi(2) * 1.45;
    luz::salpicar_en(
        Rect::new(p.x, p.y, pw, ph),
        l.to_screen(0.0, 0.0),
        fade(TINTA, 0.08 * k),
        fade(TINTA, 0.42 * k),
    );
}

/// Un cristal. Si esta encendido (que lo dice su color), lleva la luz de
/// dentro, mas blanca arriba, y su resplandor en la pared; y si no, un reflejo
/// en diagonal, que es lo que hace que un cristal apagado no sea un agujero.
pub(crate) fn cristal(l: &Layout, x: f32, y: f32, w: f32, h: f32, c: Color) {
    let p = l.to_screen(x, y);
    let (pw, ph) = (l.len(w), l.len(h));
    if encendido(c) {
        let r = l.len(w.max(h) * 1.15);
        halo(p + vec2(pw, ph) * 0.5, r, r, fade(LUZ, 0.26 * c.a));
        luz::degradado(
            p.x,
            p.y,
            pw,
            ph,
            &[
                (0.0, claror(c)),
                (0.55, fade(c, 1.0)),
                (1.0, fade(mezcla(c, color_u8!(196, 92, 44, 255), 0.55), 1.0)),
            ],
        );
    } else {
        draw_rectangle(p.x, p.y, pw, ph, c);
        let b = fade(color_u8!(170, 186, 220, 255), 0.13);
        luz::cuad(
            [
                p + vec2(pw * 0.42, 0.0),
                p + vec2(pw * 0.80, 0.0),
                p + vec2(pw * 0.34, ph),
                p + vec2(0.0, ph),
            ],
            [b, b, fade(b, 0.2), fade(b, 0.2)],
        );
    }
}

/// La parte de arriba de un cristal: para rematar en arco una ventana sin que
/// se note el corte.
pub(crate) fn claror(c: Color) -> Color {
    if encendido(c) {
        fade(mezcla(c, color_u8!(255, 246, 214, 255), 0.55), 1.0)
    } else {
        c
    }
}

/// Si un color es el de una ventana con luz: amarillo y bien claro.
fn encendido(c: Color) -> bool {
    c.r > 0.85 && c.b < 0.60 && c.a > 0.45
}

/// La luz de una farola: el haz hasta la acera, el resplandor del farol y el
/// charco en el suelo. `y` es donde esta el farol y `suelo` donde da.
pub(crate) fn luz_de_farola(l: &Layout, x: f32, y: f32, suelo: f32, ancho: f32, pulso: f32) {
    let k = 0.75 + 0.45 * pulso;
    haz(
        l.to_screen(x, y),
        l.to_screen(x, suelo),
        l.len(9.0),
        l.len(ancho),
        fade(LUZ, 0.34 * k),
        (1.0, 0.35),
    );
    halo(
        l.to_screen(x, y - 10.0),
        l.len(92.0),
        l.len(92.0),
        fade(LUZ, 0.44 * k),
    );
    halo(
        l.to_screen(x, suelo - 2.0),
        l.len(ancho * 1.25),
        l.len(17.0),
        fade(LUZ, 0.46 * k),
    );
}

/// La sombra de quien anda: en la acera, y mas floja cuanto mas alto vuela. En
/// un foso no hay donde darla.
pub(crate) fn sombra(l: &Layout, def: &PaseoDef, x: f32, pies: f32, medio: f32) {
    if !def.hay_suelo(x) {
        return;
    }
    let y = def.altura(x);
    let alto = ((y - pies) / 190.0).clamp(0.0, 1.0);
    let k = (1.0 - alto) * (1.0 - alto);
    let r = medio * (1.0 + alto * 0.8);
    halo(
        l.to_screen(x, y + 3.0),
        l.len(r * 1.5),
        l.len(r * 0.30),
        fade(TINTA, 0.85 * k),
    );
}

/// El remate del suelo: el canto de arriba coge luz y hacia abajo se va
/// perdiendo. Se pinta encima de la acera y debajo de quien la pisa.
pub(crate) fn suelo(l: &Layout, desde: f32) {
    let p = l.to_screen(0.0, desde);
    let (w, h) = (l.len(VISTA_W), l.len(VISTA_H - desde));
    luz::degradado(
        p.x,
        p.y,
        w,
        h,
        &[
            (0.0, fade(TINTA, 0.0)),
            (0.30, fade(TINTA, 0.06)),
            (1.0, fade(TINTA, 0.46)),
        ],
    );
}

/// Los bordes de la vista, apenas oscurecidos —por ahi entran los enemigos y se
/// ven venir los fosos—, y una sombra arriba para que el HUD se lea sobre
/// cualquier cielo.
pub(crate) fn remate(l: &Layout) {
    let o = l.to_screen(0.0, 0.0);
    let (w, h) = (l.len(VISTA_W), l.len(VISTA_H));
    luz::vineta(o.x, o.y, w, h, color_u8!(10, 5, 8, 255), 0.34);
    luz::degradado(
        o.x,
        o.y,
        w,
        l.len(64.0),
        &[(0.0, fade(TINTA, 0.55)), (1.0, fade(TINTA, 0.0))],
    );
}
