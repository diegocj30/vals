//! Todo el dibujado. Es la unica parte del proyecto que sabe que macroquad
//! existe, y esta escrita para poder tirarse a la basura y rehacerse sobre
//! miniquad puro o wgpu sin tocar `vals-core`.

use macroquad::prelude::*;
use vals_core::boss::RESPIRO_TICKS;
use vals_core::bullets::{Bullets, FLAG_PARRYABLE};
use vals_core::{ARENA_H, ARENA_W, Mode, World, player};

use crate::acciones::{Accion, Nombres};
use crate::bailarines;
use crate::bullet_renderer::BulletRenderer;
use crate::cartela;
use crate::carton;
use crate::fuentes::{self, Cara};
use crate::glifos::{self, Boton, Trozo, txg};
use crate::idioma::{Texto, nombre, tx, txf};
use crate::jefes;
use crate::libro;
use crate::luz;
use crate::luz::{draw_circle, draw_circle_lines, draw_ellipse, draw_ellipse_lines};
use crate::modista;
use crate::music::Tema;
use crate::paleta;
use crate::particulas::Particulas;
use crate::protagonista;
use crate::salon;
use crate::skeleton::{self, HUESOS, N_CINTA, N_FALDA, Pose, REMATES};
use crate::stats::FrameStats;
use crate::trazo;
use vals_core::rng::Pcg32;

// El arte del juego es procedural: no se dibuja nada a mano. Lo que cambia
// respecto al neon de antes no es el detalle, es el material: esto es un cartel
// impreso, y por eso hay papel, tinta y colores de epoca. Ver `paleta.rs`.
const PLAYER_GLOW: Color = color_u8!(255, 226, 170, 92);
/// Lo que se agranda la protagonista respecto a su esqueleto.
const TALLA: f32 = 1.6;
const TRAIL: Color = color_u8!(214, 198, 164, 255);
const TRAIL_DASH: Color = color_u8!(232, 96, 142, 255);
const HITBOX: Color = color_u8!(226, 58, 92, 255);

/// **La tinta.** Un negro calido y no un agujero: en un cartel el contorno esta
/// impreso, no recortado.
///
/// Es el color que no habia. Este juego tenia 27 constantes y ninguna era un
/// contorno, y por eso se veia a marcianitos: sin tinta todo brilla, y lo que
/// brilla flota.
const TINTA: Color = paleta::TINTA;
// Hubo aqui una tinta propia, (18, 13, 20), un punto mas oscura que la de la
// paleta. Dos tintas distintas en un cartel son un error de imprenta: el
// contorno de las figuras y el del marco no casaban, y el cartel lateral tenia
// que adivinar cual le llegaba. Ahora hay una.
/// Lo que engorda el contorno, en unidades logicas. Se **suma** al grosor en
/// vez de multiplicarlo, que es lo que hace que la linea salga del mismo ancho
/// en un antebrazo que en un muslo. Una plumilla no se ensancha con el hueso.
///
/// Va en unidades logicas y no en pixeles a proposito: asi el jefe, que se
/// dibuja a 2.1, lleva un trazo mas gordo que la protagonista. Es lo que hace
/// un dibujante cuando algo esta mas cerca. Ojo con bajarlo: los huesos mas
/// finos miden 0.7, asi que por debajo de 1 el contorno se queda en menos de un
/// pixel y desaparece —que es exactamente lo que paso en el primer intento—.
const TINTA_GRUESA: f32 = 1.35;
// Un color por tipo de bala. Que cada tipo se lea de un vistazo importa mas
// que que sea bonito: con la pantalla llena, el color es la unica pista de a
// que velocidad viene algo.
//
// **Estos no llevan la tinta del baile, y es a proposito.** Todo lo demas de la
// pantalla cambia de color con el baile; las balas no, porque su color no es
// decoracion, es la ficha tecnica: dice el tamano y la velocidad de lo que
// viene. Si cambiase con el baile habria que reaprenderlo cuatro veces.
const BULLET_COLORS: [Color; 4] = [
    color_u8!(240, 228, 196, 255), // pequena: hueso
    color_u8!(240, 150, 62, 255),  // media: naranja quemado
    color_u8!(96, 176, 168, 255),  // grande: verdigris
    color_u8!(255, 240, 170, 255), // aguja: amarillo de foco
];

// El jefe ya no tiene color propio: lo saca de la tinta de su baile, en
// `paleta::del_baile`. Lo unico que queda aqui es el disco de debajo, que es
// sombra y no color.
const BOSS_CORE: Color = color_u8!(20, 12, 14, 255);
const BOSS_FLASH: Color = color_u8!(255, 255, 255, 255);
const HP_BAR: Color = color_u8!(206, 66, 74, 255);
const HP_BAR_BG: Color = color_u8!(52, 34, 32, 255);
const SHOT: Color = color_u8!(248, 238, 206, 255);

// Las parryables. Rosa brillante y con un anillo que late: tienen que gritar
// "ven a por mi" desde el otro lado de la pantalla, porque en eso consiste el
// juego que anaden.
const PARRYABLE: Color = color_u8!(238, 112, 158, 255);
const PARRY_RING: Color = color_u8!(255, 255, 255, 255);
const METER: Color = color_u8!(110, 182, 172, 255);
pub(crate) const METER_FULL: Color = color_u8!(246, 206, 104, 255);

const VEIL: Color = color_u8!(20, 13, 15, 205);
pub(crate) const TITLE: Color = color_u8!(244, 232, 204, 255);
const DEFEAT: Color = color_u8!(214, 78, 84, 255);

const TEXT: Color = color_u8!(216, 200, 170, 255);
pub(crate) const TEXT_DIM: Color = color_u8!(142, 124, 102, 255);

// Y los mismos, para lo que se imprime **sobre el papel**: los avisos, las
// chapas y el overlay de F1, que viven en coordenadas de pantalla y por tanto
// caen fuera de la arena. Con los de arriba —pensados para la tarima oscura—
// serian ilegibles: es el precio de que el marco haya dejado de ser negro.
const TEXT_PAPEL: Color = paleta::TINTA_TENUE;
const TEXT_PAPEL_FUERTE: Color = paleta::TINTA;
const TEXT_PAPEL_ROJO: Color = color_u8!(158, 40, 44, 255);

/// Correspondencia entre las unidades logicas del mundo y los pixeles de la
/// ventana. El mundo nunca sabe cuantos pixeles mide nada.
pub struct Layout {
    origin: Vec2,
    scale: f32,
}

impl Layout {
    pub fn compute() -> Self {
        Self::para(ARENA_W, ARENA_H)
    }

    /// Una lamina de `ancho` x `alto` unidades, centrada y lo mas grande que
    /// quepa. La arena es la de 640 x 800; el paseo pide 960 x 540.
    pub(crate) fn para(ancho: f32, alto: f32) -> Self {
        // Se ajusta por el eje mas apretado, no solo por el alto: en una
        // ventana estrecha —o en el navegador de un movil en vertical— escalar
        // solo por la altura saca la arena por los lados y recorta el campo de
        // juego, que en un danmaku es directamente injugable.
        // El margen es el papel, y ahora el papel se ve: la arena es una lamina
        // impresa en una pagina, no una pantalla a sangre. Antes eran 24 px
        // porque el marco era negro y daba igual.
        const MARGEN: f32 = 76.0;
        let scale = ((screen_height() - MARGEN) / alto)
            .min((screen_width() - MARGEN) / ancho)
            .max(0.05);
        let size = vec2(ancho, alto) * scale;
        let origin = ((vec2(screen_width(), screen_height()) - size) * 0.5).round();
        Self { origin, scale }
    }

    pub(crate) fn to_screen(&self, x: f32, y: f32) -> Vec2 {
        self.origin + vec2(x, y) * self.scale
    }

    /// Lo contrario: de un pixel a la lamina. Para saber que se ha tocado.
    pub(crate) fn to_world(&self, p: Vec2) -> Vec2 {
        (p - self.origin) / self.scale
    }

