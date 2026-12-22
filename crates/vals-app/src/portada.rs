//! La portada: el cartel de la funcion.
//!
//! El menu era el replay de fondo con un velo negro y las letras encima: una
//! captura oscurecida. Ahora es un cartel. El telon abierto, el titulo
//! dibujado, los cinco jefes asomando por detras y ella delante, en el foco.
//!
//! El titulo no es de ninguna de las dos fuentes. La Poiret es preciosa y
//! finisima, y un titulo tiene que verse desde la otra acera: son cuatro letras
//! Deco hechas aqui, de palo grueso y palo fino, con su filete por dentro.

use macroquad::prelude::*;
use std::f32::consts::PI;
use vals_core::boss::BAILES;
use vals_core::{ARENA_H, ARENA_W, World};

use crate::acciones::Nombres;
use crate::draw::{self, Layout};
use crate::escenarios::{self, linea};
use crate::fuentes::{self, Cara};
use crate::glifos::{self, Trozo, txg};
use crate::idioma::{Texto, tx, txf};
use crate::jefes;
use crate::luz::{self, fade, halo, haz, mezcla};
use crate::paleta::{self, LUZ, PAPEL, TINTA};
use crate::protagonista;
use crate::skeleton;
use crate::suelos;

const ORO: Color = color_u8!(236, 186, 92, 255);
const TERCIOPELO: Color = color_u8!(166, 24, 42, 255);
/// Donde acaba la pared y empieza la tarima.
const HORIZONTE: f32 = 596.0;
/// Donde se planta ella.
const PIES: f32 = 634.0;
/// Segundos que esta puesto cada cartel de los lados.
const CARTEL: f64 = 7.0;

/// El menu, con los controles de lo que se este usando.
///
/// La lista es **la del teclado o la del mando, nunca las dos**. Enterarse de
/// que el super era el triangulo probando los cuatro botones es exactamente lo
/// que una pantalla de controles existe para evitar, y una lista doble se lee
/// peor que la que toca. Cual toca lo dice `acciones::Nombres`: lo ultimo que
/// se ha tocado.
pub fn dibujar(l: &Layout, world: &World, intentos: u32, n: &Nombres) {
    let t = world.tick as f32;
    let reloj = get_time() as f32;
    let cx = ARENA_W * 0.5;
    let p = |x: f32, y: f32| l.to_screen(x, y);
    let o = p(0.0, 0.0);

    // --- El fondo: rayos que salen de detras de ella, y las tablas.
    draw::rayos(
        Rect::new(o.x, o.y, l.len(ARENA_W), l.len(HORIZONTE)),
        p(cx, 440.0),
        color_u8!(104, 26, 50, 255),
        reloj * 0.02,
        0.25,
    );
    suelos::dibujar(l, 3, HORIZONTE, t, 0.3);
    linea(l, (0.0, HORIZONTE), (ARENA_W, HORIZONTE), 2.5, TINTA);

    // --- Los cinco, asomando en semicirculo. Cada uno con su tinta y su luz.
    for i in 0..BAILES {
        let f = i as f32 / (BAILES - 1) as f32 * 2.0 - 1.0;
        let (tinta, ropa) = paleta::del_baile(i);
        let vaiven = (reloj * 1.3 + i as f32 * 1.7).sin() * 4.0;
        let c = p(cx + f * 226.0, 350.0 + 18.0 * f * f + vaiven);
        let r = l.len(70.0);
        halo(c, r * 1.3, r * 1.3, fade(tinta, 0.60));
        jefes::dibujar(
            i,
            &jefes::Escena {
                centro: c,
                escala: l.scale() * 2.1,
                t: reloj * 60.0,
                fase: 0,
                vida: 1.0,
                pulso: ((reloj * 1.8).fract() - 1.0).abs().powf(2.2),
                fuerte: false,
                tinta,
                ropa,
                tablas: None,
            },
        );
    }

    // --- El foco, desde el telar, y ella dentro.
    haz(
        p(cx, -40.0),
        p(cx, PIES),
        l.len(16.0),
        l.len(150.0),
        fade(LUZ, 0.34),
        (0.35, 1.0),
    );
    halo(p(cx, PIES), l.len(200.0), l.len(40.0), fade(LUZ, 0.55));
    halo(
        p(cx, PIES + 2.0),
        l.len(70.0),
        l.len(12.0),
        fade(TINTA, 0.65),
    );
    estrella(l, world, t);

    // --- El telon, por delante de todo lo del escenario.
    escenarios::telon(l, -6.0, 92.0, ARENA_H, 5, TERCIOPELO, 0.50);
    escenarios::telon(
        l,
        ARENA_W + 6.0,
        ARENA_W - 92.0,
        ARENA_H,
        5,
        TERCIOPELO,
        0.50,
    );
    escenarios::bambalina(l, 9, 44.0, TERCIOPELO, ORO);

    // --- El titulo.
    halo(p(cx, 172.0), l.len(330.0), l.len(170.0), fade(TINTA, 0.62));
    rotulo(l, cx, 74.0, 170.0);
    cinta(l, cx, 284.0, tx(Texto::Subtitulo));

    // --- La invitacion, en su marquesina: es lo unico que hay que hacer aqui.
    let cola = if intentos == 0 {
        String::new()
    } else {
        txf(Texto::MenuIntentos, &[&intentos])
    };
    marquesina(
        l,
        cx,
        668.0,
        &txg(Texto::MenuEntrar, &[&n.aceptar, &glifos::txt(cola)]),
        reloj,
    );

    // --- Y la chuleta, al pie, pequena.
    let lineas: [Vec<Trozo>; 5] = [
        txg(Texto::MenuMover, &[&n.mover, &n.disparar, &n.dash]),
        txg(Texto::MenuParry, &[&n.parry, &n.saltar, &n.focus]),
        glifos::txt(tx(Texto::MenuRosas)),
        txg(Texto::MenuSuper, &[&n.super_]),
        txg(Texto::MenuPausa, &[&n.pausa, &n.reintentar]),
    ];
    let pie = p(0.0, 694.0);
    luz::degradado(
        o.x,
        pie.y,
        l.len(ARENA_W),
        l.len(ARENA_H - 694.0),
        &[
            (0.0, fade(TINTA, 0.0)),
            (0.18, fade(TINTA, 0.80)),
            (1.0, fade(TINTA, 0.94)),
        ],
    );
    for (i, linea) in lineas.iter().enumerate() {
        let c = p(cx, 718.0 + i as f32 * 17.5);
        glifos::encajado(
            linea,
            c.x,
            c.y,
            l.len(13.5).max(8.0),
            l.len(500.0),
            color_u8!(224, 208, 178, 255),
        );
    }
    luz::vineta(o.x, o.y, l.len(ARENA_W), l.len(ARENA_H), TINTA, 0.60);

    // --- El papel otra vez encima, y a los lados los carteles de los jefes:
    // se van turnando, y nunca son los dos el mismo.
    draw::paspartu(l);
    let cual = (get_time() / CARTEL) as usize;
    draw::carteles_de_la_pared(l, cual % BAILES, (cual + 2) % BAILES, reloj);
}

