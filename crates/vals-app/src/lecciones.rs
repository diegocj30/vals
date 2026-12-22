//! Los primeros pasos: como se juega, en ocho cromos.
//!
//! Los controles iban al pie de la portada, en cinco lineas de letra pequena:
//! ensuciaban el cartel y nadie los leia, que una lista de teclas no dice para
//! que sirve ninguna. Aqui cada una es ella **haciendolo**, en bucle, con su
//! tecla al lado y lo que hace debajo.
//!
//! Sale sola la primera vez, entre la historia y la pista, y luego se vuelve a
//! abrir desde la portada o desde el entreacto. Es una pantalla mas de la
//! tarjeta de `opciones`, que ya sabe parar el mundo y cerrarse.

use std::sync::OnceLock;

use macroquad::prelude::*;
use vals_core::player::{DASH_TICKS, PARRY_WINDOW_TICKS, PLAYER_SPEED, SUPER_TICKS};
use vals_core::{Mode, Player, World};

use crate::acciones::Nombres;
use crate::carton;
use crate::draw::{self, Layout, fade};
use crate::escenarios::{circulo, linea, rect};
use crate::fuentes::{self, Cara};
use crate::glifos::{self, Trozo, txg};
use crate::idioma::{Texto, tx};
use crate::luz;
use crate::paleta::{LUZ, ORO, PAPEL, TINTA, TINTA_TENUE};
use crate::prologo::{bailarina, recortado};
use crate::protagonista::Expresion;

/// Lo que dura cada numero, en ticks: lo que tarda en repetirse.
const VUELTA: f32 = 132.0;
/// El cromo: ancho, alto y lo que ocupa el dibujo.
const CROMO: Vec2 = vec2(212.0, 190.0);
const ESCENA: f32 = 122.0;
const HUECO: f32 = 12.0;
const MARGEN: f32 = 34.0;

const ROSA: Color = color_u8!(238, 98, 156, 255);
const BALA: Color = color_u8!(252, 240, 206, 255);

#[derive(Clone, Copy)]
enum Paso {
    Mover,
    Disparar,
    Saltar,
    Dash,
    Parry,
    Super,
    Focus,
    Pausa,
}

/// Ella, para posar. Sale de un mundo recien hecho, que es quien sabe hacerla,
/// y uno solo para siempre: un mundo pesa mas de un mega.
fn ella() -> Player {
    static ELLA: OnceLock<Player> = OnceLock::new();
    ELLA.get_or_init(|| World::empezar_en(1, Mode::Flight, 0).player.clone())
        .clone()
}

/// La hoja entera. `t` son segundos.
pub fn dibujar(n: &Nombres, t: f32) {
    // De pie, en un movil, los cromos van de dos en dos: a cuatro por fila la
    // letra se quedaba en seis pixeles.
    let de_pie = screen_width() < screen_height() * 0.8;
    let columnas = if de_pie { 2 } else { 4 };
    let ancho = columnas as f32 * (CROMO.x + HUECO) - HUECO + 2.0 * MARGEN;
    let alto = (8 / columnas) as f32 * (CROMO.y + HUECO) - HUECO + 90.0 + 58.0;
    let l = &Layout::para(ancho, alto);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), fade(TINTA, 0.80));
    let o = l.to_screen(0.0, 0.0);
    let (w, h) = (l.len(ancho), l.len(alto));
    draw_rectangle(o.x + l.len(7.0), o.y + l.len(8.0), w, h, fade(TINTA, 0.7));
    draw_rectangle(o.x, o.y, w, h, PAPEL);
    luz::fibras(Rect::new(o.x, o.y, w, h), color_u8!(120, 92, 60, 150));
    draw_rectangle_lines(o.x, o.y, w, h, l.len(6.0), TINTA);

    let cx = l.to_screen(ancho * 0.5, 0.0).x;
    let titulo = l.to_screen(0.0, 58.0).y;
    carton::gordo(
        tx(Texto::PasosTitulo),
        cx,
        titulo,
        l.len(42.0),
        l.len(1.0),
        TINTA,
    );
    let y = l.to_screen(0.0, 73.0).y;
    for s in [-1.0, 1.0] {
        draw_line(
            cx + s * l.len(14.0),
            y,
            cx + s * l.len(200.0),
            y,
            l.len(1.5),
            TINTA,
        );
    }
    draw::rombo(vec2(cx, y), l.len(5.0), TINTA);

    let cromos: [(Paso, Texto, Texto, &[Trozo]); 8] = [
        (Paso::Mover, Texto::PasoMover, Texto::PasoMoverSub, &n.mover),
        (
            Paso::Disparar,
            Texto::PasoDisparar,
            Texto::PasoDispararSub,
            &n.disparar,
        ),
        (
            Paso::Saltar,
            Texto::PasoSaltar,
            Texto::PasoSaltarSub,
            &n.saltar,
        ),
        (Paso::Dash, Texto::PasoDash, Texto::PasoDashSub, &n.dash),
        (Paso::Parry, Texto::PasoParry, Texto::PasoParrySub, &n.parry),
        (
            Paso::Super,
            Texto::PasoSuper,
            Texto::PasoSuperSub,
            &n.super_,
        ),
        (Paso::Focus, Texto::PasoFocus, Texto::PasoFocusSub, &n.focus),
        (Paso::Pausa, Texto::PasoPausa, Texto::PasoPausaSub, &n.pausa),
    ];
    for (i, (paso, nombre, sub, tecla)) in cromos.into_iter().enumerate() {
        let x = MARGEN + (i % columnas) as f32 * (CROMO.x + HUECO);
        let y = 90.0 + (i / columnas) as f32 * (CROMO.y + HUECO);
        cromo(l, vec2(x, y), paso, (tx(nombre), tx(sub)), tecla, t);
    }

    let y = l.to_screen(0.0, alto - 22.0).y;
    let x = l.to_screen(ancho - MARGEN, 0.0).x;
    let seguir = txg(Texto::PasosSeguir, &[&n.aceptar]);
    glifos::derecha(&seguir, x, y, l.len(20.0), TINTA);
    let x = l.to_screen(MARGEN, 0.0).x;
    let nota = tx(Texto::PasosNota);
    let hueco = l.len(ancho - 2.0 * MARGEN - 24.0) - glifos::ancho(&seguir, l.len(20.0));
    let tam = carton::a_medida(nota, l.len(16.0), hueco, Cara::Cuerpo);
    fuentes::texto(nota, x, y, tam, Cara::Cuerpo, TINTA_TENUE);
}