    /// Esquina de la arena en pixeles. La necesita el shader instanciado.
    pub fn origin_px(&self) -> Vec2 {
        self.origin
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Region logica que cabe en la ventana, para descartar lo que no se ve.
    pub fn visible_bounds(&self) -> (Vec2, Vec2) {
        let min = -self.origin / self.scale;
        let max = (vec2(screen_width(), screen_height()) - self.origin) / self.scale;
        (min, max)
    }

    pub(crate) fn len(&self, logical: f32) -> f32 {
        logical * self.scale
    }

    /// Una copia desplazada, en unidades de arena.
    ///
    /// Asi es como sacude la pantalla: **moviendo el origen**. Ni una funcion
    /// de dibujo se entera de que existe una sacudida, igual que no se entera
    /// de que existe una perspectiva.
    pub fn sacudido(&self, d: Vec2) -> Self {
        Self {
            origin: self.origin + d * self.scale,
            scale: self.scale,
        }
    }

    /// Una copia con la escala multiplicada.
    ///
    /// La pista la usa para la perspectiva: dibujar una figura al fondo es
    /// dibujarla con un `Layout` mas pequeno, sin que ni `draw_figura` ni nada
    /// de lo que llama tenga que enterarse de que existe una perspectiva.
    /// Un layout sin origen y con la escala que se pida: para dibujar figuras
    /// alrededor de un punto de pantalla, que es lo que hacen los jefes y el
    /// cartel lateral.
    pub(crate) fn con_escala(scale: f32) -> Self {
        Self {
            origin: Vec2::ZERO,
            scale,
        }
    }

    pub(crate) fn escalado(&self, k: f32) -> Self {
        Self {
            origin: self.origin,
            scale: self.scale * k,
        }
    }
}

pub(crate) fn fade(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

/// Pinta un texto dos veces: desplazado en tinta y encima en su color. Es el
/// rotulo de un cartel, que lleva sombra para leerse sobre cualquier fondo.
fn con_sombra(pinta: impl Fn(f32, Color), color: Color) {
    pinta(1.6, fade(TINTA, 0.85));
    pinta(0.0, color);
}

/// Dibuja un frame de juego.
///
/// `bullets_gpu` decide el camino de render: con `Some` va el instanciado de un
/// solo draw call, con `None` el viejo a base de primitivas de macroquad. Los
/// dos conviven a proposito, porque es lo que hace reproducible la comparacion
/// de `docs/PERF.md` dentro de un ano.
///
/// `caida` es por donde va la caida del jefe si ya ha caido, de 0 a 1
/// (`jefes::caida`).
pub fn frame(
    world: &World,
    alpha: f32,
    layout: &Layout,
    bullets_gpu: Option<&mut BulletRenderer>,
    caida: f32,
    corazones: &mut Corazones,
    n: &Nombres,
) {
    papel();
    draw_arena(
        layout,
        world.baile,
        Tema::de(world.baile, world.boss.phase),
        world.tick as f32 + alpha,
    );
    if world.mode == Mode::Platform {
        draw_ground(layout, world.tick as f32 + alpha);
    }
    draw_boss(world, alpha, layout, caida);
    draw_player_shots(world, layout);
    draw_trail(world, layout);
    // Las balas van encima del jefe pero debajo del jugador: taparte tu propia
    // hitbox seria exactamente lo contrario de lo que hace falta.
    let phase = world.tick as f32 + alpha;
    match bullets_gpu {
        Some(r) => r.draw(&world.bullets, layout, pulse(phase), bullet_style),
        None => draw_bullets_at(&world.bullets, layout, phase),
    }
    draw_player(world, alpha, layout);
    paspartu(layout);
    paneles(world, alpha, layout);
    draw_hp_bar(world, alpha, layout);
    draw_cartas(world, layout, corazones, &n.super_);
    draw_hud(world, layout);
    if world.noche && !world.is_over() {
        reloj_de_la_noche(world, layout);
    }
    if world.practica && !world.is_over() {
        rotulo_de_practica(world, layout);
    }
    fogonazo_de_figura(world, alpha);
}

/// Ticks desde el ultimo cambio de figura, mientras dura el respiro del jefe.
/// Sale de la simulacion, asi que se ve igual en un replay y se para con el
/// hitstop.
fn tras_el_cambio(world: &World, alpha: f32) -> Option<f32> {
    let b = &world.boss;
    (b.respiro > 0 && !b.defeated).then(|| (RESPIRO_TICKS - b.respiro) as f32 + alpha)
}

/// El destello del cambio de figura: la pantalla entera en la tinta del
/// baile, apagandose en un tercio de segundo. Flojo a proposito: tiene que
/// verse que algo cambia, no deslumbrar.
fn fogonazo_de_figura(world: &World, alpha: f32) {
    let Some(t) = tras_el_cambio(world, alpha) else {
        return;
    };
    let k = 1.0 - jefes::tramo(t, 0.0, 18.0);
    if k > 0.0 {
        let tinta = paleta::del_baile(world.baile).0;
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            fade(tinta, 0.3 * k * k),
        );
    }
}

/// El proscenio: el borde del escenario, con candilejas.
///
/// En el modo con salto el suelo era una linea azul. Ahora es el canto de un
/// escenario de 1900, una tabla con su fila de candilejas alumbrando hacia
/// arriba: es donde se planta una bailarina que no vuela.
fn draw_ground(l: &Layout, t: f32) {
    let o = l.to_screen(0.0, player::GROUND_Y + player::PLAYER_SPRITE_RADIUS);
    let w = l.len(ARENA_W);
    let alto = l.to_screen(0.0, ARENA_H).y - o.y;

    // La tabla del proscenio, con sus vetas y el canto en tinta.
    draw_rectangle(o.x, o.y, w, alto, color_u8!(62, 38, 32, 255));
    for k in 1..3 {
        let y = o.y + alto * k as f32 / 3.0;
        draw_line(o.x, y, o.x + w, y, 1.0, fade(TINTA, 0.35));
    }
    draw_line(o.x, o.y, o.x + w, o.y, 3.0, TINTA);

    // Las candilejas: una fila de luces en el borde que alumbran hacia arriba.
    // Tiemblan un poco cada una a su aire, que es lo que hace una llama de gas.
    let n = 9;
    for i in 0..n {
        let x = o.x + w * (i as f32 + 0.5) / n as f32;
        let brillo = 0.75 + 0.25 * (t * 0.05 + i as f32 * 1.3).sin();
        let (ancho, subida) = (l.len(26.0), l.len(70.0));
        draw_triangle(
            vec2(x, o.y),
            vec2(x - ancho, o.y - subida),
            vec2(x + ancho, o.y - subida),
            fade(paleta::LUZ, 0.05 * brillo),
        );
        draw_rectangle(x - l.len(9.0), o.y + 2.0, l.len(18.0), l.len(7.0), TINTA);
        draw_circle(x, o.y + 2.0, l.len(5.0), fade(paleta::LUZ, brillo));
    }
}

/// La letra del HUD: el baile con su figura, y debajo lo que suena.
const LETRA_HUD: f32 = 17.0;
const LETRA_HUD_PIEZA: f32 = 14.0;

/// Lo que dice el HUD en la figura `fase`: el baile, la figura y cual de
/// cuantas es, y lo que suena.
fn rotulos_del_hud(world: &World, fase: usize) -> (String, &'static str) {
    let b = &world.boss;
    let etiqueta = format!(
        "{}  -  {}  ({}/{})",
        nombre(&b.name),
        nombre(b.figura(fase)),
        fase + 1,
        b.phase_count()
    );
    (etiqueta, nombre(Tema::de(world.baile, fase).titulo()))
}

/// Rasteriza de antemano el HUD de todas las figuras del baile, por lo mismo
/// que `cartela::precalentar`: el de la figura nueva era la mitad del frame
/// de 9 a 13 ms de cada cambio de figura.
pub fn precalentar_hud(world: &World) {
    for fase in 0..world.boss.phase_count() {
        let (etiqueta, pieza) = rotulos_del_hud(world, fase);
        fuentes::medir(&etiqueta, LETRA_HUD, Cara::Cuerpo);
        fuentes::medir(pieza, LETRA_HUD_PIEZA, Cara::Cuerpo);
    }
}

/// Nombre del jefe, cual de cuantos es, y las vidas que quedan.
fn draw_hud(world: &World, l: &Layout) {
    let o = l.to_screen(0.0, 0.0);
    let w = l.len(ARENA_W);

    // Con los paneles puestos sobra: el cartel dice el baile y el programa, la
    // figura, y aqui solo ensuciaba el decorado.
    if !world.boss.defeated && !hay_paneles(l) {
        let (etiqueta, baile) = rotulos_del_hud(world, world.boss.phase);
        // Con sombra de tinta: encima ya no hay una pared lisa sino un
        // decorado, y el sol dorado del club se comia el texto crema.
        con_sombra(
            |dx, c| {
                fuentes::derecha(
                    &etiqueta,
                    o.x + w - 8.0 + dx,
                    o.y + 44.0 + dx,
                    LETRA_HUD,
                    Cara::Cuerpo,
                    c,
                )
            },
            TITLE,
        );

        // Y debajo, que vals suena. "Cada jefe es un baile" se entiende mejor
        // si el baile tiene nombre y autor.
        con_sombra(
            |dx, c| {
                fuentes::derecha(
                    baile,
                    o.x + w - 8.0 + dx,
                    o.y + 61.0 + dx,
                    LETRA_HUD_PIEZA,
                    Cara::Cuerpo,
                    c,
                )
            },
            TEXT,
        );
    }
}

/// El reloj de toda la noche, arriba a la izquierda: cual de los cinco se
/// baila y cuanto se lleva. Sale de los ticks del mundo, que no corren
/// mientras se lee una cartela, asi que mide lo mismo que la tarjeta del final.
/// A la escala de la lamina, como los corazones.
fn reloj_de_la_noche(world: &World, l: &Layout) {
    let k = l.scale().clamp(0.75, 1.4);
    let o = l.to_screen(0.0, 0.0);
    let texto = format!(
        "{}/{}   {}",
        world.boss_index + 1,
        world.boss_count(),
        libro::reloj(world.tick)
    );
    con_sombra(
        |dx, c| {
            fuentes::texto(
                &texto,
                o.x + 12.0 * k + dx,
                o.y + 40.0 * k + dx,
                20.0 * k,
                Cara::Titulo,
                c,
            )
        },
        TITLE,
    );
}

/// Arriba a la izquierda, donde toda la noche lleva su reloj: que se esta
/// practicando y cuantos golpes van. La figura ya la dice el HUD de la
/// derecha.
fn rotulo_de_practica(world: &World, l: &Layout) {
    let k = l.scale().clamp(0.75, 1.4);
    let o = l.to_screen(0.0, 0.0);
    let texto = format!(
        "{}   {} {}",
        tx(Texto::EnPractica),
        tx(Texto::Golpes),
        world.player.deaths
    );
    con_sombra(
        |dx, c| {
            fuentes::texto(
                &texto,
                o.x + 12.0 * k + dx,
                o.y + 40.0 * k + dx,
                20.0 * k,
                Cara::Titulo,
                c,
            )
        },
        TITLE,
    );
}

/// El sello del final. El de la victoria espera a que el jefe acabe de caer
/// (`caida` a 1): primero se ve morir, y luego se celebra.
///
/// Con `tarjeta`, la victoria lleva debajo la tarjeta de resultado con la nota
/// (ver `libro`), y el sello sube para dejarle sitio. `bailado` son los ticks
/// del intento, que en toda la noche dice el KO.
pub fn fin_de_partida(
    l: &Layout,
    world: &World,
    caida: f32,
    tarjeta: Option<&libro::Tarjeta>,
    bailado: u64,
    n: &Nombres,
) -> Vec<(Rect, Accion)> {
    if world.victory {
        if caida >= 1.0 {
            sello_de_victoria(l, world, tarjeta.is_some(), n);
            if let Some(t) = tarjeta {
                libro::tarjeta_de_baile(t, l, n);
            }
        }
        Vec::new()
    } else {
        sello_de_derrota(l, world, bailado, n)
    }
}

/// La victoria: el sello, el nombre del baile y el publico tirando flores.
///
/// Antes decia "FIN DEL VALS" hasta cuando se ganaba el tango: era el texto de
/// cuando el juego tenia un solo baile. Ahora el sello lleva la tinta del baile
/// ganado y su nombre, y el publico hace lo que se hace al acabar un numero.
fn sello_de_victoria(l: &Layout, world: &World, con_tarjeta: bool, n: &Nombres) {
    let o = l.to_screen(0.0, 0.0);
    let (w, h) = (l.len(ARENA_W), l.len(ARENA_H));
    let (tinta, _) = paleta::del_baile(world.baile);
    let cx = o.x + w * 0.5;
    let mut y = o.y + h * if con_tarjeta { 0.17 } else { 0.38 };
    draw_rectangle(o.x, o.y, w, h, fade(VEIL, 0.72));
    // La gloria se recorta a la lamina con el paspartu, que va despues.
    let brillo = luz::mezcla(tinta, paleta::LUZ, 0.45);
    carton::gloria(vec2(cx, y), w * 0.62, brillo, get_time() as f32 * 0.12, 1.0);
    lluvia_de_flores(l, world.baile);

    let bravo = tx(Texto::Bravo);
    let tam = carton::a_medida(bravo, l.len(128.0), w * 0.86, Cara::Titulo);
    carton::rotulo(bravo, cx, y + tam * 0.34, tam, tinta, 1.0);
    y += tam * 0.5 + 40.0;
    let entero = if world.noche {
        tx(Texto::NocheEntera).to_owned()
    } else if world.practica {
        txf(Texto::FiguraBailada, &[&nombre(world.boss.phase_name())])
    } else {
        txf(Texto::BailadoEntero, &[&nombre(&world.boss.name)])
    };
    con_sombra(
        |dx, c| fuentes::centrado(&entero, cx + dx, y + dx, 24.0, Cara::Cuerpo, c),
        TITLE,
    );
    // La tarjeta lleva su propia ayuda, con los botones del mando.
    if con_tarjeta {
        return;
    }
    y += 44.0;
    let ayuda = txg(Texto::VictoriaAyuda, &[&n.reintentar, &n.aceptar]);
    glifos::centrado_con_sombra(&ayuda, cx, y, 19.0, TEXT);
}

/// Confeti en las tintas del baile y alguna rosa: lo que le tira el publico a
/// quien acaba de bailar.
///
/// Sin particulas ni estado: cada pieza tiene sus numeros fijos —sacados de una
/// `Pcg32` con semilla constante, asi que son los mismos en cada frame— y su
/// posicion es funcion del reloj. Cae, se mece y gira, y al llegar abajo vuelve
/// a salir por arriba.
fn lluvia_de_flores(l: &Layout, baile: usize) {
    let o = l.to_screen(0.0, 0.0);
    let (w, h) = (l.len(ARENA_W), l.len(ARENA_H));
    let t = get_time() as f32;
    let (tinta, ropa) = paleta::del_baile(baile);
    let colores = [tinta, ropa, METER_FULL, paleta::PAPEL];
    let mut rng = Pcg32::new(0xB4A_0F1E);
    for i in 0..110 {
        let (a, b, c) = (rng.next_f32(), rng.next_f32(), rng.next_f32());
        let rosa = i % 9 == 0;
        let caida = if rosa { 55.0 } else { 70.0 + b * 90.0 };
        let y = o.y + (a * h + t * caida).rem_euclid(h + 40.0) - 20.0;
        let x = o.x + b * w + (t * (1.2 + c) + i as f32).sin() * 14.0;
        // Nada se sale de la lamina, tampoco las flores (ver `paspartu`).
        if x < o.x + 6.0 || x > o.x + w - 6.0 || y < o.y + 6.0 || y > o.y + h - 6.0 {
            continue;
        }
        if rosa {
            // Una rosa: el tallo y la flor, con su tinta.
            draw_line(x, y, x - 4.0, y + 13.0, 2.0, color_u8!(64, 110, 60, 255));
            draw_circle(x, y, 6.5, paleta::TINTA);
            draw_circle(x, y, 5.0, color_u8!(196, 36, 52, 255));
            draw_circle(x + 1.0, y - 1.0, 2.0, color_u8!(140, 20, 36, 255));
        } else {
            draw_rectangle_ex(
                x,
                y,
                8.0,
                4.5,
                DrawRectangleParams {
                    offset: vec2(0.5, 0.5),
                    rotation: t * (1.5 + c * 4.0) + i as f32,
                    color: colores[i % colores.len()],
                },
            );
        }
    }
}

/// Cuanto del combate te habias comido, de 0 a 1.
///
/// Las figuras anteriores cuentan enteras y la de ahora, por la vida que le
/// quedaba al jefe. No es exacto —las figuras no duran lo mismo— y da igual:
/// esto no es una estadistica, es **saber si te quedaste cerca**.
fn recorrido(world: &World) -> f32 {
    let total = world.boss.phase_count().max(1) as f32;
    let hechas = world.boss.phase as f32;
    ((hechas + (1.0 - world.boss.hp_ratio())) / total).clamp(0.0, 1.0)
}

/// Lo mismo en toda la noche: los bailes hechos enteros y el de ahora por lo
/// que se le habia comido.
fn recorrido_de_la_noche(world: &World) -> f32 {
    let total = world.boss_count().max(1) as f32;
    ((world.boss_index as f32 + recorrido(world)) / total).clamp(0.0, 1.0)
}

/// El "se acabo", con su resplandor rojo detras. Devuelve donde sigue la letra.
pub(crate) fn se_acabo(cx: f32, y: f32, w: f32, u: f32) -> f32 {
    let fin = tx(Texto::SeAcabo);
    let tam = carton::a_medida(fin, 104.0 * u, w * 0.84, Cara::Titulo);
    luz::halo(vec2(cx, y), tam * 3.4, tam * 1.5, fade(DEFEAT, 0.42));
    carton::rotulo(fin, cx, y + tam * 0.34, tam, DEFEAT, 1.0);
    y + tam * 0.5 + 42.0
}

/// La barra de hasta donde llegaste, con un rombo por figura y el lazo de ella
/// clavado donde cayo.
pub(crate) fn recorrido_en_barra(cx: f32, y: f32, ancho: f32, hecho: f32, marcas: usize) {
    let (x0, alto) = (cx - ancho * 0.5, 11.0);
    barra_de_vida(x0, y, ancho, alto, hecho);
    for i in 1..marcas.max(1) {
        let c = vec2(x0 + ancho * i as f32 / marcas as f32, y + alto * 0.5);
        rombo(c, 9.5, TINTA);
        rombo(c, 7.0, METER_FULL);
    }
    let c = vec2(x0 + ancho * hecho.clamp(0.0, 1.0), y - 6.0);
    for (g, color) in [(2.0, TINTA), (0.0, protagonista::LAZO)] {
        for s in [-1.0, 1.0] {
            draw_triangle(
                c,
                c + vec2(s * (11.0 + g), -7.0 - g),
                c + vec2(s * (11.0 + g), 5.0 + g),
                color,
            );
        }
        draw_circle(c.x, c.y, 3.6 + g, color);
    }
}

/// El sello del KO y la barra de lo que te falto.
///
/// La barra es lo mas Cuphead que hay aqui, y no por el dibujo: es que **un
/// juego duro tiene que decirte si te acercaste**. Si llevas cien intentos en
/// la ultima figura, cien intentos con esta barra son cien intentos con informacion, y
/// sin ella son cien intentos a ciegas.
///
/// En toda la noche la barra es la de la noche, con una marca por baile, y
/// debajo cuantos se bailaron y en cuanto.
///
/// Fuera de toda la noche se ofrece ademas practicar la figura en que se cayo
/// (`libro::practica_tras_caer`). Devuelve donde ha quedado cada opcion, que
/// con el dedo se tocan.
fn sello_de_derrota(l: &Layout, world: &World, bailado: u64, n: &Nombres) -> Vec<(Rect, Accion)> {
    let o = l.to_screen(0.0, 0.0);
    let (w, h) = (l.len(ARENA_W), l.len(ARENA_H));
    draw_rectangle(o.x, o.y, w, h, fade(VEIL, 0.86));
    let cx = o.x + w * 0.5;
    let mut y = o.y + h * 0.30;
    y = se_acabo(cx, y, w, l.len(1.0));

    // Donde caiste.
    let quien = format!(
        "{}  ({}/{})",
        nombre(world.boss.phase_name()),
        world.boss.phase + 1,
        world.boss.phase_count()
    );
    fuentes::centrado(&quien, cx, y, 22.0, Cara::Cuerpo, TEXT);
    y += 34.0;

    // Y la barra: cuanto del baile te habias comido.
    let (hecho, marcas) = if world.noche {
        (recorrido_de_la_noche(world), world.boss_count())
    } else {
        (recorrido(world), world.boss.phase_count())
    };
    recorrido_en_barra(cx, y, w * 0.60, hecho, marcas);
    y += 12.0;
    y += 26.0;
    let pct = (hecho * 100.0).round() as u32;
    let (llegaste, reintentar) = if world.noche {
        let hechos = world.boss_index;
        let reloj = libro::reloj(bailado);
        let total = world.boss_count();
        (
            txf(Texto::LlegasteNoche, &[&hechos, &total, &reloj]),
            Texto::ReintentarNoche,
        )
    } else {
        (txf(Texto::LlegasteBaile, &[&pct]), Texto::ReintentarBaile)
    };
    fuentes::centrado(&llegaste, cx, y, 17.0, Cara::Cuerpo, TEXT_DIM);
    y += 40.0;

    let figura = glifos::txt(nombre(world.boss.phase_name()));
    let practicar = libro::practica_tras_caer(world).map(|_| {
        (
            txg(Texto::PracticarFigura, &[&n.libro, &figura]),
            Accion::Libro,
        )
    });
    let lineas = [
        Some((
            txg(reintentar, &[&n.aceptar, &n.reintentar]),
            Accion::Aceptar,
        )),
        practicar,
        Some((txg(Texto::VolverPista, &[&n.atras]), Accion::Atras)),
    ];
    let mut zonas = Vec::new();
    for (linea, a) in lineas.into_iter().flatten() {
        glifos::centrado(&linea, cx, y, 19.0, TEXT);
        let ancho = glifos::ancho(&linea, 19.0);
        zonas.push((Rect::new(cx - ancho * 0.5, y - 19.0, ancho, 19.0 * 1.3), a));
        y += 27.0;
    }
    zonas
}

/// El jefe: poligonos concentricos girando a distintas velocidades.
///
/// Todo procedural. No hay ni un pixel dibujado a mano en este juego, y esa
/// decision es la que hace que anadir un jefe nuevo sea escribir un RON.
///
/// Tumbado, con la victoria, se dibuja cayendo, sin el aro:
/// ya no hay donde darle.
fn draw_boss(world: &World, alpha: f32, l: &Layout, caida: f32) {
    let b = &world.boss;
    if b.defeated && !world.victory {
        return;
    }
    let p = b.render_pos(alpha);
    let s = l.to_screen(p.x, p.y);
    let t = world.tick as f32 + alpha;
    let vida = b.hp_ratio();

    // El aro de golpeo. El cuerpo dice quien es; el aro dice donde darle.
    // Cuando el jefe era un hexagono las dos cosas eran la misma, y por eso se
    // leia bien pero no contaba nada.
    // Y va con la tinta de su baile: un cartel de epoca se imprimia a dos o
    // tres planchas, y aqui cada baile tiene las suyas. Es lo que hace que los
    // cuatro se distingan de un vistazo, con el sonido quitado.
    let (tinta_cuerpo, tinta_tela) = paleta::del_baile(world.baile);
    let (pulso, brillo) = bailarines::halo(t, vida);
    let r = l.len(b.radius) * pulso;
    if !b.defeated {
        // Una sombra sin borde lo separa del decorado —antes era un disco, y
        // parecia una pegatina— y por detras le da su propia luz.
        luz::halo(s, r * 2.6, r * 2.6, fade(tinta_cuerpo, 0.34));
        luz::halo(s, r * 1.7, r * 1.7, fade(BOSS_CORE, 0.85));
        draw_circle_lines(s.x, s.y, r, l.len(1.3), fade(tinta_cuerpo, 0.20 + brillo));
        // Cuatro rombos en el aro, girando despacio, y mas deprisa segun se
        // queda sin vida.
        for i in 0..4 {
            let a = t * (0.006 + 0.014 * (1.0 - vida)) + i as f32 * std::f32::consts::FRAC_PI_2;
            let c = s + Vec2::from_angle(a) * r;
            rombo(c, l.len(3.4), TINTA);
            rombo(c, l.len(2.2), fade(tinta_cuerpo, 0.55 + brillo));
        }
    }

    // Y la figura. El jefe es un bailarin, y baila lo suyo.
    // Al caer, el blanco del golpe solo dura el hitstop: `hit_flash` ya no
    // baja con el jefe quieto, y un jefe blanco entero no se ve morir.
    // El super le pega de lleno: blanco, echado hacia atras y encogido, y
    // vuelve a su sitio durante los ticks del super. Sale de `super_ticks`, que
    // es de la simulacion, asi que se ve igual en un replay.
    let golpe = world.player.super_ticks as f32 / player::SUPER_TICKS as f32;
    let retroceso = golpe * golpe;
    let golpeado = (b.hit_flash > 0 || golpe > 0.7) && (!b.defeated || caida == 0.0);
    let (cuerpo, tela) = if golpeado {
        (BOSS_FLASH, BOSS_FLASH)
    } else {
        (tinta_cuerpo, tinta_tela)
    };
    // El cuerpo lo pone cada jefe (`jefes/`). En el suelo no puede atravesar
    // el proscenio: un jefe que baja al borde del escenario, colgado de su
    // hitbox, se hundia bajo las candilejas.
    let (pulso, fuerte) = salon::latido(Tema::de(world.baile, b.phase), t);
    let tablas = (world.mode == Mode::Platform).then(|| {
        l.to_screen(0.0, player::GROUND_Y + player::PLAYER_SPRITE_RADIUS)
            .y
    });
    let yo = world.player.render_pos(alpha);
    let atras = (s - l.to_screen(yo.x, yo.y)).normalize_or(vec2(0.0, -1.0));
    let escena = jefes::Escena {
        centro: s + atras * l.len(18.0) * retroceso,
        escala: l.escalado(bailarines::ESCALA).scale() * (1.0 - 0.12 * retroceso),
        t,
        fase: b.phase,
        vida,
        pulso,
        fuerte,
        tinta: cuerpo,
        ropa: tela,
        tablas,
    };
    if b.defeated {
        jefes::dibujar_muerte(bailarin(world), &escena, caida);
    } else {
        jefes::dibujar(bailarin(world), &escena);
    }
}

/// Una barra de vida: la del jefe y la del portero de un paseo.
///
/// Un tubo de tinta con su filete de oro y un rombo en cada punta, y dentro el
/// carmin con su brillo arriba: es de cristal, no un rectangulo.
pub(crate) fn barra_de_vida(x: f32, y: f32, w: f32, alto: f32, frac: f32) {
    let g = (alto * 0.34).max(2.0);
    draw_rectangle(x - g, y - g, w + g * 2.0, alto + g * 2.0, TINTA);
    draw_rectangle_lines(
        x - g,
        y - g,
        w + g * 2.0,
        alto + g * 2.0,
        (g * 0.7).max(1.5),
        fade(METER_FULL, 0.75),
    );
    draw_rectangle(x, y, w, alto, HP_BAR_BG);
    let lleno = w * frac.clamp(0.0, 1.0);
    luz::degradado(
        x,
        y,
        lleno,
        alto,
        &[
            (0.0, color_u8!(246, 118, 112, 255)),
            (0.35, HP_BAR),
            (1.0, color_u8!(134, 26, 44, 255)),
        ],
    );
    // El canto por donde se vacia, encendido.
    if frac > 0.0 && frac < 1.0 {
        let c = fade(color_u8!(255, 214, 180, 255), 0.9);
        draw_rectangle(x + lleno - 1.5, y, 1.5, alto, c);
    }
    for px in [x - g, x + w + g] {
        let c = vec2(px, y + alto * 0.5);
        rombo(c, alto * 0.95 + 2.0, TINTA);
        rombo(c, alto * 0.95, METER_FULL);
        rombo(c, alto * 0.42, color_u8!(168, 40, 48, 255));
    }
}

/// Un rombo de `r` de medio alto: el remate Deco de medio juego.
pub(crate) fn rombo(c: Vec2, r: f32, color: Color) {
    let p = [vec2(0.0, -r), vec2(r, 0.0), vec2(0.0, r), vec2(-r, 0.0)].map(|d| c + d);
    luz::cuad(p, [color; 4]);
}

/// La vida de la figura y, debajo, un rombo por cada figura del baile: huecos
/// los bailados, de oro la que suena y en carmin los que quedan. Es lo mismo
/// que dice el programa, para cuando no cabe.
///
/// Tras un cambio de figura la barra no salta a llena: se rellena durante el
/// respiro del jefe, que es lo que dice que la figura nueva empieza de cero.
fn draw_hp_bar(world: &World, alpha: f32, l: &Layout) {
    let b = &world.boss;
    if b.defeated {
        return;
    }
    let o = l.to_screen(0.0, 0.0);
    let k = l.scale().clamp(0.7, 1.4);
    let (margen, alto) = (l.len(30.0), 7.0 * k);
    let (x, y, w) = (o.x + margen, o.y + 14.0 * k, l.len(ARENA_W) - margen * 2.0);

    let llenado = tras_el_cambio(world, alpha).map_or(1.0, |t| {
        jefes::suave(jefes::tramo(t, 4.0, RESPIRO_TICKS as f32))
    });
    // Una sombra detras, que la barra va encima de un cielo.
    luz::degradado(
        o.x,
        o.y,
        l.len(ARENA_W),
        40.0 * k,
        &[(0.0, fade(TINTA, 0.62)), (1.0, fade(TINTA, 0.0))],
    );
    barra_de_vida(x, y, w, alto, b.hp_ratio() * llenado);

    let figuras = b.phase_count().max(1);
    let paso = 15.0 * k;
    for i in 0..figuras {
        let c = vec2(
            x + w * 0.5 + (i as f32 - (figuras - 1) as f32 * 0.5) * paso,
            y + alto + 11.0 * k,
        );
        let r = 4.6 * k;
        rombo(c, r + 1.8 * k, TINTA);
        match i.cmp(&b.phase) {
            std::cmp::Ordering::Less => rombo(c, r * 0.8, fade(METER_FULL, 0.25)),
            std::cmp::Ordering::Equal => {
                luz::halo(c, r * 4.0, r * 4.0, fade(METER_FULL, 0.45));
                rombo(c, r * 1.15, METER_FULL);
            }
            std::cmp::Ordering::Greater => rombo(c, r, HP_BAR),
        }
    }
}

/// Los disparos del jugador: agujas de luz, claras en la punta y escarlata en
/// la cola.
///
/// Se afinan y se apagan hacia atras a proposito: las balas que matan son
/// redondas y tienen canto de tinta, y estas ni lo uno ni lo otro. Antes eran
/// una raya con un punto de hueso, del color de la bala pequena.
fn draw_player_shots(world: &World, l: &Layout) {
    for b in world.player_shots.iter_live() {
        let s = l.to_screen(b.pos.x, b.pos.y);
        // A lo largo de por donde va: el abanico sale en diagonal y la
        // serpentina se tuerce. La castanuela es gorda.
        let d = b.vel.normalize_or_zero();
        let d = vec2(d.x, d.y);
        let gorda = b.kind != vals_core::bullets::KIND_NEEDLE;
        let (grueso, largo) = if gorda { (5.2, 30.0) } else { (2.3, 34.0) };
        aguja(l, s, d, grueso, largo);
    }
}

/// Una aguja con la punta en `s` mirando a `d`: escarlata por fuera y con el
/// alma clara, afinandose hacia la cola.
pub(crate) fn aguja(l: &Layout, s: Vec2, d: Vec2, grueso: f32, largo: f32) {
    let (punta, cola) = (s + d * l.len(13.0), s - d * l.len(largo));
    let lado = d.perp() * l.len(grueso);
    let rojo = protagonista::LAZO;
    let nada = fade(rojo, 0.0);
    luz::cuad(
        [cola, s - lado * 1.5, punta, s + lado * 1.5],
        [nada, fade(rojo, 0.60), fade(rojo, 0.80), fade(rojo, 0.60)],
    );
    luz::cuad(
        [
            s - d * l.len(largo * 0.5),
            s - lado * 0.7,
            punta,
            s + lado * 0.7,
        ],
        [fade(SHOT, 0.0), SHOT, WHITE, SHOT],
    );
}

/// Color de una bala y si lleva anillo de parryable.
///
/// La usan los dos caminos de render, el viejo y el instanciado, para que no
/// puedan divergir: la paleta vive aqui y el renderer de GPU no sabe de
/// estetica.
pub fn bullet_style(kind: u8, flags: u8) -> (Color, bool) {
    let parryable = flags & FLAG_PARRYABLE != 0;
    let c = if parryable {
        PARRYABLE
    } else {
        BULLET_COLORS[kind as usize]
    };
    (c, parryable)
}

/// Latido del anillo de las parryables, en `[0, 1]`.
pub fn pulse(phase: f32) -> f32 {
    0.5 + 0.5 * (phase * 0.18).sin()
}

/// Dibuja las balas.
///
/// Dos circulos por bala (halo y nucleo) con las primitivas normales de
/// macroquad. Es a proposito la version lenta: H6 la sustituye por un unico
/// draw call instanciado, y esto es el "antes" con el que se comparara.
pub fn draw_bullets(bullets: &Bullets, l: &Layout) {
    draw_bullets_at(bullets, l, 0.0)
}

/// `phase` anima el latido de las parryables. La escena de stress pasa 0.
pub fn draw_bullets_at(bullets: &Bullets, l: &Layout, phase: f32) {
    let latido = pulse(phase);
    for b in bullets.iter_live() {
        let s = l.to_screen(b.pos.x, b.pos.y);
        let (color, parryable) = bullet_style(b.kind, b.flags);
        let (r, opacidad) = crate::bullet_renderer::pintura(b.kind, b.ttl);
        let r = l.len(r);
        let color = fade(color, opacidad);

        // Lo mismo que el shader: halo fuera, tinta en el canto, color dentro,
        // y las agujas alargadas hacia donde van.
        let (eje, [largo, ancho]) = crate::bullet_renderer::estiramiento(b.kind, b.vel.x, b.vel.y);
        let giro = eje[1].atan2(eje[0]).to_degrees();
        draw_circle(s.x, s.y, r * 1.9, fade(color, 0.16));
        draw_ellipse(s.x, s.y, r * largo, r * ancho, giro, fade(TINTA, opacidad));
        draw_ellipse(s.x, s.y, r * largo * 0.9, r * ancho * 0.9, giro, color);

        if parryable {
            // El anillo es lo que de verdad las distingue del resto a simple
            // vista, mas que el color: se mueve.
            draw_circle_lines(
                s.x,
                s.y,
                r * (1.45 + 0.35 * latido),
                1.5,
                fade(PARRY_RING, 0.35 + 0.45 * latido),
            );
        }
    }
}

/// El papel: el fondo de todo, con su grano.
///
/// Esto es lo que antes era `clear_background` de un negro azulado, o sea nada.
/// Ahora el marco es **material**: una pagina crema con tooth, y la arena una
/// lamina impresa encima. Es el cambio que mas se ve del juego entero y son
/// diez lineas.
fn papel() {
    clear_background(paleta::PAPEL);
}

/// Los paneles de los lados, cuando la ventana deja sitio.
///
/// Un shmup vertical en una pantalla apaisada deja dos franjas de papel vacio,
/// y las recreativas las llenaban de arte. Aqui: a la izquierda el cartel del
/// baile, con su bailarina en grande; a la derecha el programa, con sus
/// figuras. En una ventana vertical no caben y no se dibujan: nada de esto hace
/// falta para jugar.
fn paneles(world: &World, alpha: f32, l: &Layout) {
    if !hay_paneles(l) {
        return;
    }
    // Sin la sacudida: el papel y lo que hay en el no tiemblan con la arena.
    let o = l.to_screen(0.0, 0.0);
    let margen = o.x;
    let ancho = ancho_del_panel(l);
    let alto = l.len(ARENA_H);
    let en_escena = EnElCartel {
        baile: world.baile,
        nombre: &world.boss.name,
        fase: world.boss.phase,
        vida: world.boss.hp_ratio(),
        t: world.tick as f32 + alpha,
    };
    cartel(&en_escena, margen * 0.5, o.y, ancho, alto);
    programa(world, o.x + l.len(ARENA_W) + margen * 0.5, o.y, ancho, alto);
}

/// El ancho del cartel y del programa: lo que deja el margen, sin pasarse.
fn ancho_del_panel(l: &Layout) -> f32 {
    (l.to_screen(0.0, 0.0).x - 52.0).min(l.len(ARENA_H) * 0.33)
}

/// Si a los lados de la lamina caben el cartel y el programa.
fn hay_paneles(l: &Layout) -> bool {
    l.to_screen(0.0, 0.0).x >= 170.0
}

/// Lo que sale en un cartel: que jefe, en que figura y como esta.
struct EnElCartel<'a> {
    baile: usize,
    nombre: &'a str,
    fase: usize,
    vida: f32,
    t: f32,
}

