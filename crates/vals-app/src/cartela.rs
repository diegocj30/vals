//! Las cartelas: lo que presenta un baile antes de bailarlo.
//!
//! Es lo que hace que un jefe parezca un numero de un programa y no el
//! siguiente enemigo. Cuphead lo hace con su "READY? WALLOP!"; aqui lo que toca
//! anunciar es **el baile, la figura y la pieza que suena**, porque ese es el
//! juego.
//!
//! Dos clases, y la diferencia importa:
//!
//! - **La de entrada para el mundo.** Se lee antes de empezar, no mientras te
//!   disparan: una cartela que hay que leer esquivando no se lee.
//! - **La de figura no lo para.** Salta al cambiar de fase, en mitad del
//!   combate, mientras el jefe toma aire (`RESPIRO_TICKS`). Ahi parar seria
//!   quitarle el ritmo a lo que va bien.
//!
//! Y un fundido entre escenas, que es lo que separa un corte de un cambio.

use macroquad::prelude::*;

use crate::carton;
use crate::draw::Layout;
use crate::fuentes::{self, Cara};
use crate::idioma::{Texto, tx};
use crate::jefes::tramo;
use crate::luz::{self, mezcla};
use crate::paleta::{self, ORO, TINTA};

// Todo esto va en **segundos de reloj**, no en ticks. Es presentacion: tiene
// que durar lo mismo a 60 que a 144 Hz, y sobre todo tiene que seguir corriendo
// mientras la cartela de entrada tiene el mundo parado, que es justo cuando no
// hay ticks.

/// Lo que dura la cartela de entrada: lo justo para leer tres lineas sin que
/// apetezca saltarsela.
const ENTRADA: f32 = 2.5;
/// Y la de figura, que solo tiene una linea. Mas que el respiro del jefe: el
/// velo se va con el respiro y el letrero se queda un poco mas.
const FIGURA: f32 = 1.8;
/// Cuando se va el velo de la de figura, en segundos desde que sale: con las
/// primeras balas de la figura nueva, que tienen que verse limpias.
const VELO_FIGURA: (f32, f32) = (0.55, 0.95);
/// Y el grito de salida, que tiene que ser un golpe y no un letrero.
const GRITO: f32 = 0.9;
/// Aparicion y desaparicion.
const ENTRA: f32 = 0.36;
const SALE: f32 = 0.5;
/// Lo que tarda en poder saltarse.
///
/// Sin esto la cartela se salta sola: se entra a un baile pulsando un boton, y
/// ese mismo boton sigue pulsado el frame siguiente. Ademas de mirar flancos y
/// no si algo esta apretado, hace falta un margen: hasta el flanco mas limpio
/// llega demasiado pronto si vienes de aporrear el mando.
const GRACIA: f32 = 0.7;

const VELO: Color = color_u8!(16, 9, 14, 255);
const TEXTO: Color = color_u8!(246, 234, 206, 255);
const TENUE: Color = color_u8!(190, 170, 140, 255);

/// El terciopelo del telon y el galon dorado del borde.
const TELON: Color = color_u8!(122, 28, 38, 255);
/// Pliegues por mitad.
const PLIEGUES: usize = 7;

/// Como se llama cada figura en el programa.
const ORDINALES: [Texto; 4] = [
    Texto::Figura1,
    Texto::Figura2,
    Texto::Figura3,
    Texto::Figura4,
];

/// El ordinal de una figura. Si algun dia un jefe tiene mas de cuatro, se queda
/// sin ordinal en vez de reventar: una cartela es presentacion, y la
/// presentacion nunca debe tumbar el juego.
pub(crate) fn ordinal(numero: usize) -> String {
    ORDINALES.get(numero).map_or("", |t| tx(*t)).to_owned()
}

/// La letra de la cartela de cambio de figura, en unidades de la lamina: el
/// nombre de la figura y su ordinal.
const LETRA_FIGURA: f32 = 46.0;
const LETRA_ORDEN: f32 = 15.0;

/// Rasteriza de antemano la letra de las cartelas de cambio de figura de un
/// baile, con sus nombres ya traducidos.
///
/// La primera vez que sale un texto, macroquad rasteriza sus glifos y sube el
/// atlas entero a la GPU. En mitad del combate eso era un frame de 9 a 13 ms
/// en cada cambio de figura (ver `docs/PERF.md`). Al entrar al baile el telon
/// esta cerrado y no se nota: se mide aqui lo que se dibujara luego, y medir
/// rasteriza lo mismo que dibujar.
pub fn precalentar<'a>(l: &Layout, figuras: impl Iterator<Item = &'a str>) {
    for (i, figura) in figuras.enumerate() {
        fuentes::medir(figura, l.len(LETRA_FIGURA), Cara::Titulo);
        fuentes::medir(&ordinal(i), l.len(LETRA_ORDEN), Cara::Cuerpo);
    }
}

