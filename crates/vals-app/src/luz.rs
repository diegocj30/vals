//! La luz: degradados, halos, focos y el salpicado de la litografia.
//!
//! Hasta aqui todo era tinta plana, y la luz se fingia apilando rectangulos y
//! circulos transparentes: tres franjas hacian un cielo y tres elipses un
//! foco. Se notaban los escalones, y sobre todo **nada iluminaba nada**: una
//! lampara era un dibujo de una lampara.
//!
//! Esto son las cuatro o cinco piezas con las que se ilumina una escena, y
//! todas son lo mismo: triangulos con un color distinto en cada vertice. La
//! GPU ya sabe mezclar entre vertices, asi que no hace falta ni un shader, van
//! en el mismo lote que el resto del dibujo y en web salen igual.
//!
//! **Y el salpicado** (`salpicar`), que es lo que evita que esto parezca un
//! degradado de ordenador. En una litografia de 1900 los medios tonos se hacian
//! salpicando tinta con un cepillo de dientes —el *crachis* de
//! Toulouse-Lautrec—: de lejos es una sombra y de cerca son puntos. Es una
//! textura de puntos generada al arrancar, igual que todo lo demas.
//!
//! Aqui viven tambien los circulos y las elipses del juego. Los de macroquad
//! son poligonos de veinte lados midan lo que midan, y una luna de veinte
//! lados se le ven las esquinas. Se llaman igual a proposito: quien los
//! importa de aqui no cambia nada mas.

use std::cell::RefCell;
use std::f32::consts::TAU;

use macroquad::prelude::*;
use macroquad::window::get_internal_gl;
use vals_core::rng::Pcg32;

/// Un color con otra opacidad.
pub(crate) fn fade(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

/// Un color entre dos.
pub(crate) fn mezcla(a: Color, b: Color, k: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * k,
        a.g + (b.g - a.g) * k,
        a.b + (b.b - a.b) * k,
        a.a + (b.a - a.a) * k,
    )
}

/// Manda triangulos sueltos a macroquad, con un color por vertice.
fn malla(vertices: &[Vertex], indices: &[u16]) {
    con_textura(None, vertices, indices);
}

fn con_textura(textura: Option<&Texture2D>, vertices: &[Vertex], indices: &[u16]) {
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.texture(textura);
    gl.draw_mode(DrawMode::Triangles);
    gl.geometry(vertices, indices);
}

fn vertice(p: Vec2, c: Color) -> Vertex {
    Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c)
}

// ---------------------------------------------------------------------------
// Redondo
// ---------------------------------------------------------------------------

/// Los lados que le hacen falta a un circulo de `r` pixeles para no ensenar
/// las esquinas: menos de medio pixel entre la cuerda y el arco. Los puntitos
/// se quedan en ocho, asi que en total salen menos vertices que antes.
fn lados(r: f32) -> usize {
    ((r.max(0.0).sqrt() * 4.6) as usize).clamp(8, 96)
}

pub(crate) fn draw_circle(x: f32, y: f32, r: f32, c: Color) {
    draw_ellipse(x, y, r, r, 0.0, c);
}

pub(crate) fn draw_ellipse(x: f32, y: f32, w: f32, h: f32, grados: f32, c: Color) {
    let n = lados(w.abs().max(h.abs()));
    let giro = Vec2::from_angle(grados.to_radians());
    let o = vec2(x, y);
    let mut v = [vertice(o, c); 98];
    let mut idx = [0u16; 96 * 3];
    for i in 0..n {
        let a = Vec2::from_angle(i as f32 / n as f32 * TAU);
        v[i + 1] = vertice(o + giro.rotate(vec2(a.x * w, a.y * h)), c);
        let sig = if i + 1 == n { 1 } else { i + 2 };
        idx[i * 3..i * 3 + 3].copy_from_slice(&[0, i as u16 + 1, sig as u16]);
    }
    malla(&v[..=n], &idx[..n * 3]);
}

pub(crate) fn draw_circle_lines(x: f32, y: f32, r: f32, grosor: f32, c: Color) {
    draw_ellipse_lines(x, y, r, r, 0.0, grosor, c);
}