/// Los dos carteles de la portada, uno a cada lado: los jefes de la noche
/// pegados en la pared. `t` son segundos.
pub(crate) fn carteles_de_la_pared(l: &Layout, izquierda: usize, derecha: usize, t: f32) {
    if !hay_paneles(l) {
        return;
    }
    let o = l.to_screen(0.0, 0.0);
    let (ancho, alto) = (ancho_del_panel(l), l.len(ARENA_H));
    let otro = o.x + l.len(ARENA_W) + o.x * 0.5;
    for (baile, cx) in [(izquierda, o.x * 0.5), (derecha, otro)] {
        let c = EnElCartel {
            baile,
            nombre: BAILES_POR_NOMBRE[baile],
            fase: 0,
            vida: 1.0,
            t: t * 60.0,
        };
        cartel(&c, cx, o.y + alto * 0.10, ancho, alto);
    }
}

/// Los nombres de los bailes en el orden de sus ficheros, como los escriben.
const BAILES_POR_NOMBRE: [&str; vals_core::boss::BAILES] = [
    "El Vals",
    "El Tango",
    "El Charleston",
    "El Cancan",
    "El Flamenco",
];

/// El cartel: el nombre del baile arriba, el jefe en su tinta, y la pieza al
/// pie. Es la carta de presentacion de cada jefe en Cuphead, hecha a la manera
/// de un cartel de 1900.
fn cartel(c: &EnElCartel, cx: f32, y0: f32, ancho: f32, alto: f32) {
    let x0 = cx - ancho * 0.5;
    let u = ancho / 250.0;
    let h = alto * 0.80;
    let (tinta, ropa) = paleta::del_baile(c.baile);
    orla(x0, y0, ancho, h, tinta);

    // El nombre en una banda de tinta, encogido hasta que quepa: "EL
    // CHARLESTON" no mide lo que "EL VALS".
    let titulo = nombre(c.nombre).to_uppercase();
    let mut tam = 42.0 * u;
    while tam > 14.0 && fuentes::medir(&titulo, tam, Cara::Titulo).width > ancho - 40.0 * u {
        tam -= 1.0;
    }
    let banda = 66.0 * u;
    draw_rectangle(x0 + 9.0 * u, y0 + 9.0 * u, ancho - 18.0 * u, banda, TINTA);
    // Dos veces, corrida un pelo: la Poiret es finisima, y en un cartel el
    // titulo es lo mas gordo.
    let y = y0 + 9.0 * u + banda * 0.5 + tam * 0.33;
    carton::gordo(&titulo, cx, y, tam, 0.8 * u, paleta::PAPEL);

    // El escenario del cartel: su tinta con rayos detras, y el jefe encima en
    // silueta. Es el recurso de Toulouse-Lautrec: color plano y una figura
    // negra, y se lee desde el otro lado de la calle.
    let (sx, sy) = (x0 + 9.0 * u, y0 + 9.0 * u + banda);
    let (sw, sh) = (ancho - 18.0 * u, h - banda - 74.0 * u);
    let t = c.t;
    let (pulso, fuerte) = salon::latido(Tema::de(c.baile, c.fase), t);
    rayos(
        Rect::new(sx, sy, sw, sh),
        vec2(cx, sy + sh * 0.56),
        tinta,
        t * 0.0016,
        pulso,
    );
    draw_rectangle_lines(sx, sy, sw, sh, 3.0 * u, TINTA);

    jefes::dibujar(
        c.baile,
        &jefes::Escena {
            centro: vec2(cx, sy + sh * 0.56),
            escala: (sh / 44.0).min(sw / 40.0),
            t,
            fase: c.fase,
            vida: c.vida,
            pulso,
            fuerte,
            tinta: TINTA,
            ropa,
            tablas: None,
        },
    );

    // La pieza, partida por el guion si no cabe: "El Danubio azul" arriba y
    // "Johann Strauss II, 1867" debajo.
    let pieza = nombre(Tema::de(c.baile, c.fase).titulo());
    let mut y = sy + sh + 27.0 * u;
    for (i, trozo) in pieza.split(" - ").enumerate() {
        let (tam, c) = if i == 0 {
            (17.0 * u, TEXT_PAPEL_FUERTE)
        } else {
            (13.5 * u, TEXT_PAPEL)
        };
        fuentes::centrado(trozo, cx, y, tam, Cara::Cuerpo, c);
        y += 20.0 * u;
    }
}