/// Una cartela en pantalla.
pub struct Cartela {
    baile: String,
    /// "FIGURA PRIMERA" y demas. Un programa de mano numera los numeros, y ese
    /// ordinal es la mitad de lo que hace que esto parezca un espectaculo.
    orden: String,
    figura: String,
    pieza: String,
    /// Una linea de la historia debajo de todo (ver `prologo`). Vacia en las
    /// que no la llevan.
    lema: String,
    restante: f32,
    total: f32,
    /// Si para el mundo mientras se lee.
    para: bool,
    /// Si es la de cambio de figura, que se dibuja aparte.
    cambio: bool,
    /// La tinta del baile que anuncia.
    tinta: Color,
}

impl Cartela {
    /// La de entrada a un baile. Para el mundo.
    pub fn entrada(baile: &str, figura: &str, pieza: &str) -> Self {
        Self {
            baile: baile.to_owned(),
            orden: ordinal(0),
            figura: figura.to_owned(),
            pieza: pieza.to_owned(),
            lema: String::new(),
            restante: ENTRADA,
            total: ENTRADA,
            para: true,
            cambio: false,
            tinta: paleta::del_baile(1).0,
        }
    }

    /// La de cambio de figura. No para nada.
    ///
    /// `numero` es la figura en la que se entra, contando desde cero. En un
    /// jefe de tres o cuatro figuras, saber por cual vas es informacion de
    /// verdad y no adorno: dice cuanto queda.
    pub fn figura(figura: &str, numero: usize) -> Self {
        Self {
            baile: String::new(),
            orden: ordinal(numero),
            figura: figura.to_owned(),
            pieza: String::new(),
            lema: String::new(),
            restante: FIGURA,
            total: FIGURA,
            para: false,
            cambio: true,
            tinta: paleta::del_baile(1).0,
        }
    }

    /// La de entrada a un paseo. La misma que la de un baile, pero el paseo no
    /// es una figura: en el programa de mano va delante de todas, y eso es un
    /// prologo.
    pub fn prologo(paseo: &str, subtitulo: &str, pieza: &str) -> Self {
        Self {
            orden: tx(Texto::Prologo).to_owned(),
            ..Self::entrada(paseo, subtitulo, pieza)
        }
    }

    /// La misma, con una linea de la historia al pie.
    pub fn con_lema(self, lema: &str) -> Self {
        Self {
            lema: lema.to_owned(),
            ..self
        }
    }

    /// La misma, en la tinta de un baile.
    pub fn en_tinta(self, baile: usize) -> Self {
        Self {
            tinta: paleta::del_baile(baile).0,
            ..self
        }
    }

    /// El grito de salida, al acabar la cartela de entrada. Corto, grande y sin
    /// parar el mundo: el combate ya ha empezado.
    pub fn a_bailar() -> Self {
        Self::grito(tx(Texto::ABailar))
    }

    /// Un grito cualquiera. El paseo no se baila, se anda.
    pub fn grito(texto: &str) -> Self {
        Self {
            baile: texto.to_owned(),
            orden: String::new(),
            figura: String::new(),
            pieza: String::new(),
            lema: String::new(),
            restante: GRITO,
            total: GRITO,
            para: false,
            cambio: false,
            tinta: paleta::del_baile(1).0,
        }
    }

    /// Si es la de entrada a un baile, que es la que para el mundo.
    pub fn es_de_entrada(&self) -> bool {
        self.para
    }

    /// Un frame. Devuelve `false` cuando se ha acabado.
    pub fn step(&mut self, dt: f32) -> bool {
        self.restante = (self.restante - dt).max(0.0);
        self.restante > 0.0
    }

    /// Si el mundo tiene que esperar a que termine.
    pub fn para_el_mundo(&self) -> bool {
        self.para && self.restante > 0.0
    }

    /// Si ya lleva puesta lo bastante como para poder saltarla.
    pub fn se_puede_saltar(&self) -> bool {
        self.total - self.restante >= GRACIA
    }

    /// Se salta con cualquier tecla, porque la segunda vez ya te la sabes.
    /// Devuelve al principio de la salida para que no corte en seco.
    pub fn saltar(&mut self) {
        if self.se_puede_saltar() {
            self.restante = self.restante.min(SALE);
        }
    }