fn cromo(l: &Layout, o: Vec2, paso: Paso, texto: (&str, &str), tecla: &[Trozo], t: f32) {
    rect(l, o.x + 3.0, o.y + 4.0, CROMO.x, CROMO.y, fade(TINTA, 0.25));
    rect(l, o.x, o.y, CROMO.x, CROMO.y, color_u8!(240, 230, 205, 255));
    recortado(l, (o.x, o.y, CROMO.x, ESCENA), || escena(l, o, paso, t));
    let p = l.to_screen(o.x, o.y);
    let (w, h) = (l.len(CROMO.x), l.len(CROMO.y));
    draw_rectangle_lines(p.x, p.y, w, h, l.len(4.0), TINTA);
    linea(
        l,
        (o.x, o.y + ESCENA),
        (o.x + CROMO.x, o.y + ESCENA),
        2.0,
        TINTA,
    );
    linea(
        l,
        (o.x + 2.0, o.y + ESCENA + 2.5),
        (o.x + CROMO.x - 2.0, o.y + ESCENA + 2.5),
        1.4,
        ORO,
    );

    // El nombre a la izquierda y su tecla a la derecha, a buen tamano.
    let dentro = l.len(CROMO.x - 24.0);
    let y = l.to_screen(0.0, o.y + ESCENA + 31.0).y;
    let grande = glifos::encoger(tecla, l.len(23.0), dentro * 0.52);
    let ancho = glifos::ancho(tecla, grande);
    let der = l.to_screen(o.x + CROMO.x - 12.0, 0.0).x;
    glifos::derecha(tecla, der, y, grande, TINTA);
    let hueco = dentro - ancho - l.len(8.0);
    let tam = carton::a_medida(texto.0, l.len(23.0), hueco, Cara::Titulo);
    let medio = fuentes::medir(texto.0, tam, Cara::Titulo).width * 0.5;
    let izq = l.to_screen(o.x + 12.0, 0.0).x;
    carton::gordo(texto.0, izq + medio, y, tam, l.len(0.55), TINTA);
    let y = l.to_screen(0.0, o.y + ESCENA + 55.0).y;
    let tam = carton::a_medida(texto.1, l.len(16.5), dentro, Cara::Cuerpo);
    fuentes::texto(texto.1, izq, y, tam, Cara::Cuerpo, TINTA_TENUE);
}

/// Una bala: rosa y con su aro si se parria, crema si no.
fn bala(l: &Layout, c: Vec2, rosa: bool, a: f32) {
    let (r, color) = if rosa { (8.0, ROSA) } else { (4.6, BALA) };
    circulo(l, c.x, c.y, r + 1.6, fade(TINTA, a));
    circulo(l, c.x, c.y, r, fade(color, a));
    circulo(
        l,
        c.x - r * 0.3,
        c.y - r * 0.35,
        r * 0.32,
        fade(WHITE, 0.8 * a),
    );
    if rosa {
        let p = l.to_screen(c.x, c.y);
        luz::draw_circle_lines(p.x, p.y, l.len(r + 6.0), l.len(1.3), fade(ROSA, 0.8 * a));
    }
}