/// Un campo de tinta con rayos que salen de detras de la figura, salpicado
/// hacia los bordes. Se recorta al rectangulo cortando cada rayo en su borde.
pub(crate) fn rayos(r: Rect, foco: Vec2, tinta: Color, giro: f32, pulso: f32) {
    draw_rectangle(r.x, r.y, r.w, r.h, tinta);
    let claro = fade(luz::mezcla(tinta, WHITE, 0.55), 0.30 + 0.16 * pulso);
    // Hasta donde llega un rayo sin salirse.
    let borde = |a: f32| {
        let d = Vec2::from_angle(a);
        let x = if d.x > 0.0 {
            r.x + r.w - foco.x
        } else {
            foco.x - r.x
        };
        let y = if d.y > 0.0 {
            r.y + r.h - foco.y
        } else {
            foco.y - r.y
        };
        foco + d * (x / d.x.abs().max(1e-4)).min(y / d.y.abs().max(1e-4))
    };
    let n = 14;
    let paso = std::f32::consts::TAU / n as f32;
    for i in 0..n {
        // Cada rayo en tajadas finas: asi las esquinas salen cuadradas.
        const TAJADAS: usize = 6;
        for k in 0..TAJADAS {
            let a = giro + (i as f32 + 0.5 * k as f32 / TAJADAS as f32) * paso;
            let b = giro + (i as f32 + 0.5 * (k + 1) as f32 / TAJADAS as f32) * paso;
            draw_triangle(foco, borde(a), borde(b), claro);
        }
    }
    let lado = r.w.min(r.h);
    luz::halo(
        foco,
        lado * 0.5,
        lado * 0.5,
        fade(luz::mezcla(tinta, WHITE, 0.7), 0.55),
    );
    let sombra = luz::mezcla(tinta, TINTA, 0.75);
    luz::vineta(r.x, r.y, r.w, r.h, sombra, 0.55);
    luz::salpicar(
        r.x,
        r.y,
        r.w,
        r.h * 0.45,
        fade(sombra, 0.60),
        fade(sombra, 0.0),
    );
    luz::salpicar(
        r.x,
        r.y + r.h * 0.45,
        r.w,
        r.h * 0.55,
        fade(sombra, 0.0),
        fade(sombra, 0.85),
    );
}