    /// Cuanto se ve, de 0 a 1.
    fn opacidad(&self) -> f32 {
        let entrando = ((self.total - self.restante) / ENTRA).min(1.0);
        let saliendo = (self.restante / SALE).min(1.0);
        entrando.min(saliendo).clamp(0.0, 1.0)
    }

    pub fn dibujar(&self, l: &Layout) {
        self.dibujar_en(l, vec2(vals_core::ARENA_W, vals_core::ARENA_H));
    }

    /// Sobre una lamina de `tam` unidades: la del paseo es apaisada.
    pub fn dibujar_en(&self, l: &Layout, tam: Vec2) {
        let a = self.opacidad();
        if a <= 0.0 {
            return;
        }
        if self.cambio {
            return self.dibujar_cambio(l, tam, a);
        }
        let o = l.to_screen(0.0, 0.0);
        let (w, h) = (l.len(tam.x), l.len(tam.y));
        let cx = o.x + w * 0.5;
        let puesta = self.total - self.restante;

        if !self.para {
            // Un grito: solo la letra, que llega grande y se clava.
            let golpe = 1.0 + 0.5 * (1.0 - tramo(puesta, 0.0, 0.14)).powi(2);
            let tam = carton::a_medida(&self.baile, l.len(92.0), w * 0.86, Cara::Titulo);
            // La letra se pide siempre al mismo tamano, que cada uno que se
            // pide es una letra nueva en el atlas: lo que llega de lejos es la
            // luz de detras.
            let c = vec2(cx, o.y + h * 0.30);
            carton::gloria(c, l.len(260.0) * golpe, self.tinta, puesta * 0.5, a);
            carton::rotulo(&self.baile, cx, c.y + tam * 0.34, tam, self.tinta, a);
            return;
        }

        // El velo deja ver el sitio, y sobre todo a quien espera arriba.
        luz::degradado(
            o.x,
            o.y,
            w,
            h,
            &[
                (0.0, fade(VELO, 0.30 * a)),
                (0.35, fade(VELO, 0.72 * a)),
                (1.0, fade(VELO, 0.86 * a)),
            ],
        );

        // El carton se abre desde el centro y se cierra igual: es lo que hace
        // que la cartela se *presente* en vez de aparecer.
        let abre = crate::jefes::suave(a);
        let u = l.scale();
        let c = vec2(cx, o.y + h * 0.52);
        let medio = vec2(l.len(268.0) * abre, l.len(136.0));
        if medio.x < l.len(20.0) {
            return;
        }
        let corte = carton::carton(c, medio, self.tinta, 0.47, puesta * 0.10, u);
        let letra = tramo(abre, 0.75, 1.0);
        if letra <= 0.0 {
            return;
        }
        let hueco = medio.x * 2.0 - l.len(44.0);

        let nombre = self.baile.to_uppercase();
        let tam = carton::a_medida(&nombre, l.len(86.0), hueco, Cara::Titulo);
        let y = (c.y - medio.y + corte) * 0.5 + tam * 0.35;
        carton::rotulo(&nombre, cx, y, tam, mezcla(self.tinta, TINTA, 0.30), letra);

        // "FIGURA PRIMERA" antes del nombre: un programa de mano numera los
        // numeros, y eso es lo que dice que esto es un espectaculo y no una
        // pantalla de carga.
        let linea = |s: &str, dy: f32, tam: f32, c: Color| {
            let tam = carton::a_medida(s, l.len(tam).max(9.0), hueco, Cara::Cuerpo);
            fuentes::centrado(s, cx, corte + l.len(dy), tam, Cara::Cuerpo, fade(c, letra));
        };
        linea(&self.orden, 27.0, 15.0, ORO);
        linea(&self.figura, 60.0, 30.0, TEXTO);
        carton::filete(cx, corte + l.len(78.0), l.len(150.0), u, letra * 0.8);
        linea(&self.pieza, 104.0, 17.0, TENUE);

        if !self.lema.is_empty() {
            let tam = carton::a_medida(&self.lema, l.len(19.0).max(10.0), w * 0.92, Cara::Cuerpo);
            let y = c.y + medio.y + l.len(50.0);
            fuentes::centrado(&self.lema, cx, y, tam, Cara::Cuerpo, fade(TEXTO, letra));
        }
    }