pub(crate) fn draw_ellipse_lines(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    grados: f32,
    grosor: f32,
    c: Color,
) {
    // Un anillo de verdad, con las esquinas compartidas: hecho de segmentos
    // sueltos se le veian las muescas entre uno y otro.
    let n = lados(w.abs().max(h.abs()));
    let giro = Vec2::from_angle(grados.to_radians());
    let (o, g) = (vec2(x, y), grosor * 0.5);
    let mut v = [vertice(o, c); 192];
    let mut idx = [0u16; 96 * 6];
    for i in 0..n {
        let a = Vec2::from_angle(i as f32 / n as f32 * TAU);
        v[i * 2] = vertice(o + giro.rotate(vec2(a.x * (w - g), a.y * (h - g))), c);
        v[i * 2 + 1] = vertice(o + giro.rotate(vec2(a.x * (w + g), a.y * (h + g))), c);
        let (p, q) = (i as u16 * 2, ((i + 1) % n) as u16 * 2);
        idx[i * 6..i * 6 + 6].copy_from_slice(&[p, p + 1, q + 1, p, q + 1, q]);
    }
    malla(&v[..n * 2], &idx[..n * 6]);
}

// ---------------------------------------------------------------------------
// Luz
// ---------------------------------------------------------------------------

/// Un cuadrilatero con un color en cada esquina, en orden.
pub(crate) fn cuad(p: [Vec2; 4], c: [Color; 4]) {
    let v = [0, 1, 2, 3].map(|i| vertice(p[i], c[i]));
    malla(&v, &[0, 1, 2, 0, 2, 3]);
}

/// Un degradado vertical: los colores de `paradas`, cada uno a su altura de 0
/// (arriba) a 1 (abajo).
pub(crate) fn degradado(x: f32, y: f32, w: f32, h: f32, paradas: &[(f32, Color)]) {
    for par in paradas.windows(2) {
        let ((f0, c0), (f1, c1)) = (par[0], par[1]);
        let (y0, y1) = (y + h * f0, y + h * f1);
        cuad(
            [vec2(x, y0), vec2(x + w, y0), vec2(x + w, y1), vec2(x, y1)],
            [c0, c0, c1, c1],
        );
    }
}

/// Un degradado horizontal entre dos colores.
pub(crate) fn de_lado(x: f32, y: f32, w: f32, h: f32, izq: Color, der: Color) {
    cuad(
        [
            vec2(x, y),
            vec2(x + w, y),
            vec2(x + w, y + h),
            vec2(x, y + h),
        ],
        [izq, der, der, izq],
    );
}

/// Un charco de luz: todo su color en el centro y nada en el borde, cayendo
/// como cae la luz. Tumbado (`ry` menor que `rx`) es un foco en el suelo.
pub(crate) fn halo(c: Vec2, rx: f32, ry: f32, color: Color) {
    // La caida va al cuadrado, y a los triangulos solo les sale recta: cuatro
    // anillos la siguen lo bastante para que no se vea ninguno.
    const ANILLOS: [f32; 5] = [0.0, 0.22, 0.45, 0.70, 1.0];
    const N: usize = 40;
    let caida = |d: f32| (1.0 - d) * (1.0 - d);
    let mut v = [vertice(c, color); 1 + N * 4];
    let mut idx = [0u16; N * 3 + N * 6 * 3];
    let mut k = 0;
    let mut tri = |a: usize, b: usize, c: usize| {
        idx[k..k + 3].copy_from_slice(&[a as u16, b as u16, c as u16]);
        k += 3;
    };
    for (r, d) in ANILLOS.iter().enumerate().skip(1) {
        let tono = fade(color, caida(*d));
        for i in 0..N {
            let a = Vec2::from_angle(i as f32 / N as f32 * TAU);
            let este = 1 + (r - 1) * N + i;
            let otro = 1 + (r - 1) * N + (i + 1) % N;
            v[este] = vertice(c + vec2(a.x * rx, a.y * ry) * *d, tono);
            if r == 1 {
                tri(0, este, otro);
            } else {
                tri(este - N, este, otro);
                tri(este - N, otro, otro - N);
            }
        }
    }
    malla(&v, &idx);
}

/// Un haz de luz de `a` a `b`, de `ancho_a` a `ancho_b` de medio ancho: entero
/// en el eje, nada en los costados, y de `fuerza.0` a `fuerza.1` a lo largo.
pub(crate) fn haz(a: Vec2, b: Vec2, ancho_a: f32, ancho_b: f32, color: Color, fuerza: (f32, f32)) {
    let lado = (b - a).perp().normalize_or_zero();
    let nada = fade(color, 0.0);
    let (ca, cb) = (fade(color, fuerza.0), fade(color, fuerza.1));
    for s in [-1.0, 1.0] {
        // Dos tiras por costado: el centro lleno y el borde que se deshace.
        let (ma, mb) = (a + lado * ancho_a * 0.45 * s, b + lado * ancho_b * 0.45 * s);
        let (medio_a, medio_b) = (fade(ca, 0.62), fade(cb, 0.62));
        cuad([a, ma, mb, b], [ca, medio_a, medio_b, cb]);
        cuad(
            [ma, a + lado * ancho_a * s, b + lado * ancho_b * s, mb],
            [medio_a, nada, nada, medio_b],
        );
    }
}