/// El programa de mano: las figuras del baile, con la que suena marcada.
///
/// Es informacion de verdad y no adorno: en un jefe de cuatro figuras, saber
/// por cual vas es saber cuanto queda.
fn programa(world: &World, cx: f32, y0: f32, ancho: f32, alto: f32) {
    let x0 = cx - ancho * 0.5;
    let u = ancho / 250.0;
    let h = alto * 0.80;
    let (tinta, _) = paleta::del_baile(world.baile);
    orla(x0, y0, ancho, h, tinta);

    carton::gordo(
        tx(Texto::Programa),
        cx,
        y0 + 52.0 * u,
        31.0 * u,
        0.7 * u,
        TINTA,
    );
    filete(cx, y0 + 70.0 * u, ancho * 0.36, tinta, u);

    // Las figuras se reparten todo el alto: con tres o con cuatro, el programa
    // va lleno.
    let b = &world.boss;
    let n = b.phase_count().max(1);
    let (arriba, abajo) = (y0 + 92.0 * u, y0 + h - 86.0 * u);
    let paso = ((abajo - arriba) / n as f32).min(120.0 * u);
    let desde = arriba + (abajo - arriba - paso * n as f32) * 0.5;
    for i in 0..n {
        let y = desde + paso * (i as f32 + 0.5);
        let suena = i == b.phase;
        let color = match i.cmp(&b.phase) {
            std::cmp::Ordering::Less => fade(TEXT_PAPEL, 0.75),
            std::cmp::Ordering::Equal => paleta::PAPEL,
            std::cmp::Ordering::Greater => TEXT_PAPEL_FUERTE,
        };
        // La que suena, impresa en la tinta del baile.
        if suena {
            let (w, a) = (ancho - 26.0 * u, 62.0 * u);
            let r = Rect::new(cx - w * 0.5, y - a * 0.5, w, a);
            draw_rectangle(r.x, r.y, r.w, r.h, luz::mezcla(tinta, TINTA, 0.22));
            luz::salpicar(r.x, r.y, r.w, r.h, fade(TINTA, 0.0), fade(TINTA, 0.55));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0 * u, TINTA);
            for x in [r.x, r.x + r.w] {
                rombo(vec2(x, y), 8.0 * u, TINTA);
                rombo(vec2(x, y), 5.0 * u, METER_FULL);
            }
        }
        fuentes::centrado(
            &cartela::ordinal(i),
            cx,
            y - 9.0 * u,
            12.5 * u,
            Cara::Cuerpo,
            fade(color, 0.85),
        );
        let nombre = nombre(b.figura(i));
        // Los nombres largos ("La rueda y el grand ecart") se encogen para
        // caber en la orla en vez de salirse del programa.
        let tam = 24.0 * u;
        let mide = fuentes::medir(nombre, tam, Cara::Titulo).width;
        let tam = tam * ((ancho - 62.0 * u) / mide.max(1.0)).min(1.0);
        let g = if suena { 0.55 } else { 0.3 };
        carton::gordo(nombre, cx, y + 16.0 * u, tam, g * u, color);
        if i < b.phase {
            // Lo ya bailado, tachado a pluma, como en un programa usado.
            let mitad = fuentes::medir(nombre, tam, Cara::Titulo).width * 0.5 + 6.0 * u;
            draw_line(
                cx - mitad,
                y + 11.0 * u,
                cx + mitad,
                y + 7.0 * u,
                2.2 * u,
                fade(TEXT_PAPEL_ROJO, 0.8),
            );
        }
    }

    // Al pie, la rosa.
    filete(cx, y0 + h - 78.0 * u, ancho * 0.36, tinta, u);
    rosa_de_cartel(vec2(cx, y0 + h - 42.0 * u), 15.0 * u, tinta);
}

/// Un filete partido con un rombo en medio.
fn filete(cx: f32, y: f32, medio: f32, tinta: Color, u: f32) {
    for s in [-1.0, 1.0] {
        draw_line(cx + s * 13.0 * u, y, cx + s * medio, y, 1.8 * u, TINTA);
        draw_line(
            cx + s * 20.0 * u,
            y + 4.0 * u,
            cx + s * medio * 0.72,
            y + 4.0 * u,
            1.0 * u,
            fade(TINTA, 0.6),
        );
    }
    rombo(vec2(cx, y + 1.5 * u), 6.5 * u, TINTA);
    rombo(vec2(cx, y + 1.5 * u), 4.0 * u, tinta);
}

/// Una rosa modernista: petalos en espiral y dos tallos que se abren.
pub(crate) fn rosa_de_cartel(c: Vec2, r: f32, tinta: Color) {
    let hoja = color_u8!(74, 104, 78, 255);
    for s in [-1.0, 1.0] {
        let mut antes = c + vec2(s * r * 0.6, r * 0.3);
        for k in 1..=10 {
            let f = k as f32 / 10.0;
            let p = c + vec2(
                s * r * (0.6 + 4.4 * f),
                r * (0.3 + 0.75 * (f * 4.2).sin() * (1.0 - f * 0.4)),
            );
            draw_line(antes.x, antes.y, p.x, p.y, r * 0.16 * (1.3 - f), TINTA);
            antes = p;
        }
        for (f, a) in [(1.9, -0.55), (3.1, 0.75), (4.3, -0.5)] {
            let p = c + vec2(s * r * f, r * (0.35 + a * 0.5));
            draw_ellipse(p.x, p.y, r * 0.62, r * 0.27, s * a * 50.0, TINTA);
            draw_ellipse(p.x, p.y, r * 0.48, r * 0.17, s * a * 50.0, hoja);
        }
    }
    draw_circle(c.x, c.y, r + r * 0.12, TINTA);
    for (k, f) in [(0, 1.0), (1, 0.76), (2, 0.52), (3, 0.28)] {
        let d = Vec2::from_angle(k as f32 * 2.1) * r * 0.10;
        draw_circle(c.x + d.x, c.y + d.y, r * f + r * 0.05, TINTA);
        draw_circle(
            c.x + d.x,
            c.y + d.y,
            r * f - r * 0.05,
            luz::mezcla(tinta, if k & 1 == 0 { TINTA } else { WHITE }, 0.16),
        );
    }
}

/// Una orla de cartel: papel un punto mas claro, tinta gruesa, un filete de la
/// tinta del baile por dentro y las esquinas en escalera.
///
/// Hierve con la linea, sembrada por donde esta: las dos del cartel y el
/// programa son distintas y no tiemblan a la par.
fn orla(x: f32, y: f32, w: f32, h: f32, tinta: Color) {
    let centro = vec2(x + w * 0.5, y + h * 0.5);
    let semilla = (x as u64) << 20 ^ y as u64;
    // La sombra que deja una hoja puesta encima de otra. No hierve.
    luz::cuad(
        [
            vec2(x + 5.0, y + 7.0),
            vec2(x + w + 7.0, y + 7.0),
            vec2(x + w + 7.0, y + h + 9.0),
            vec2(x + 5.0, y + h + 9.0),
        ],
        [fade(TINTA, 0.22); 4],
    );
    draw_rectangle(x, y, w, h, color_u8!(238, 227, 200, 255));
    luz::fibras(Rect::new(x, y, w, h), color_u8!(120, 92, 60, 150));
    trazo::hervir(centro, centro.distance(vec2(x, y)), semilla, || {
        draw_rectangle_lines(x, y, w, h, 7.0, TINTA);
        draw_rectangle_lines(x + 6.0, y + 6.0, w - 12.0, h - 12.0, 2.4, fade(tinta, 0.85));
    });
}

/// El paspartu: el papel de alrededor, puesto **encima** de lo que se sale.
///
/// Lo que desborda la lamina —balas que escapan, el sol del club, los tejados
/// del arrabal, la bambalina del Moulin Rouge— manchaba el papel. En un cartel
/// nada se sale de la plancha, asi que aqui tampoco: despues de pintar el
/// mundo, el papel de alrededor se vuelve a poner encima y lo tapa, y luego el
/// grano y el marco. Mas barato que un scissor y no toca el render instanciado
/// de las balas, que va por su cuenta.
pub(crate) fn paspartu(l: &Layout) {
    paspartu_de(l, vec2(ARENA_W, ARENA_H));
}