/// La protagonista, la estrella del cartel. Quieta, en su mejor porte, mirando
/// alrededor, y cada cinco segundos le guina un ojo a quien mira.
fn estrella(l: &Layout, world: &World, t: f32) {
    let mut ella = world.player.clone();
    ella.vel *= 0.0;
    ella.dash.ticks_left = 0;
    ella.parry_window = 0;
    ella.focus_t = 0.0;
    let pose = skeleton::pose(&ella, t, false, 1.0);
    let gesto = protagonista::Gesto {
        cara: if t.rem_euclid(300.0) < 24.0 {
            protagonista::Expresion::Guino
        } else {
            protagonista::Expresion::Normal
        },
        mirada: vec2((t * 0.013).sin() * 0.6, 0.1),
        ..protagonista::Gesto::de(&ella, t)
    };
    // Mide unas 37 unidades del lazo a los zapatos, 15 de ellas por debajo del
    // centro de la pose.
    let talla = Layout::con_escala(l.len(236.0) / 37.0);
    let pies = l.to_screen(ARENA_W * 0.5, PIES);
    let centro = pies - vec2(0.0, talla.len(15.0));
    protagonista::dibujar(&pose, &gesto, centro, &talla, 1.0, false);
}

/// Una letra: cuadrilateros en su caja, que mide 1 de alto.
type Letra = Vec<[Vec2; 4]>;

/// Un palo de `a` (arriba) a `b` (abajo), cortado en horizontal, de medio
/// ancho `m`. `e` lo engorda por todos lados: con el sale el contorno.
fn palo(a: Vec2, b: Vec2, m: f32, e: f32) -> [Vec2; 4] {
    let cae = (b.x - a.x) / (b.y - a.y).max(1e-3);
    // Un palo inclinado se engorda en horizontal algo mas que uno recto, para
    // que el contorno mida lo mismo.
    let m = m + e * (1.0 + cae * cae).sqrt();
    let en = |y: f32| a.x + cae * (y - a.y);
    let (y0, y1) = (a.y - e, b.y + e);
    [
        vec2(en(y0) - m, y0),
        vec2(en(y0) + m, y0),
        vec2(en(y1) + m, y1),
        vec2(en(y1) - m, y1),
    ]
}