/// Oscurece hacia los bordes de un rectangulo, redondo y sin escalones. `hasta`
/// es lo que tapa en las esquinas, de 0 a 1.
pub(crate) fn vineta(x: f32, y: f32, w: f32, h: f32, color: Color, hasta: f32) {
    const NX: usize = 16;
    const NY: usize = 16;
    let mut v = Vec::with_capacity((NX + 1) * (NY + 1));
    let mut idx = Vec::with_capacity(NX * NY * 6);
    for j in 0..=NY {
        for i in 0..=NX {
            let (fx, fy) = (i as f32 / NX as f32, j as f32 / NY as f32);
            let (dx, dy) = (fx * 2.0 - 1.0, fy * 2.0 - 1.0);
            // Entre un ovalo y un rectangulo de esquinas redondas.
            let d = (dx.powi(4) + dy.powi(4) + 0.6 * dx * dx * dy * dy).powf(0.25);
            let k = ((d - 0.62) / 0.55).clamp(0.0, 1.0);
            let a = k * k * (3.0 - 2.0 * k) * hasta;
            v.push(vertice(vec2(x + w * fx, y + h * fy), fade(color, a)));
            if i < NX && j < NY {
                let p = (j * (NX + 1) + i) as u16;
                let q = p + NX as u16 + 1;
                idx.extend_from_slice(&[p, p + 1, q + 1, p, q + 1, q]);
            }
        }
    }
    malla(&v, &idx);
}

// ---------------------------------------------------------------------------
// El salpicado
// ---------------------------------------------------------------------------

/// Lado de la textura de puntos, en texeles.
const LADO: usize = 512;

thread_local! {
    static PUNTOS: RefCell<Option<Texture2D>> = const { RefCell::new(None) };
    static FIBRA: RefCell<Option<Texture2D>> = const { RefCell::new(None) };
}

/// Suma una gota de `r` texeles en `(x, y)`, dando la vuelta en los bordes
/// para que la textura se repita sin costura.
fn gota(alfa: &mut [f32], x: f32, y: f32, r: f32, fuerza: f32) {
    let m = r.ceil() as i32 + 1;
    for dy in -m..=m {
        for dx in -m..=m {
            let (px, py) = (x.floor() as i32 + dx, y.floor() as i32 + dy);
            let d = vec2(px as f32 + 0.5 - x, py as f32 + 0.5 - y).length();
            let a = (r + 0.5 - d).clamp(0.0, 1.0) * fuerza;
            let lado = LADO as i32;
            let k = (py.rem_euclid(lado) * lado + px.rem_euclid(lado)) as usize;
            alfa[k] = alfa[k].max(a);
        }
    }
}

fn textura(alfa: &[f32]) -> Texture2D {
    let bytes: Vec<u8> = alfa
        .iter()
        .flat_map(|a| [255, 255, 255, (a.clamp(0.0, 1.0) * 255.0) as u8])
        .collect();
    let t = Texture2D::from_rgba8(LADO as u16, LADO as u16, &bytes);
    t.set_filter(FilterMode::Linear);
    t
}

/// Los puntos del cepillo: muchisimos finos y unos pocos gordos, a corros.
fn puntos() -> Vec<f32> {
    let mut rng = Pcg32::new(0xC2AC_4150);
    let mut alfa = vec![0.0; LADO * LADO];
    let lado = LADO as f32;
    for _ in 0..15_000 {
        let r = 0.35 + rng.next_f32().powi(5) * 1.5;
        let (x, y) = (rng.next_f32() * lado, rng.next_f32() * lado);
        gota(&mut alfa, x, y, r, 0.45 + 0.55 * rng.next_f32());
    }
    alfa
}

/// La fibra del papel: pelos cortos en todas direcciones y un poco de polvo.
fn fibra() -> Vec<f32> {
    let mut rng = Pcg32::new(0xF1B2_A5E0);
    let mut alfa = vec![0.0; LADO * LADO];
    let lado = LADO as f32;
    for _ in 0..1_100 {
        let mut p = vec2(rng.next_f32(), rng.next_f32()) * lado;
        let mut giro = rng.next_f32() * TAU;
        let fuerza = 0.10 + 0.32 * rng.next_f32().powi(2);
        for _ in 0..(6 + (rng.next_f32() * 22.0) as i32) {
            gota(&mut alfa, p.x, p.y, 0.30, fuerza);
            giro += rng.range_f32(-0.22, 0.22);
            p += Vec2::from_angle(giro);
        }
    }
    for _ in 0..5_000 {
        let (x, y) = (rng.next_f32() * lado, rng.next_f32() * lado);
        gota(&mut alfa, x, y, 0.3, 0.16 * rng.next_f32());
    }
    alfa
}