/// El paspartu de una lamina de `tam` unidades. El paseo es apaisado
/// y su papel tiene que cortar por otro sitio.
pub(crate) fn paspartu_de(l: &Layout, tam: Vec2) {
    let o = l.to_screen(0.0, 0.0);
    let (w, h) = (l.len(tam.x), l.len(tam.y));
    let (sw, sh) = (screen_width(), screen_height());
    let papel = paleta::PAPEL;
    draw_rectangle(0.0, 0.0, sw, o.y, papel);
    draw_rectangle(0.0, o.y + h, sw, sh - o.y - h, papel);
    draw_rectangle(0.0, o.y, o.x, h, papel);
    draw_rectangle(o.x + w, o.y, sw - o.x - w, h, papel);

    // La fibra va solo en el papel: cuatro tiras alrededor de la lamina.
    let fibra = fade(color_u8!(120, 92, 60, 255), 0.75);
    for r in [
        Rect::new(0.0, 0.0, sw, o.y),
        Rect::new(0.0, o.y + h, sw, sh - o.y - h),
        Rect::new(0.0, o.y, o.x, h),
        Rect::new(o.x + w, o.y, sw - o.x - w, h),
    ] {
        luz::fibras(r, fibra);
    }
    marco(l, tam);
}

/// El marco de la lamina: tinta gruesa y una esquina Deco en cada canto.
///
/// El borde sigue siendo informacion —dice hasta donde se puede llegar— y por
/// eso sigue nitido. Lo que cambia es que ahora tambien dice que lo de dentro
/// esta impreso.
///
/// Y hierve como la orla del cartel: es tinta repasada a mano. Un pixel como
/// mucho, y la linea gorda tapa de sobra el borde del paspartu al moverse.
fn marco(l: &Layout, tam: Vec2) {
    let o = l.to_screen(0.0, 0.0);
    let medio = vec2(l.len(tam.x), l.len(tam.y)) * 0.5;
    let semilla = (o.x as u64) << 20 ^ o.y as u64;
    trazo::hervir(o + medio, medio.length(), semilla, || trazar_marco(l, tam));
}

fn trazar_marco(l: &Layout, tam: Vec2) {
    let o = l.to_screen(0.0, 0.0);
    let (w, h) = (l.len(tam.x), l.len(tam.y));
    let gordo = l.len(5.0);
    let fino = l.len(1.2).max(1.0);
    let aire = l.len(6.5);

    draw_rectangle_lines(o.x, o.y, w, h, gordo, TINTA);
    // El filete de oro por dentro, y otro de tinta por fuera, separado: es lo
    // que hace que parezca una orla impresa y no un rectangulo de programador.
    let d = gordo * 0.5;
    draw_rectangle_lines(
        o.x + d,
        o.y + d,
        w - d * 2.0,
        h - d * 2.0,
        fino * 1.6,
        fade(METER_FULL, 0.42),
    );
    draw_rectangle_lines(
        o.x - aire,
        o.y - aire,
        w + aire * 2.0,
        h + aire * 2.0,
        fino * 1.6,
        fade(TINTA, 0.70),
    );
    // En cada esquina, un rombo de oro sobre el marco.
    for c in [o, o + vec2(w, 0.0), o + vec2(0.0, h), o + vec2(w, h)] {
        rombo(c, l.len(11.0), TINTA);
        rombo(c, l.len(7.6), METER_FULL);
        rombo(c, l.len(3.6), color_u8!(168, 40, 48, 255));
    }
}

fn draw_arena(l: &Layout, baile: usize, tema: Tema, t: f32) {
    salon::dibujar(l, baile, tema, t);
}

/// La estela. Se muestrea a ritmo de tick en el core, asi que se ve igual a 60
/// que a 144 Hz.
fn draw_trail(world: &World, l: &Layout) {
    for (point, age) in world.player.trail.iter_newest_first() {
        // Cuadratico: la cola se apaga rapido y no deja una serpiente sucia.
        let strength = (1.0 - age) * (1.0 - age);
        let s = l.to_screen(point.pos.x, point.pos.y);
        let r = l.len(player::PLAYER_SPRITE_RADIUS * 0.8 * (1.0 - age));
        let color = if point.dashing { TRAIL_DASH } else { TRAIL };
        luz::halo(s, r * 1.7, r * 1.7, fade(color, strength * 0.62));
    }
}

fn draw_player(world: &World, alpha: f32, l: &Layout) {
    let p = world.player.render_pos(alpha);
    let s = l.to_screen(p.x, p.y);
    let sprite_r = l.len(player::PLAYER_SPRITE_RADIUS);

    // Fase continua en ticks: el parpadeo va al ritmo de la simulacion y no al
    // de los fps, asi que se ve igual en cualquier monitor.
    let t = world.tick as f32 + alpha;

    // Durante los i-frames el cuerpo palpita. Es la senal de "ahora mismo las
    // balas no te tocan", y tiene que leerse de un vistazo.
    let body_alpha = if world.player.is_invulnerable() {
        0.35 + 0.4 * ((t * 0.9).sin() * 0.5 + 0.5)
    } else {
        1.0
    };

    // El halo se queda: es lo que la separa del fondo cuando la pantalla se
    // llena. Lo que cambia es lo que hay dentro.
    // Es el foco que la sigue: un charco de luz en el suelo, y ella dentro.
    let foco = fade(PLAYER_GLOW, body_alpha);
    luz::halo(
        s + vec2(0.0, sprite_r * 1.6),
        l.len(92.0),
        l.len(40.0),
        foco,
    );
    luz::halo(s, sprite_r * 4.2, sprite_r * 4.2, foco);
    // La elegancia sube con cada figura superada: la bailarina baila mejor
    // segun avanza el vals. Es solo cosmetico, pero de un vistazo dice por
    // donde vas. Antes subia por jefe caido; ahora que el baile es un jefe,
    // sube por fase, que ademas se nota mas veces por partida.
    let figuras = world.boss.phase_count();
    let elegancia = if figuras > 1 {
        world.boss.phase as f32 / (figuras - 1) as f32
    } else {
        0.0
    };
    let figura = skeleton::pose(&world.player, t, world.mode == Mode::Platform, elegancia);
    // Un 60 % mas grande que el esqueleto. A tamano 1 media 27 pixeles, que es
    // un marcianito; a 1.4 ya era una bailarina, y a 1.6 ademas se le ve la
    // cara. La hitbox no cambia: es el punto de 2.5 que se dibuja encima de
    // todo, y ese es el que manda.
    let gesto = protagonista::Gesto::de(&world.player, t);
    protagonista::dibujar(&figura, &gesto, s, &l.escalado(TALLA), body_alpha, false);

    // Anillo de focus: se cierra sobre la hitbox conforme entras en modo lento.
    let ft = world.player.focus_t;
    if ft > 0.0 {
        let r = sprite_r * (2.0 - 0.8 * ft);
        draw_circle_lines(s.x, s.y, r, 1.5, fade(HITBOX, ft * 0.9));
    }

    // Radio de roce, visible solo en focus: es informacion util al aprender,
    // pero pintarla siempre ensuciaria la pantalla justo cuando mas limpia
    // tiene que estar.
    if ft > 0.0 {
        draw_circle_lines(
            s.x,
            s.y,
            l.len(player::GRAZE_RADIUS),
            1.0,
            fade(METER, ft * 0.25),
        );
    }

    // La ventana de parry abierta. Se dibuja el alcance real, ni mas ni menos:
    // que el jugador pueda aprender la distancia mirando.
    if world.player.is_parrying() {
        let r = l.len(player::PARRY_RADIUS);
        draw_circle(s.x, s.y, r, fade(PARRYABLE, 0.10));
        draw_circle_lines(s.x, s.y, r, 2.0, fade(PARRY_RING, 0.75));
    }

    // La hitbox real. Siempre visible: aprender que casi todo el personaje es
    // decorativo es parte de aprender el juego.
    draw_circle(
        s.x,
        s.y,
        l.len(player::PLAYER_HITBOX_RADIUS) * (1.0 + 0.6 * ft),
        HITBOX,
    );
}

/// Dibuja la figura: falda, huesos arqueados, manos, zapatos, cabeza y tocado.
///
/// **Todo se pinta dos veces: engordado en tinta y luego del tamano real en
/// color.** Eso es un contorno de verdad —el mismo grosor en cada trazo, sin
/// post-proceso ni una segunda pasada de render— y es lo que separa un dibujo
/// de un monigote de neon. Antes eran estas mismas dos pasadas con la gorda
/// transparente, que es el truco contrario: en vez de recortar la figura contra
/// el fondo, la difuminaba.
pub(crate) fn draw_figura(
    p: &Pose,
    centro: Vec2,
    l: &Layout,
    alfa: f32,
    cuerpo: Color,
    tela: Color,
) {
    // Los jefes no llevan cintas y algunos no llevan falda. En vez de un campo
    // mas en la pose, se mira si la geometria es degenerada: si el ultimo punto
    // esta donde el primero, esa parte no existe.
    let hay_cintas = p.cintas[0][N_CINTA - 1] != p.cintas[0][0];
    let hay_falda = p.falda[0] != p.falda[N_FALDA - 1];
    let punto = |j: Vec2| centro + vec2(j.x, j.y) * l.scale();
    let cadera = punto(p.joints[skeleton::CADERA]);

    // --- Cintas ---
    // Van detras de todo: son lo mas lejano y lo mas tenue. No llevan contorno
    // porque son mas finas que la propia tinta.
    for cinta in p.cintas.iter().filter(|_| hay_cintas) {
        for k in 0..N_CINTA - 1 {
            let (a, b) = (punto(cinta[k]), punto(cinta[k + 1]));
            let t = 1.0 - k as f32 / (N_CINTA - 1) as f32;
            let g = l.len(0.8 * t).max(0.8);
            draw_line(a.x, a.y, b.x, b.y, g, fade(tela, alfa * 0.5 * t));
        }
    }

    // La silueta entera a un grosor. `engorde` la infla en unidades logicas:
    // con engorde y tinta sale el contorno, con cero y color sale el relleno.
    let silueta = |engorde: f32, c_cuerpo: Color, c_tela: Color| {
        // --- Falda ---
        // Plana y opaca, no dos capas translucidas. Un cartel se imprimia a
        // tintas planas, y ademas asi la falda tapa lo que hay detras en vez de
        // dejarlo entrever, que es la mitad de lo que hacia parecer esto un
        // esqueleto.
        if hay_falda {
            let bajo: Vec<Vec2> = p
                .falda
                .iter()
                .map(|q| {
                    let v = punto(*q) - cadera;
                    cadera + v.normalize_or_zero() * (v.length() + l.len(engorde))
                })
                .collect();
            for i in 0..N_FALDA - 1 {
                draw_triangle(cadera, bajo[i], bajo[i + 1], c_tela);
            }
            // Los costados del abanico son radios de la cadera: engordar hacia
            // fuera no los ensancha ni un pelo, asi que hay que trazarlos.
            if engorde > 0.0 {
                let g = l.len(engorde * 2.0);
                for extremo in [bajo[0], bajo[N_FALDA - 1]] {
                    draw_line(cadera.x, cadera.y, extremo.x, extremo.y, g, c_tela);
                }
            }
        }

        // --- Corpino ---
        // El torso deja de ser una linea y pasa a tener silueta. Se engorda
        // empujando cada esquina desde el centro, que en un cuadrilatero
        // convexo es exactamente un contorno.
        let q: Vec<Vec2> = p.corpino.iter().map(|v| punto(*v)).collect();
        let centroide = (q[0] + q[1] + q[2] + q[3]) * 0.25;
        let q: Vec<Vec2> = q
            .iter()
            .map(|v| *v + (*v - centroide).normalize_or_zero() * l.len(engorde))
            .collect();
        draw_triangle(q[0], q[1], q[2], c_cuerpo);
        draw_triangle(q[0], q[2], q[3], c_cuerpo);

        // --- Huesos ---
        for (a, b, r0, r1, arqueo) in HUESOS {
            hueso(
                punto(p.joints[a]),
                punto(p.joints[b]),
                r0 + engorde,
                r1 + engorde,
                arqueo,
                l,
                c_cuerpo,
            );
        }

        // --- Manos ---
        for (j, r) in REMATES {
            let m = punto(p.joints[j]);
            draw_circle(m.x, m.y, l.len(r + engorde), c_cuerpo);
        }

        // --- Zapatos ---
        // Un pie redondo se lee como una pelota; uno alargado y cruzado a la
        // espinilla se lee como un zapato. Apuntan hacia fuera, cada uno al
        // suyo, que es como se planta una bailarina.
        for (rodilla, pie, hacia) in [
            (skeleton::RODILLA_I, skeleton::PIE_I, 1.0),
            (skeleton::RODILLA_D, skeleton::PIE_D, -1.0),
        ] {
            let r = punto(p.joints[rodilla]);
            let f = punto(p.joints[pie]);
            let d = (f - r).normalize_or_zero();
            let delante = vec2(-d.y, d.x) * hacia;
            let ang = delante.y.atan2(delante.x).to_degrees();
            let c = f + delante * l.len(skeleton::ZAPATO.0 * 0.3);
            draw_ellipse(
                c.x,
                c.y,
                l.len(skeleton::ZAPATO.0 + engorde),
                l.len(skeleton::ZAPATO.1 + engorde),
                ang,
                c_cuerpo,
            );
        }

        // --- Cabeza y tocado ---
        let cabeza = punto(p.joints[skeleton::CABEZA]);
        draw_circle(
            cabeza.x,
            cabeza.y,
            l.len(skeleton::RADIO_CABEZA + engorde),
            c_cuerpo,
        );
        tocado(p.tocado, cabeza, punto(p.mono), engorde, l, c_cuerpo);
    };

    let tinta = fade(TINTA, alfa);
    trazo::tinta(|| silueta(TINTA_GRUESA, tinta, tinta));
    silueta(0.0, fade(cuerpo, alfa), fade(tela, alfa));
}