/// Las cuatro letras, con lo que avanza cada una. `gordos` deja solo los palos
/// gruesos, que son los que llevan filete.
fn letras(e: f32, gordos: Option<f32>) -> [(Letra, f32); 4] {
    let (g, f) = (gordos.unwrap_or(0.088), 0.024);
    let fino = |v: Vec<[Vec2; 4]>| if gordos.is_some() { Vec::new() } else { v };
    let suma = |a: Letra, b: Letra| a.into_iter().chain(b).collect::<Letra>();
    let v = suma(
        vec![palo(vec2(0.10, 0.0), vec2(0.43, 1.0), g, e)],
        fino(vec![palo(vec2(0.82, 0.0), vec2(0.49, 1.0), f, e)]),
    );
    let a = suma(
        vec![palo(vec2(0.44, 0.0), vec2(0.77, 1.0), g, e)],
        fino(vec![
            palo(vec2(0.38, 0.0), vec2(0.05, 1.0), f, e),
            palo(vec2(0.40, 0.685), vec2(0.40, 0.735), 0.27, e),
        ]),
    );
    let ele = suma(
        vec![palo(vec2(0.10, 0.0), vec2(0.10, 1.0), g, e)],
        fino(vec![
            palo(vec2(0.32, 0.95), vec2(0.32, 1.0), 0.30, e),
            palo(vec2(0.60, 0.82), vec2(0.60, 1.0), f, e),
        ]),
    );
    // La ese: dos arcos que se encuentran en el centro, gruesos por el lomo y
    // finos en las puntas.
    let punto = |k: f32| {
        if k < 0.5 {
            let a = -(35.0 + 235.0 * k * 2.0).to_radians();
            vec2(0.31 + 0.205 * a.cos(), 0.245 + 0.225 * a.sin())
        } else {
            let a = (-90.0 + 232.0 * (k - 0.5) * 2.0).to_radians();
            vec2(0.31 + 0.235 * a.cos(), 0.722 + 0.252 * a.sin())
        }
    };
    const TROZOS: usize = 44;
    let medio = |k: f32| {
        let m = (k * PI).sin().max(0.0).powf(1.7);
        gordos.map_or(f + (0.085 - f) * m, |g| g * m)
    };
    let mut ese = Vec::new();
    for i in 0..TROZOS {
        let (k0, k1) = (i as f32 / TROZOS as f32, (i + 1) as f32 / TROZOS as f32);
        let lado = |k: f32| {
            (punto(k + 0.004) - punto(k - 0.004))
                .normalize_or_zero()
                .perp()
        };
        // Las puntas tambien engordan a lo largo.
        let (mut a, mut b) = (punto(k0), punto(k1));
        if i == 0 {
            a -= (b - a).normalize_or_zero() * e;
        }
        if i + 1 == TROZOS {
            b += (b - a).normalize_or_zero() * e;
        }
        let (da, db) = (lado(k0) * (medio(k0) + e), lado(k1) * (medio(k1) + e));
        ese.push([a - da, a + da, b + db, b - db]);
    }
    [(v, 0.72), (a, 0.94), (ele, 0.72), (ese, 0.60)]
}

/// VALS, con el tope en `y` y `alto` unidades de arena.
fn rotulo(l: &Layout, cx: f32, y: f32, alto: f32) {
    let ancho: f32 = letras(0.0, None).iter().map(|x| x.1).sum();
    let pinta = |e: f32, gordos: Option<f32>, d: Vec2, tono: &dyn Fn(f32) -> Color| {
        let mut x = cx - ancho * alto * 0.5;
        for (letra, avance) in letras(e, gordos) {
            for q in letra {
                let en = |v: Vec2| l.to_screen(x + v.x * alto + d.x, y + v.y * alto + d.y);
                luz::cuad(q.map(en), q.map(|v| tono(v.y)));
            }
            x += avance * alto;
        }
    };
    // De atras a delante: la sombra, el canto escarlata, el contorno, el oro y
    // la cara.
    pinta(0.030, None, vec2(9.0, 11.0), &|_| fade(TINTA, 0.55));
    for k in (1..=6).rev() {
        pinta(0.030, None, vec2(k as f32, k as f32 * 1.2), &|_| {
            mezcla(protagonista::LAZO, TINTA, 0.50)
        });
    }
    pinta(0.030, None, Vec2::ZERO, &|_| TINTA);
    pinta(0.016, None, Vec2::ZERO, &|y| {
        mezcla(ORO, color_u8!(166, 104, 40, 255), y)
    });
    pinta(0.0, None, Vec2::ZERO, &|y| {
        mezcla(
            color_u8!(255, 250, 232, 255),
            color_u8!(240, 210, 152, 255),
            y * y,
        )
    });
    pinta(0.0, Some(0.020), Vec2::ZERO, &|_| {
        fade(protagonista::LAZO, 0.92)
    });
}