fn con<R>(
    celda: &'static std::thread::LocalKey<RefCell<Option<Texture2D>>>,
    hacer: fn() -> Vec<f32>,
    f: impl FnOnce(&Texture2D) -> R,
) -> R {
    celda.with(|t| f(t.borrow_mut().get_or_insert_with(|| textura(&hacer()))))
}

/// Las texturas se hacen aqui, al arrancar, y no la primera vez que salen.
pub(crate) fn cargar() {
    con(&PUNTOS, puntos, |_| ());
    con(&FIBRA, fibra, |_| ());
}

/// Alfombra un rectangulo con una textura, a `escala` pixeles por texel y con
/// una esquina de la textura en `desde`, con un color arriba y otro abajo.
fn alfombra(t: &Texture2D, r: Rect, escala: f32, desde: Vec2, arriba: Color, abajo: Color) {
    let paso = LADO as f32 * escala;
    // La primera baldosa que toca el rectangulo, contando desde `desde`.
    let primera = |desde: f32, x: f32| desde + ((x - desde) / paso).floor() * paso;
    let mut y = primera(desde.y, r.y);
    while y < r.y + r.h {
        let (y0, y1) = (y.max(r.y), (y + paso).min(r.y + r.h));
        let tono = |py: f32| mezcla(arriba, abajo, (py - r.y) / r.h.max(1.0));
        let mut x = primera(desde.x, r.x);
        while x < r.x + r.w {
            let (x0, x1) = (x.max(r.x), (x + paso).min(r.x + r.w));
            let v = |px: f32, py: f32| {
                Vertex::new(px, py, 0.0, (px - x) / paso, (py - y) / paso, tono(py))
            };
            con_textura(
                Some(t),
                &[v(x0, y0), v(x1, y0), v(x1, y1), v(x0, y1)],
                &[0, 1, 2, 0, 2, 3],
            );
            x += paso;
        }
        y += paso;
    }
}

/// Salpica de tinta un rectangulo: `arriba` y `abajo` son el color en cada
/// borde, y su opacidad es lo cargado que iba el cepillo.
pub(crate) fn salpicar(x: f32, y: f32, w: f32, h: f32, arriba: Color, abajo: Color) {
    con(&PUNTOS, puntos, |t| {
        alfombra(t, Rect::new(x, y, w, h), 1.25, Vec2::ZERO, arriba, abajo)
    });
}

/// Lo mismo, con los puntos pegados a algo que se mueve: `desde` es un punto
/// suyo en pantalla.
pub(crate) fn salpicar_en(r: Rect, desde: Vec2, arriba: Color, abajo: Color) {
    con(&PUNTOS, puntos, |t| {
        alfombra(t, r, 1.25, desde, arriba, abajo)
    });
}

/// Lo mismo, con los puntos corridos `desde` pixeles: el grano de la pelicula
/// es el mismo salpicado en otro sitio cada fotograma.
pub(crate) fn salpicar_desde(r: Rect, desde: Vec2, c: Color) {
    con(&PUNTOS, puntos, |t| alfombra(t, r, 1.0, desde, c, c));
}

/// La fibra del papel sobre un rectangulo.
pub(crate) fn fibras(r: Rect, c: Color) {
    con(&FIBRA, fibra, |t| alfombra(t, r, 1.5, Vec2::ZERO, c, c));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_circulo_no_ensena_las_esquinas() {
        // La distancia entre la cuerda y el arco: por debajo de un tercio de
        // pixel no se ve ni sin suavizado.
        for r in [1.0, 5.0, 20.0, 60.0, 200.0, 420.0] {
            let n = lados(r) as f32;
            let sagita = r * (1.0 - (std::f32::consts::PI / n).cos());
            assert!(sagita < 0.34, "radio {r}: {sagita} px con {n} lados");
        }
        // Y los puntitos no gastan mas que antes.
        assert!(lados(2.0) <= 8);
    }

    #[test]
    fn las_texturas_son_siempre_las_mismas() {
        // Semilla fija: el papel de hoy es el de manana y el de otro PC.
        assert_eq!(puntos(), puntos());
        assert_eq!(fibra(), fibra());
        // Y no salen ni vacias ni tapadas.
        for t in [puntos(), fibra()] {
            let media = t.iter().sum::<f32>() / t.len() as f32;
            assert!((0.005..0.35).contains(&media), "cubre {media}");
        }
    }
}