/// El fantasma: al morir, la bailarina sube flotando, se mece y se desvanece.
///
/// Es lo que hace Cuphead, y es lo mas amable que se puede hacer con una
/// muerte: no es un castigo, es una salida de escena. Dura poco mas de un
/// segundo, es casi transparente y no tapa balas. Lleva aureola, porque un
/// fantasma de dibujo animado sin aureola es una sabana.
pub fn fantasma(world: &World, donde: (f32, f32), edad: f32, l: &Layout) {
    const DURA: f32 = 1.4;
    if !(0.0..DURA).contains(&edad) {
        return;
    }
    let k = edad / DURA;
    let alfa = (1.0 - k) * 0.6;
    let vaiven = (edad * 6.0).sin() * 7.0;
    let centro = l.to_screen(donde.0, donde.1 - k * 110.0) + vec2(vaiven, 0.0);
    let ls = l.escalado(TALLA);
    let t = world.tick as f32;
    let pose = skeleton::pose(&world.player, t, false, 1.0);
    let gesto = protagonista::Gesto {
        cara: protagonista::Expresion::Alma,
        ..protagonista::Gesto::de(&world.player, t)
    };
    protagonista::dibujar(&pose, &gesto, centro, &ls, alfa, true);

    // La aureola, por encima del lazo.
    let (cabeza, r) = protagonista::cabeza(&pose);
    let (cabeza, r) = (centro + cabeza * ls.scale(), ls.len(r));
    draw_ellipse_lines(
        cabeza.x,
        cabeza.y - r * 2.0,
        r * 1.1,
        r * 0.35,
        0.0,
        2.0,
        fade(METER_FULL, alfa * 1.4),
    );
}

/// Que bailarin sale en el combate.
///
/// **Es `baile`, no `boss_index`**, y la diferencia se paso por alto varios
/// trozos. Desde que se entra a los bailes por la pista, `World::empezar_en`
/// deja un solo jefe en la lista, asi que `boss_index` vale siempre 0: los
/// cuatro jefes se dibujaban con el cuerpo y la coreografia del vals, solo
/// cambiados de color. La pareja del tango y las patadas del cancan no salian
/// en ninguna partida. La musica ya leia `baile`; el cuerpo no.
fn bailarin(world: &World) -> usize {
    world.baile
}

/// Lo que lleva en la cabeza, dibujado alrededor del punto `mono`.
///
/// Un cartel de epoca no dibuja caras: Toulouse-Lautrec resuelve una bailarina
/// entera con la silueta y el sombrero. Aqui igual, y sale gratis porque la
/// pose ya calcula el punto de encima de la cabeza.
fn tocado(t: skeleton::Tocado, cabeza: Vec2, mono: Vec2, engorde: f32, l: &Layout, c: Color) {
    use skeleton::{RADIO_CABEZA as R, Tocado};

    let arriba = (mono - cabeza).normalize_or_zero();
    let lado = vec2(-arriba.y, arriba.x);
    let grados = lado.y.atan2(lado.x).to_degrees();

    match t {
        // El rodete alto de la protagonista y del vals.
        Tocado::Mono => {
            let r = l.len(skeleton::RADIO_MONO * 1.35 + engorde);
            draw_circle(mono.x, mono.y, r, c);
        }
        // Pelo pegado y partido: el tango se baila con la cabeza quieta.
        Tocado::Liso => {
            let cen = cabeza + arriba * l.len(R * 0.42);
            let (w, h) = (l.len(R * 1.02 + engorde), l.len(R * 0.60 + engorde));
            draw_ellipse(cen.x, cen.y, w, h, grados, c);
        }
        // El casquete de los anos veinte, con la cinta a un lado.
        Tocado::Casquete => {
            let cen = cabeza + arriba * l.len(R * 0.34);
            let (w, h) = (l.len(R * 1.20 + engorde), l.len(R * 0.88 + engorde));
            draw_ellipse(cen.x, cen.y, w, h, grados, c);
            let lazo = cen + lado * l.len(R * 1.05);
            draw_circle(lazo.x, lazo.y, l.len(1.1 + engorde), c);
        }
        // El penacho del Moulin Rouge: tres plumas abriendose. Se reusa
        // `hueso`, asi que salen estrechandose y curvadas sin escribir nada.
        Tocado::Penacho => {
            for (sep, alto) in [(-0.55, 3.4), (0.0, 4.6), (0.55, 3.6)] {
                let dir = (arriba + lado * sep).normalize_or_zero();
                let punta = mono + dir * l.len(alto);
                hueso(mono, punta, 1.0 + engorde, 0.3 + engorde, sep * 1.4, l, c);
            }
        }
        // La peineta de la flamenca: el mono bajo, el abanico de carey
        // encima y la flor a un lado.
        Tocado::Peineta => {
            let cen = cabeza + arriba * l.len(R * 0.5);
            let (w, h) = (l.len(R * 1.1 + engorde), l.len(R * 1.4 + engorde));
            draw_ellipse(cen.x, cen.y, w, h, grados + 90.0, c);
            let flor = cabeza + (lado - arriba * 0.2) * l.len(R * 1.1);
            draw_circle(flor.x, flor.y, l.len(1.3 + engorde), c);
        }
    }
}

/// Un hueso que se estrecha hacia la punta y **se arquea**.
///
/// Se traza con circulos solapados en vez de con un poligono: a este tamano se
/// ve igual, las uniones salen redondeadas gratis y son cuatro lineas.
///
/// El arqueo desplaza el control de una Bezier cuadratica en perpendicular al
/// hueso. Es lo que convierte un palo en una manguera: el trazo se curva y el
/// codo deja de verse, que es como se dibuja un brazo y como no se dibuja un
/// esqueleto. Con arqueo cero sale exactamente la recta de siempre.
fn hueso(a: Vec2, b: Vec2, r0: f32, r1: f32, arqueo: f32, l: &Layout, color: Color) {
    const PASOS: usize = 9;
    let desvio = l.len(arqueo);
    for i in 0..=PASOS {
        let t = i as f32 / PASOS as f32;
        let p = skeleton::trazo(a, b, desvio, t);
        let r = l.len(r0 + (r1 - r0) * t).max(0.6);
        draw_circle(p.x, p.y, r, color);
    }
}

/// Las vidas del HUD: las que se tenian y cuando se perdio la ultima. Es lo
/// unico que hace falta para que el corazon que se pierde lata, se encoja y se
/// vacie en vez de apagarse de un fotograma a otro.
#[derive(Default)]
pub struct Corazones {
    vidas: u32,
    /// Las vidas que habia antes del ultimo golpe.
    desde: u32,
    golpe: f64,
}

/// Lo que tarda en vaciarse un corazon perdido, en segundos.
const VACIARSE: f32 = 0.4;

impl Corazones {
    /// Apunta las vidas de este frame. Si bajan arranca el vaciado; si suben,
    /// que es reintentar, se ponen sin mas.
    fn mirar(&mut self, vidas: u32) {
        if vidas < self.vidas {
            self.desde = self.vidas;
            self.golpe = get_time();
        }
        self.vidas = vidas;
    }

    /// El tamano y lo lleno que esta el corazon `i`.
    fn corazon(&self, i: u32, acabado: bool) -> (f32, f32) {
        let t = (get_time() - self.golpe) as f32 / VACIARSE;
        if i < self.vidas {
            // Con la ultima late: es el unico momento en que hay que mirarla.
            if self.vidas == 1 && !acabado {
                let f = (get_time() * 1.3).fract() as f32;
                let latido =
                    (1.0 - f * 7.0).max(0.0) + 0.6 * (1.0 - (f - 0.2).abs() * 9.0).max(0.0);
                return (1.0 + 0.22 * latido, 1.0);
            }
            return (1.0, 1.0);
        }
        if i >= self.desde || t >= 1.0 {
            return (1.0, 0.0);
        }
        // Se hincha, se encoge de mas y vuelve a su tamano, ya hueco.
        let escala = 1.0 + 0.35 * jefes::suave(jefes::tramo(t, 0.0, 0.15))
            - 0.6 * jefes::suave(jefes::tramo(t, 0.15, 0.6))
            + 0.25 * jefes::suave(jefes::tramo(t, 0.6, 1.0));
        (escala, 1.0 - jefes::tramo(t, 0.3, 1.0))
    }
}

/// Las vidas y las cartas del super, como en Cuphead.
///
/// Un corazon por vida que se puede tener, rojo los que quedan y huecos los
/// perdidos: se cuentan de un vistazo y dicen cuantas habia, que la carta con
/// "HP 3" no decia.
fn draw_cartas(world: &World, l: &Layout, corazones: &mut Corazones, super_: &[Trozo]) {
    let vidas = (world.lives, world.vidas_de_salida());
    let o = l.to_screen(0.0, ARENA_H);
    cartas(
        o,
        l,
        corazones,
        vidas,
        world.is_over(),
        &world.player,
        super_,
    );
}