/// Un aro de luz que se abre, de `k` 0 a 1.
fn aro(l: &Layout, c: Vec2, r: f32, k: f32, color: Color) {
    if (0.0..1.0).contains(&k) {
        let p = l.to_screen(c.x, c.y);
        let g = l.len(5.0 * (1.0 - k) + 0.6);
        luz::draw_circle_lines(p.x, p.y, l.len(r * k), g, fade(color, 1.0 - k));
    }
}

/// El dibujo de un cromo, en un escenario pequeno con su foco. `o` es su
/// esquina.
fn escena(l: &Layout, o: Vec2, paso: Paso, t: f32) {
    let p = l.to_screen(o.x, o.y);
    let (w, h) = (l.len(CROMO.x), l.len(ESCENA));
    luz::degradado(
        p.x,
        p.y,
        w,
        h,
        &[
            (0.0, color_u8!(44, 20, 38, 255)),
            (0.78, color_u8!(104, 38, 52, 255)),
            (0.80, color_u8!(92, 52, 46, 255)),
            (1.0, color_u8!(48, 27, 30, 255)),
        ],
    );
    let suelo = o.y + ESCENA - 13.0;
    let medio = o.x + CROMO.x * 0.5;
    let pies = l.to_screen(medio, suelo);
    luz::haz(
        l.to_screen(medio, o.y - 20.0),
        pies,
        l.len(12.0),
        l.len(66.0),
        fade(LUZ, 0.34),
        (1.0, 0.5),
    );
    luz::halo(pies, l.len(92.0), l.len(15.0), fade(LUZ, 0.55));
    luz::salpicar(p.x, p.y, w, h, fade(TINTA, 0.35), fade(TINTA, 0.20));

    let tick = t * 60.0;
    // El momento de la vuelta, y lo que ha pasado desde un tick de ella.
    let c = tick.rem_euclid(VUELTA);
    let desde = |a: f32, dura: f32| (c - a) / dura;
    let mut j = ella();
    let baila = |j: &Player, x: f32, y: f32, cara: Option<Expresion>| {
        bailarina(l, j, vec2(x, y), 1.85, tick, cara);
    };
    let pecho = suelo - 40.0;
    match paso {
        Paso::Mover => {
            let a = c / VUELTA * std::f32::consts::TAU;
            j.vel.x = PLAYER_SPEED * 0.8 * a.cos();
            j.vel.y = -PLAYER_SPEED * 0.3 * (a * 2.0).cos();
            baila(
                &j,
                medio + 58.0 * a.sin(),
                suelo - 14.0 - 10.0 * (a * 2.0).sin(),
                None,
            );
        }
        Paso::Disparar => {
            // Hacia el lado, como en la calle: hacia arriba no cabe.
            j.vel.x = 0.0;
            let x = o.x + 46.0;
            baila(&j, x, suelo, Some(Expresion::Decidida));
            for k in 0..5 {
                let f = ((tick / 60.0 + k as f32 / 5.0) % 1.0) * 150.0;
                let s = l.to_screen(x + 26.0 + f, pecho);
                draw::aguja(l, s, vec2(1.0, 0.0), 3.4, 24.0);
            }
        }
        Paso::Saltar => {
            let k = desde(24.0, 62.0);
            let mut y = suelo;
            if (0.0..1.0).contains(&k) {
                y -= 48.0 * 4.0 * k * (1.0 - k);
                j.vel.y = PLAYER_SPEED * (k - 0.5) * 1.6;
            }
            baila(&j, medio, y, None);
        }
        Paso::Dash => {
            // Se tira de lado a lado, por en medio de una fila de balas.
            let k = desde(52.0, 13.0).clamp(0.0, 1.0);
            let x = |k: f32| o.x + 44.0 + 124.0 * k;
            for i in 0..4 {
                let y = o.y + 14.0 + i as f32 * 30.0 + 4.0 * (tick * 0.05 + i as f32).sin();
                bala(l, vec2(medio, y), false, 1.0);
            }
            if k > 0.0 && k < 1.0 {
                j.dash.ticks_left = DASH_TICKS / 2;
                j.vel.x = PLAYER_SPEED * 2.4;
                for i in 1..4 {
                    let f = (k - 0.16 * i as f32).max(0.0);
                    let s = l.to_screen(x(f), pecho);
                    luz::halo(s, l.len(20.0), l.len(30.0), fade(LUZ, 0.5 / i as f32));
                }
            }
            // La vuelta, a oscuras: entra otra vez por la izquierda.
            let vuelve = desde(108.0, 24.0);
            let donde = if vuelve > 0.0 {
                o.x - 30.0 + 74.0 * vuelve
            } else {
                x(k)
            };
            if vuelve > 0.0 {
                j.vel.x = PLAYER_SPEED * 0.6;
            }
            baila(&j, donde, suelo, None);
        }
        Paso::Parry => {
            let toque = 70.0;
            let x = o.x + 62.0;
            let k = desde(toque, 26.0);
            if k < 0.0 {
                let f = c / toque;
                bala(l, vec2(o.x + CROMO.x + 12.0 - 104.0 * f, pecho), true, 1.0);
            } else if k < 0.7 {
                j.parry_window = PARRY_WINDOW_TICKS;
            }
            baila(
                &j,
                x,
                suelo,
                (0.0..0.9).contains(&k).then_some(Expresion::Guino),
            );
            let golpe = vec2(x + 38.0, pecho);
            aro(l, golpe, 44.0, k, ROSA);
            aro(l, golpe, 26.0, k * 1.4, WHITE);
            // Y una carta del super que se llena.
            let lleno = if k >= 0.0 { k.min(1.0) } else { 0.0 };
            let (cx, cy) = (o.x + CROMO.x - 34.0, o.y + 16.0);
            rect(l, cx - 2.0, cy - 2.0, 20.0, 30.0, TINTA);
            rect(l, cx, cy, 16.0, 26.0, PAPEL);
            let alto = 24.0 * lleno;
            rect(l, cx + 1.0, cy + 25.0 - alto, 14.0, alto, ORO);
        }
        Paso::Super => {
            let suelta = 58.0;
            let k = desde(suelta, 34.0);
            if (0.0..1.0).contains(&k) {
                j.super_ticks = SUPER_TICKS;
            }
            let radio = 130.0 * k.max(0.0);
            for i in 0..14 {
                let a = i as f32 * 2.399;
                let r = 44.0 + 9.0 * (i % 6) as f32;
                let q = vec2(medio + a.cos() * r * 1.35, pecho + a.sin() * r * 0.8);
                let viene = (c / 26.0).clamp(0.0, 1.0);
                if k < 0.0 || q.distance(vec2(medio, pecho)) > radio && k < 1.0 {
                    bala(l, q, false, viene);
                }
            }
            baila(
                &j,
                medio,
                suelo,
                (0.0..1.0).contains(&k).then_some(Expresion::Grito),
            );
            aro(l, vec2(medio, pecho), 130.0, k, ORO);
            aro(l, vec2(medio, pecho), 96.0, k * 1.2, WHITE);
        }
        Paso::Focus => {
            // Despacio, entre dos filas de balas, con el corazon a la vista.
            let a = c / VUELTA * std::f32::consts::TAU;
            j.focused = true;
            j.focus_t = 1.0;
            let x = medio + 30.0 * a.sin();
            j.vel.x = PLAYER_SPEED * 0.2 * a.cos();
            for s in [-1.0, 1.0] {
                for i in 0..4 {
                    let y = o.y + ((i as f32 * 34.0 + tick * 0.5) % 136.0) - 8.0;
                    bala(l, vec2(x + s * 34.0, y), false, 1.0);
                }
            }
            baila(&j, x, suelo, None);
            circulo(l, x, pecho + 6.0, 4.8, TINTA);
            circulo(l, x, pecho + 6.0, 3.4, WHITE);
        }
        Paso::Pausa => {
            // Un entreacto en pequeno: la tarjeta con sus renglones.
            let (w, h) = (84.0, 88.0);
            let sube = 2.0 * (tick * 0.04).sin();
            let (x, y) = (medio - w * 0.5, o.y + 15.0 + sube);
            rect(l, x + 4.0, y + 5.0, w, h, fade(TINTA, 0.6));
            rect(l, x - 2.0, y - 2.0, w + 4.0, h + 4.0, TINTA);
            rect(l, x, y, w, h, PAPEL);
            for s in [-9.0, 9.0] {
                rect(l, medio + s - 4.0, y + 11.0, 8.0, 24.0, TINTA);
            }
            let elegida = (tick / 44.0) as usize % 3;
            for i in 0..3 {
                let yy = y + 44.0 + i as f32 * 13.0;
                if i == elegida {
                    rect(l, x + 8.0, yy, w - 16.0, 10.0, TINTA);
                    rect(l, x + 14.0, yy + 4.0, 40.0, 2.4, PAPEL);
                } else {
                    rect(l, x + 14.0, yy + 4.0, 40.0, 2.4, TINTA_TENUE);
                }
            }
        }
    }
}