    /// La de cambio de figura: un velo suave, la orla de la de entrada y todo a
    /// la escala de la lamina. La de antes iba en pixeles y sin nada detras, y
    /// en mitad de las balas no se leia: el cambio de figura pasaba sin verse.
    ///
    /// El velo se va con el respiro del jefe; lo que queda es el letrero.
    fn dibujar_cambio(&self, l: &Layout, tam: Vec2, a: f32) {
        let o = l.to_screen(0.0, 0.0);
        let (w, h) = (l.len(tam.x), l.len(tam.y));
        let cx = o.x + w * 0.5;
        let cy = o.y + h * 0.36;
        let puesta = self.total - self.restante;
        let velo = a * (1.0 - tramo(puesta, VELO_FIGURA.0, VELO_FIGURA.1));
        let apertura = (puesta / ENTRA).min(1.0);

        // Una franja de lado a lado, que se deshace arriba y abajo.
        let nada = fade(VELO, 0.0);
        let medio = fade(VELO, velo * 0.80);
        luz::degradado(
            o.x,
            cy - l.len(110.0),
            w,
            l.len(220.0),
            &[(0.0, nada), (0.32, medio), (0.68, medio), (1.0, nada)],
        );
        let u = l.scale();
        let mw = w * 0.42 * apertura;
        for s in [-1.0, 1.0] {
            carton::filete(cx, cy + s * l.len(50.0), mw, u, a);
        }
        if !self.orden.is_empty() {
            let letra = l.len(LETRA_ORDEN);
            let y = cy - l.len(24.0);
            fuentes::centrado(&self.orden, cx, y, letra, Cara::Cuerpo, fade(ORO, a));
        }
        let y = cy + l.len(26.0);
        carton::rotulo(&self.figura, cx, y, l.len(LETRA_FIGURA), self.tinta, a);
    }
}

/// El telon entre escenas.
///
/// Es la diferencia entre un corte y un cambio. Antes era un rectangulo negro
/// que se desvanecia; ahora son **dos mitades de terciopelo que entran y
/// salen**, que cuesta lo mismo y convierte una transicion en un numero.
///
/// Corre con el reloj de pared y no con los ticks, y no es un detalle: tiene que
/// avanzar **mientras la cartela tiene el mundo parado**, que es exactamente
/// cuando no hay ticks. La primera version metia esto en el bucle de simulacion
/// y la pantalla se quedaba negra para siempre al entrar a un baile.
pub struct Fundido {
    restante: f32,
    total: f32,
}

impl Fundido {
    pub fn nuevo() -> Self {
        Self {
            restante: 0.0,
            total: 1.0,
        }
    }

    /// Arranca un telon que dura `segundos`.
    pub fn empezar(&mut self, segundos: f32) {
        self.restante = segundos;
        self.total = segundos.max(0.001);
    }

    pub fn step(&mut self, dt: f32) {
        self.restante = (self.restante - dt).max(0.0);
    }

    /// Lo cerrado que esta, de 0 a 1. Cerrado del todo al empezar y abierto al
    /// acabar.
    fn cerrado(&self) -> f32 {
        if self.restante <= 0.0 {
            return 0.0;
        }
        // Al cuadrado: sale disparado y se remansa, que es como pesa una tela.
        let t = self.restante / self.total;
        t * t
    }

    pub fn dibujar(&self) {
        telon(self.cerrado());
    }
}

/// Las dos mitades del telon, cerradas `k` de 0 a 1. El final tambien lo
/// usa: la funcion acaba con el telon bajado.
pub fn telon(k: f32) {
    if k <= 0.0 {
        return;
    }
    let (w, h) = (screen_width(), screen_height());
    let media = w * 0.5 * k;

    let (oscuro, claro) = (mezcla(TELON, TINTA, 0.66), mezcla(TELON, WHITE, 0.12));
    for (orilla, centro) in [(0.0, media), (w, w - media)] {
        // Cada pliegue va de sombra a luz y vuelta: es lo que lo hace caer. Se
        // aprietan hacia el centro, que es de donde se tira de la tela.
        let en = |f: f32| orilla + (centro - orilla) * f;
        for i in 0..PLIEGUES {
            let f = |k: f32| (i as f32 + k) / PLIEGUES as f32;
            for (a, b, ca, cb) in [
                (0.0, 0.45, oscuro, TELON),
                (0.45, 0.62, TELON, claro),
                (0.62, 1.0, claro, oscuro),
            ] {
                let (xa, xb) = (en(f(a)), en(f(b)));
                let bajo = |c: Color| mezcla(c, TINTA, 0.55);
                luz::cuad(
                    [vec2(xa, 0.0), vec2(xb, 0.0), vec2(xb, h), vec2(xa, h)],
                    [ca, cb, bajo(cb), bajo(ca)],
                );
            }
        }
        // Y el borde interior, dorado, que es lo que dice "teatro".
        let dentro = (centro - orilla).signum();
        let g = (h * 0.008).max(3.0);
        draw_rectangle(centro - if dentro > 0.0 { g } else { 0.0 }, 0.0, g, h, ORO);
        draw_line(centro, 0.0, centro, h, 2.0, TINTA);
    }
}