/// Las cartas en la esquina `o` (abajo a la izquierda de la lamina). Aparte de
/// `draw_cartas` para que el paseo lleve las mismas: la vida se lee igual en la
/// calle que en el salon. `vidas` son las que quedan y las que se pueden tener;
/// `super_` es el boton del super, que se ensena cuando esta lleno.
pub(crate) fn cartas(
    o: Vec2,
    l: &Layout,
    corazones: &mut Corazones,
    (vidas, tope): (u32, u32),
    acabado: bool,
    jugadora: &player::Player,
    super_: &[Trozo],
) {
    corazones.mirar(vidas);
    let tope = tope.max(vidas);
    // A la escala de la lamina, pero sin pasarse: en el movil en vertical la
    // lamina es tan pequena que no se leeria, y la calle en una pantalla
    // grande la tiene tan grande que el HUD gritaria.
    let k = l.scale().clamp(0.75, 1.4);
    let len = |v: f32| v * k;
    let (x0, y) = (o.x + len(22.0), o.y - len(24.0));
    let paso = len(26.0);
    let r = len(6.5);
    let canto = (r * 0.28).max(1.5);
    for i in 0..tope {
        let (escala, lleno) = corazones.corazon(i, acabado);
        let c = vec2(x0 + i as f32 * paso, y - r * 0.25);
        modista::corazon(c, r * escala, canto, lleno, protagonista::LAZO);
    }

    // El super en cinco cartas que se llenan de abajo arriba. Una barra
    // continua dice lo mismo, pero cinco cartas dicen ademas cuanto falta de
    // un vistazo.
    let m = jugadora.meter_ratio();
    let lleno = jugadora.meter_full();
    let relleno = if lleno { METER_FULL } else { METER };
    let (cw, ch, hueco) = (len(13.5), len(21.0), len(4.0));
    let margen = len(1.6);
    let x1 = x0 + (tope.max(1) - 1) as f32 * paso + len(28.0);
    let cy = y - ch * 0.5;
    for i in 0..5 {
        let x = x1 + i as f32 * (cw + hueco);
        let k = (m * 5.0 - i as f32).clamp(0.0, 1.0);
        carta(x, cy, cw, ch, paleta::PAPEL);
        if k > 0.0 {
            let alto = (ch - margen * 2.0) * k;
            draw_rectangle(
                x + margen,
                cy + ch - margen - alto,
                cw - margen * 2.0,
                alto,
                relleno,
            );
        }
    }

    // La etiqueta se queda: en las primeras partidas de verdad nadie supo para
    // que servia la barra hasta que dijo "SUPER".
    let x_super = x1 + 5.0 * (cw + hueco) + len(3.0);
    let base = cy + ch * 0.75;
    let letra = len(12.0);
    con_sombra(
        |dx, c| fuentes::texto("SUPER", x_super + dx, base + dx, letra, Cara::Cuerpo, c),
        if lleno { METER_FULL } else { TEXT },
    );
    if lleno {
        // Latido y aviso explicito del boton: si no lo dice, no existe. Antes
        // decia ESPACIO siempre, con el mando en la mano y con el super
        // cambiado de tecla.
        let t = (get_time() as f32 * 6.0).sin() * 0.5 + 0.5;
        let ancho = fuentes::medir("SUPER", letra, Cara::Cuerpo).width;
        glifos::texto(
            super_,
            x_super + ancho + len(8.0),
            base,
            len(14.5),
            fade(METER_FULL, 0.55 + 0.45 * t),
        );
    }
}

/// Una carta: papel con borde de tinta.
fn carta(x: f32, y: f32, w: f32, h: f32, fondo: Color) {
    draw_rectangle(x, y, w, h, fondo);
    draw_rectangle_lines(x, y, w, h, 2.0, TINTA);
}

const X: f32 = 14.0;

fn put(text: &str, color: Color, y: &mut f32) {
    fuentes::texto(text, X, *y, 17.0, Cara::Cuerpo, color);
    *y += 18.0;
}

/// Bloque de rendimiento, comun al juego y a la escena de stress.
fn stats_block(stats: &FrameStats, steps: u32, y: &mut f32) {
    put(&format!("{:>6.1} fps", stats.fps()), TEXT, y);
    put(&format!("p50 {:>5.2} ms", stats.p50_ms()), TEXT_DIM, y);
    put(
        &format!("p99 {:>5.2} ms", stats.p99_ms()),
        // Rojo por encima de 20 ms: ahi ya se nota el tiron.
        if stats.p99_ms() > 20.0 {
            HITBOX
        } else {
            TEXT_DIM
        },
        y,
    );
    *y += 6.0;
    put(&format!("sim  {:>5.3} ms", stats.sim_ms()), TEXT_DIM, y);
    put(&format!("draw {:>5.3} ms", stats.render_ms()), TEXT_DIM, y);
    put(
        &format!("steps/frame {steps}"),
        if steps > 1 { HITBOX } else { TEXT_DIM },
        y,
    );
}

/// Overlay de la escena de stress. Sin jugador: solo cuenta y coste.
pub fn bench_overlay(
    stats: &FrameStats,
    bullets: &Bullets,
    target: usize,
    steps: u32,
    gpu: Option<&BulletRenderer>,
) {
    let mut y = 26.0;
    put("ESCENA DE STRESS", TEXT_PAPEL_ROJO, &mut y);
    y += 6.0;
    stats_block(stats, steps, &mut y);
    y += 6.0;
    put(
        &format!("balas    {:>6}", bullets.live_count()),
        TEXT,
        &mut y,
    );
    put(&format!("objetivo {:>6}", target), TEXT_PAPEL, &mut y);
    put(
        &format!("slots    {:>6}", bullets.scanned_slots()),
        TEXT_PAPEL,
        &mut y,
    );
    y += 6.0;
    match gpu {
        Some(r) => {
            put("render  INSTANCIADO", TEXT_PAPEL_FUERTE, &mut y);
            put(&format!("instancias {:>6}", r.drawn), TEXT_PAPEL, &mut y);
            put(&format!("culling    {:>6}", r.culled), TEXT_PAPEL, &mut y);
            put("draw calls      1", TEXT_PAPEL_FUERTE, &mut y);
        }
        None => {
            put("render  MACROQUAD", TEXT_PAPEL_ROJO, &mut y);
            put(
                &format!("draw calls {:>6}", bullets.live_count() * 2),
                TEXT_PAPEL_ROJO,
                &mut y,
            );
        }
    }
    fuentes::texto(
        "estos numeros van a docs/PERF.md",
        X,
        screen_height() - 14.0,
        15.0,
        Cara::Cuerpo,
        TEXT_PAPEL,
    );
}

pub fn debug_overlay(world: &World, stats: &FrameStats, steps: u32, chispas: usize, n: &Nombres) {
    let mut y = 26.0;
    stats_block(stats, steps, &mut y);

    y += 6.0;
    put(&format!("tick    {}", world.tick), TEXT_PAPEL, &mut y);
    put(
        &format!(
            "figura  {}/{}  {}",
            world.boss.phase + 1,
            world.boss.phase_count(),
            world.boss.phase_name()
        ),
        TEXT_PAPEL,
        &mut y,
    );
    put(&format!("vidas   {}", world.lives), TEXT_PAPEL, &mut y);
    put(&format!("chispas {chispas}"), TEXT_PAPEL, &mut y);
    put(
        &format!("modo    {}", world.mode.nombre()),
        TEXT_PAPEL,
        &mut y,
    );
    put(
        &format!("balas   {}", world.bullets.live_count()),
        TEXT_PAPEL,
        &mut y,
    );
    put(
        &format!("muertes {}", world.player.deaths),
        if world.player.deaths > 0 {
            TEXT_PAPEL_ROJO
        } else {
            TEXT_PAPEL
        },
        &mut y,
    );

    y += 6.0;
    put(
        &format!("medidor {:>3.0}%", world.player.meter_ratio() * 100.0),
        if world.player.meter_full() {
            TEXT_PAPEL_FUERTE
        } else {
            TEXT_PAPEL
        },
        &mut y,
    );
    put(
        &format!(
            "parry {}  graze {}",
            world.player.parries, world.player.grazes
        ),
        TEXT_PAPEL,
        &mut y,
    );

    // Frame data del dash: es lo que hay que mirar para afinar el feel.
    y += 6.0;
    let d = &world.player.dash;
    put(
        &format!("vel  {:>5.0}", world.player.vel.length()),
        TEXT_PAPEL,
        &mut y,
    );
    put(
        &format!(
            "dash {:>2}  iframes {:>3}",
            d.ticks_left, world.player.iframes
        ),
        if world.player.is_invulnerable() {
            TEXT_PAPEL_ROJO
        } else {
            TEXT_PAPEL
        },
        &mut y,
    );
    put(
        &format!("cd   {:>2}  buffer  {:>3}", d.cooldown, d.buffer),
        TEXT_PAPEL,
        &mut y,
    );

    // Con los nombres de lo que se este usando. Esta es la linea que esta
    // puesta todo el rato, asi que es la que de verdad se lee: tenerla en
    // teclado mientras el menu decia otra cosa era peor que no tener ninguna.
    // M, F1 y F3 son del teclado siempre, tambien con el mando en la mano.
    let tecla = |t| glifos::boton(Boton::Tecla(t));
    let help = txg(
        Texto::Ayuda,
        &[
            &n.disparar,
            &n.saltar,
            &n.dash,
            &n.parry,
            &n.super_,
            &n.focus,
            &n.pausa,
            &n.reintentar,
            &tecla("M"),
            &tecla("F1"),
            &tecla("F3"),
        ],
    );
    let tam = glifos::encoger(&help, 15.0, screen_width() - 2.0 * X);
    glifos::texto(&help, X, screen_height() - 14.0, tam, TEXT_PAPEL);
}

/// Aviso de una linea. Verde si fue bien, rojo si no.
pub fn banner(msg: &str, error: bool) {
    let color = if error {
        TEXT_PAPEL_ROJO
    } else {
        TEXT_PAPEL_FUERTE
    };
    fuentes::texto(msg, X, screen_height() - 38.0, 17.0, Cara::Cuerpo, color);
}

/// Chivato de grabacion. Se graba siempre, asi que conviene que se vea.
pub fn recording_badge(ticks: u64) {
    let texto = format!("REC {:>5}t   F2 guardar", ticks);
    let m = fuentes::medir(&texto, 15.0, Cara::Cuerpo);
    draw_circle(screen_width() - m.width - 26.0, 20.0, 4.0, TEXT_PAPEL_ROJO);
    fuentes::derecha(
        &texto,
        screen_width() - 16.0,
        25.0,
        15.0,
        Cara::Cuerpo,
        TEXT_PAPEL,
    );
}

/// Estado de la reproduccion de un replay.
pub fn replay_badge(tick: usize, total: usize, divergencia: Option<u64>) {
    let acabado = tick >= total;
    let texto = if acabado {
        format!("REPLAY  fin ({total}t)   R repetir")
    } else {
        format!("REPLAY  {tick}/{total}")
    };
    fuentes::derecha(
        &texto,
        screen_width() - 16.0,
        25.0,
        17.0,
        Cara::Cuerpo,
        TEXT_PAPEL_FUERTE,
    );

    if let Some(t) = divergencia {
        let aviso = format!("DIVERGENCIA en el tick {t}");
        fuentes::derecha(
            &aviso,
            screen_width() - 16.0,
            48.0,
            19.0,
            Cara::Cuerpo,
            TEXT_PAPEL_ROJO,
        );
    }
}

/// Las chispas, encima de todo.
pub fn particulas(p: &Particulas, l: &Layout) {
    p.draw(|q| l.to_screen(q.x, q.y), l.scale());
}

#[cfg(test)]
mod tests {
    use super::*;
    use vals_core::{Mode, World};

    #[test]
    fn cada_baile_se_dibuja_con_su_bailarin() {
        // El bug que vigila: se elegia el cuerpo con `boss_index`, que al entrar
        // por la pista vale siempre 0, y los cuatro jefes salian como el vals.
        for baile in 0..vals_core::boss::BAILES {
            let w = World::empezar_en(7, Mode::Flight, baile);
            assert_eq!(w.boss_index, 0, "la premisa: la pista deja un solo jefe");
            assert_eq!(bailarin(&w), baile, "el baile {baile} sale con otro cuerpo");
        }
    }

    #[test]
    fn el_recorrido_dice_hasta_donde_llegaste() {
        // La barra del KO es lo que convierte cien intentos a ciegas en cien
        // intentos con informacion, asi que tiene que ser honesta.
        let mut w = World::with_mode(7, Mode::Flight);
        let figuras = w.boss.phase_count();
        assert!(
            figuras >= 2,
            "este test necesita un jefe con varias figuras"
        );

        // Recien empezado, casi nada.
        assert!(recorrido(&w) < 0.05, "empieza cerca de cero");

        // Y cuanto mas lejos llegas, mas marca. Es lo unico que se le pide: no
        // es una estadistica, es saber si te quedaste cerca.
        let mut antes = recorrido(&w);
        for fase in 1..figuras {
            w.boss.phase = fase;
            let ahora = recorrido(&w);
            assert!(
                ahora > antes,
                "la figura {fase} no marca mas que la anterior"
            );
            antes = ahora;
        }

        // Y nunca se sale de la barra, pase lo que pase con los indices.
        w.boss.phase = figuras + 5;
        let r = recorrido(&w);
        assert!((0.0..=1.0).contains(&r), "se ha salido de la barra: {r}");
    }
}