/// Una cinta con las puntas dobladas, y un texto dentro.
fn cinta(l: &Layout, cx: f32, y: f32, texto: &str) {
    let tam = l.len(23.0).max(9.0);
    let medio = fuentes::medir(texto, tam, Cara::Cuerpo).width / l.scale() * 0.5 + 30.0;
    let (rojo, sombra) = (protagonista::LAZO, mezcla(protagonista::LAZO, TINTA, 0.55));
    let p = |x: f32, y: f32| l.to_screen(x, y);
    // Cae un poco por los lados, como una cinta de verdad.
    let comba = |x: f32| y + 7.0 * ((x - cx) / medio).powi(2);
    for s in [-1.0, 1.0] {
        let (a, b) = (cx + s * (medio - 16.0), cx + s * (medio + 34.0));
        let (ya, yb) = (comba(a) + 9.0, comba(a) + 13.0);
        for (d, c) in [(2.6, TINTA), (0.0, sombra)] {
            luz::cuad(
                [
                    p(a, ya - 17.0 - d),
                    p(b + s * d, yb - 17.0 - d),
                    p(b - s * 14.0 + s * d * 2.0, yb),
                    p(a, ya),
                ],
                [c; 4],
            );
            luz::cuad(
                [
                    p(a, ya),
                    p(b - s * 14.0 + s * d * 2.0, yb),
                    p(b + s * d, yb + 17.0 + d),
                    p(a, ya + 17.0 + d),
                ],
                [c; 4],
            );
        }
    }
    const N: usize = 14;
    for (d, arriba, abajo) in [
        (2.6, TINTA, TINTA),
        (0.0, mezcla(rojo, WHITE, 0.16), mezcla(rojo, TINTA, 0.18)),
    ] {
        for i in 0..N {
            let x = |i: usize| cx - medio - d + (medio + d) * 2.0 * i as f32 / N as f32;
            let (a, b) = (x(i), x(i + 1));
            luz::cuad(
                [
                    p(a, comba(a) - 18.0 - d),
                    p(b, comba(b) - 18.0 - d),
                    p(b, comba(b) + 18.0 + d),
                    p(a, comba(a) + 18.0 + d),
                ],
                [arriba, arriba, abajo, abajo],
            );
        }
    }
    let c = p(cx, y + 8.0);
    fuentes::centrado(
        texto,
        c.x + l.len(1.0),
        c.y + l.len(1.2),
        tam,
        Cara::Cuerpo,
        fade(TINTA, 0.6),
    );
    fuentes::centrado(texto, c.x, c.y, tam, Cara::Cuerpo, PAPEL);
}

/// La invitacion, en un rotulo con bombillas que corren alrededor.
fn marquesina(l: &Layout, cx: f32, y: f32, texto: &[Trozo], reloj: f32) {
    let tam = l.len(21.0).max(9.0);
    let medio = (glifos::ancho(texto, tam) / l.scale() * 0.5 + 26.0).min(270.0);
    let (x0, y0, w, h) = (cx - medio, y - 20.0, medio * 2.0, 40.0);
    let p = l.to_screen(x0, y0);
    let latido = 0.5 + 0.5 * (reloj * 3.0).sin();
    halo(
        l.to_screen(cx, y),
        l.len(medio * 1.5),
        l.len(62.0),
        fade(LUZ, 0.20 + 0.20 * latido),
    );
    let caja = |d: f32, c: Color| {
        draw_rectangle(
            p.x - l.len(d),
            p.y - l.len(d),
            l.len(w + d * 2.0),
            l.len(h + d * 2.0),
            c,
        );
    };
    caja(6.0, TINTA);
    caja(4.6, ORO);
    caja(3.2, TINTA);
    luz::degradado(
        p.x,
        p.y,
        l.len(w),
        l.len(h),
        &[
            (0.0, mezcla(PAPEL, LUZ, 0.55 + 0.35 * latido)),
            (1.0, mezcla(PAPEL, ORO, 0.45)),
        ],
    );
    let n = (w / 20.0).round() as i32;
    let paso = (reloj * 5.0) as i32;
    for i in 0..=n {
        let x = x0 + w * i as f32 / n as f32;
        for (yy, k) in [(y0 - 4.0, i), (y0 + h + 4.0, n - i)] {
            let viva = if (k - paso).rem_euclid(3) == 0 {
                1.0
            } else {
                0.25
            };
            escenarios::bombilla(l, x, yy, 2.5, color_u8!(255, 230, 160, 255), viva);
        }
    }
    let c = l.to_screen(cx, y + 7.0);
    glifos::encajado(texto, c.x, c.y, tam, l.len(w - 20.0), TINTA);
}