fn fade(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_de_entrada_para_el_mundo_y_la_de_figura_no() {
        // Una cartela que hay que leer esquivando no se lee; y parar el mundo
        // en mitad de un combate que va bien le quita el ritmo. Son dos cosas
        // distintas a proposito.
        assert!(Cartela::entrada("El Vals", "El paso de cambio", "x").para_el_mundo());
        assert!(!Cartela::figura("El giro natural", 1).para_el_mundo());
    }

    #[test]
    fn se_desvanece_por_los_dos_lados_y_se_acaba() {
        let mut c = Cartela::entrada("El Vals", "El paso de cambio", "x");
        assert!(c.opacidad() < 0.1, "empieza invisible");
        for _ in 0..24 {
            c.step(1.0 / 60.0);
        }
        assert!(c.opacidad() > 0.99, "y llega a verse entera");
        while c.step(1.0 / 60.0) {}
        assert!(c.opacidad() < 0.1, "y se va sin cortar en seco");
        assert!(!c.para_el_mundo(), "y deja de parar el mundo");
    }

    #[test]
    fn no_se_puede_saltar_nada_mas_salir() {
        // El bug que esto vigila salio jugando: "casi ni se ve, sale un instante
        // aunque no pulses nada". Se entra a un baile pulsando un boton, y ese
        // boton sigue pulsado cuando aparece la cartela.
        let mut c = Cartela::entrada("El Vals", "El paso de cambio", "x");
        assert!(!c.se_puede_saltar(), "recien salida no");
        c.saltar();
        assert!(c.restante > SALE, "y saltarla ahi no hace nada");

        for _ in 0..(GRACIA * 60.0) as u32 + 2 {
            c.step(1.0 / 60.0);
        }
        assert!(c.se_puede_saltar(), "pasada la gracia si");
    }

    #[test]
    fn el_grito_sale_tras_la_entrada_y_no_se_encadena() {
        // Tras la de entrada viene el grito; tras el grito, nada. Si el grito
        // contase como entrada, se volveria a lanzar a si mismo para siempre.
        assert!(Cartela::entrada("El Vals", "El paso de cambio", "x").es_de_entrada());
        let grito = Cartela::a_bailar();
        assert!(!grito.es_de_entrada(), "el grito se encadenaria");
        assert!(!grito.para_el_mundo(), "el combate ya ha empezado");
        assert!(!Cartela::figura("El giro natural", 1).es_de_entrada());
    }

    #[test]
    fn saltarla_no_la_corta_en_seco() {
        // La segunda vez ya te la sabes, pero quitarla de golpe se ve como un
        // parpadeo. Saltar deja justo la salida.
        let mut c = Cartela::entrada("El Vals", "El paso de cambio", "x");
        // Pasada la gracia, que si no no deja.
        for _ in 0..70 {
            c.step(1.0 / 60.0);
        }
        c.saltar();
        assert!(c.restante <= SALE);
        assert!(c.restante > 0.0, "todavia tiene que desvanecerse");
    }

    #[test]
    fn el_telon_empieza_cerrado_y_acaba_abierto() {
        let mut f = Fundido::nuevo();
        assert_eq!(f.restante, 0.0, "de serie no tapa nada");
        assert_eq!(f.cerrado(), 0.0);
        f.empezar(0.3);
        assert!(f.cerrado() > 0.99, "tiene que arrancar cerrado del todo");
        for _ in 0..30 {
            f.step(1.0 / 60.0);
        }
        assert_eq!(f.restante, 0.0);
        assert_eq!(f.cerrado(), 0.0, "y acabar abierto del todo");
        // Y pasarse de pasos no lo deja en negativo.
        f.step(1.0 / 60.0);
        assert_eq!(f.restante, 0.0);
    }

    #[test]
    fn el_telon_se_abre_sin_volver_atras() {
        // Una tela que titubea se ve como un fallo. Abre y no vuelve.
        let mut f = Fundido::nuevo();
        f.empezar(0.5);
        let mut antes = f.cerrado();
        for _ in 0..40 {
            f.step(1.0 / 60.0);
            let ahora = f.cerrado();
            assert!(ahora <= antes, "el telon se ha vuelto a cerrar");
            antes = ahora;
        }
    }
}
