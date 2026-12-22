//! El progreso, guardado entre partidas.
//!
//! Dos caminos, como con el mando, porque tampoco aqui hay ninguno que sirva
//! para los dos:
//!
//! - **Nativo**: un fichero de texto en la carpeta de datos del usuario.
//! - **Web**: `localStorage`, por el **mismo mecanismo de plugins de miniquad**
//!   que ya usan el audio y el mando. Sin `wasm-bindgen`.
//!
//! Se guarda **por nombre y no por indice**. Un indice se rompe en cuanto se
//! reordenan los bailes o entra uno nuevo en medio: el guardado seguiria
//! cargando y diria que tienes hecho el que no es, que es la peor forma de
//! fallar. Con nombres, anadir un baile no toca lo ya guardado.
//!
//! Y con la disciplina del replay: **un guardado ilegible no revienta**, vuelve
//! al valor por defecto. Perder el progreso es malo; no arrancar es peor.
//!
//! Las fichas, las compras, el equipo y las opciones van en la misma linea,
//! cada una con su prefijo (`ficha:`, `compra:`, `tiro:`, `amuleto:`,
//! `opcion:`). Asi la
//! version no sube: un guardado de antes se lee igual —con cero fichas y nada
//! comprado— y uno de ahora abierto por una version vieja solo le da nombres de
//! baile que no existen, que ignora.
//!
//! Las marcas del libro de baile (`marca:` y `jugado:`) entran igual: una
//! version vieja las tomaria por bailes que no existen, y al guardar las
//! devolveria tal cual. Toda la noche es una marca mas, con su nombre
//! (`marca:Toda la noche|...`): el mismo formato y las mismas reglas que las
//! de un baile, sencillo incluido, sin prefijo nuevo que leer.

use vals_core::Equipo;
use vals_core::equipo::{Amuleto, Tiro};

use crate::libro::Marcas;
use crate::opciones::Opciones;

/// Cabecera del formato. Si cambia lo que se guarda **de forma que lo viejo no
/// se entienda**, sube el numero y los guardados viejos se ignoran solos.
const MAGIA: &str = "VALS1";

/// Tope de lo que se lee. Con ocho bailes y sus fichas sobra de largo (hoy no
/// pasa de 800), y pone un limite a lo que un `localStorage` manipulado a mano
/// puede meter en memoria.
const TOPE: usize = 4096;

#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    /// Las pone `web/index.html`. Si faltaran, miniquad las sustituye por un
    /// aviso en consola y el juego arranca igual, sin progreso.
    fn vals_guardar(ptr: *const u8, len: u32);
    fn vals_cargar(ptr: *mut u8, cap: u32) -> i32;
}

/// Lo que sobrevive a cerrar el juego.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Guardado {
    /// Los bailes que ya se han sacado, por nombre.
    pub bailados: Vec<String>,
    /// Las fichas que ya son tuyas, como `paseo:indice`: el nombre del paseo y
    /// su sitio en la lista del RON. Por nombre, igual que los bailes.
    pub fichas: Vec<String>,
    /// Lo comprado a la modista, por nombre. Lo que se tiene en el bolsillo no
    /// se guarda: sale de restar lo comprado a lo cogido, y asi no puede
    /// desincronizarse.
    pub compras: Vec<String>,
    /// Lo que se lleva puesto.
    pub equipo: Equipo,
    /// Si ya se vio el prologo, que sale solo la primera vez. Un guardado de
    /// antes no lo lleva y lo vera una vez, que es justo lo que se quiere.
    pub prologo_visto: bool,
    /// Si ya se vio el final, que sale solo al ganar los cuatro bailes.
    pub final_visto: bool,
    /// Records, intentos, caidas y tiempo jugado: el libro de baile.
    pub marcas: Marcas,
    /// El volumen, el trazo, los controles... Ver `opciones.rs`.
    pub opciones: Opciones,
    /// Lo que falta para ofrecer el modo sencillo en un paseo.
    pub oferta: Oferta,
}

/// Cuando ofrecer el modo sencillo a quien se atasca en un paseo.
///
/// A las tres caidas, y si dice que no, a las diez siguientes. Al segundo no,
/// nunca mas: ya sabe que existe, y un juego que insiste en que lo haces mal
/// se odia. Se guarda, que cerrar el juego no es volver a preguntar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Oferta {
    /// Caidas en los paseos desde la ultima oferta, o desde que se llego a una
    /// puerta: llegar es no estar atascado.
    caidas: u32,
    /// Las veces que ha dicho que no.
    noes: u8,
}

impl Oferta {
    /// Las caidas que hacen falta para ofrecerlo segun las veces que se ha
    /// dicho que no.
    const CAIDAS: [u32; 2] = [3, 10];

    /// Una caida mas en la calle. Dice si toca ofrecerlo.
    pub fn caer(&mut self) -> bool {
        self.caidas = self.caidas.saturating_add(1);
        Self::CAIDAS
            .get(usize::from(self.noes))
            .is_some_and(|n| self.caidas >= *n)
    }

    /// Ha dicho que no.
    pub fn no(&mut self) {
        *self = Self {
            caidas: 0,
            noes: self.noes.saturating_add(1),
        };
    }

    /// Ha llegado a la puerta, o ha dicho que si: se vuelve a contar.
    pub fn llegar(&mut self) {
        self.caidas = 0;
    }

    fn leer(texto: &str) -> Self {
        let mut n = texto.split(',').map(|v| v.parse::<u32>().unwrap_or(0));
        let mut otro = || n.next().unwrap_or(0);
        Self {
            caidas: otro(),
            noes: otro().min(u32::from(u8::MAX)) as u8,
        }
    }
}

impl Guardado {
    /// Sin guardado —la primera vez—, el idioma sale del navegador o del
    /// sistema. Con guardado, del guardado: uno de antes de que hubiera idioma
    /// se queda en espanol, que es en lo que se jugaba.
    pub fn cargar() -> Self {
        match leer() {
            Some(texto) => Self::desde_texto(&texto),
            None => {
                let mut g = Self::default();
                g.opciones.idioma = crate::idioma::de_primeras();
                g
            }
        }
    }

    pub fn guardar(&self) {
        escribir(&self.a_texto());
    }

    pub fn marcar(&mut self, nombre: &str) {
        if !self.tiene(nombre) {
            self.bailados.push(nombre.to_owned());
        }
    }

    pub fn tiene(&self, nombre: &str) -> bool {
        self.bailados.iter().any(|n| n == nombre)
    }

    pub fn tiene_ficha(&self, paseo: &str, i: usize) -> bool {
        let clave = clave_ficha(paseo, i);
        self.fichas.contains(&clave)
    }

    pub fn marcar_ficha(&mut self, paseo: &str, i: usize) {
        if !self.tiene_ficha(paseo, i) {
            self.fichas.push(clave_ficha(paseo, i));
        }
    }

    pub fn compro(&self, nombre: &str) -> bool {
        self.compras.iter().any(|c| c == nombre)
    }

    /// Una linea: la cabecera y los nombres separados por punto y coma.
    ///
    /// Es texto a proposito. Un guardado que se puede abrir con el bloc de
    /// notas se depura mirandolo, y aqui no hay nada que proteger.
    pub(crate) fn a_texto(&self) -> String {
        let mut out = String::from(MAGIA);
        let mut poner = |prefijo: &str, n: &str| {
            // El punto y coma separa, asi que un nombre que lo lleve rompería
            // el formato. Ningun baile se llama asi, pero mas vale quitarlo que
            // fiarse.
            out.push(';');
            out.push_str(prefijo);
            out.push_str(&n.replace(';', " "));
        };
        for n in &self.bailados {
            poner("", n);
        }
        for n in &self.fichas {
            poner(FICHA, n);
        }
        for n in &self.compras {
            poner(COMPRA, n);
        }
        // Lo de serie no se escribe: un guardado sin equipo sale igual que
        // antes de que lo hubiera.
        if self.equipo.tiro != Tiro::default() {
            poner(TIRO, self.equipo.tiro.nombre());
        }
        if self.equipo.amuleto != Amuleto::default() {
            poner(AMULETO, self.equipo.amuleto.nombre());
        }
        for m in self.marcas.lineas() {
            poner(MARCA, &m);
        }
        if self.marcas.jugado > 0 {
            poner(JUGADO, &self.marcas.jugado.to_string());
        }
        // Una version vieja lo leeria como un baile que no existe, y lo ignora.
        if self.prologo_visto {
            poner("", PROLOGO);
        }
        if self.final_visto {
            poner("", FINAL);
        }
        if self.oferta != Oferta::default() {
            let Oferta { caidas, noes } = self.oferta;
            poner(OFERTA, &format!("{caidas},{noes}"));
        }
        // Sin fichas no hay nada que renumerar, y no hace falta decirlo.
        if !self.fichas.is_empty() {
            poner("", FICHAS_DE_TRES);
        }
        for o in self.opciones.a_texto() {
            poner(OPCION, &o);
        }
        out
    }

    pub(crate) fn desde_texto(texto: &str) -> Self {
        let texto = texto.trim();
        let mut trozos = texto.split(';');
        if trozos.next() != Some(MAGIA) {
            // Ni cabecera, ni version que conozcamos, ni nada: se empieza de
            // cero en vez de adivinar.
            return Self::default();
        }
        let mut g = Self::default();
        let mut de_tres = false;
        for n in trozos.map(str::trim).filter(|n| !n.is_empty()) {
            if let Some(f) = n.strip_prefix(FICHA) {
                g.fichas.push(f.to_owned());
            } else if let Some(c) = n.strip_prefix(COMPRA) {
                g.compras.push(c.to_owned());
            } else if let Some(t) = n.strip_prefix(TIRO) {
                // Un nombre que no se conoce (de una version con mas tiros, o
                // tocado a mano) deja el de serie: mejor la aguja que nada.
                g.equipo.tiro = Tiro::por_nombre(t).unwrap_or_default();
            } else if let Some(a) = n.strip_prefix(AMULETO) {
                g.equipo.amuleto = Amuleto::por_nombre(a).unwrap_or_default();
            } else if n == PROLOGO {
                g.prologo_visto = true;
            } else if n == FINAL {
                g.final_visto = true;
            } else if n == FICHAS_DE_TRES {
                de_tres = true;
            } else if let Some(m) = n.strip_prefix(MARCA) {
                g.marcas.leer(m);
            } else if let Some(j) = n.strip_prefix(JUGADO) {
                g.marcas.jugado = j.parse().unwrap_or(0);
            } else if let Some(o) = n.strip_prefix(OFERTA) {
                g.oferta = Oferta::leer(o);
            } else if let Some(o) = n.strip_prefix(OPCION) {
                g.opciones.leer(o);
            } else {
                g.bailados.push(n.to_owned());
            }
        }
        if !de_tres {
            g.fichas = g.fichas.iter().filter_map(|c| renumerar(c)).collect();
        }
        g
    }
}

const FICHA: &str = "ficha:";
const COMPRA: &str = "compra:";
const TIRO: &str = "tiro:";
const AMULETO: &str = "amuleto:";
const PROLOGO: &str = "visto:prologo";
const FINAL: &str = "visto:final";
const MARCA: &str = "marca:";
const JUGADO: &str = "jugado:";
const OPCION: &str = "opcion:";
const OFERTA: &str = "oferta:";

fn clave_ficha(paseo: &str, i: usize) -> String {
    format!("{paseo}:{i}")
}

/// Los guardados nuevos lo llevan: sus fichas ya van con la lista de tres por
/// paseo. Sin el, son de cuando habia mas y se renumeran al leer.
const FICHAS_DE_TRES: &str = "visto:fichas3";

/// De la lista vieja de cada paseo a la de tres: el sitio nuevo de cada
/// ficha, o `None` si ya no esta. Las que se quitan se pierden, y lo comprado
/// con ellas se queda.
const RENUMERA: [(&str, &[Option<usize>]); 4] = [
    ("El paseo de Viena", &[Some(0), None, Some(1), Some(2)]),
    (
        "El paseo del arrabal",
        &[None, Some(0), Some(1), None, Some(2)],
    ),
    (
        "El paseo de Chicago",
        &[Some(0), None, None, Some(1), Some(2)],
    ),
    (
        "El paseo de Montmartre",
        &[Some(0), None, None, Some(1), None, Some(2)],
    ),
];

/// La clave de una ficha de antes con su sitio de ahora, o `None` si se quito.
fn renumerar(clave: &str) -> Option<String> {
    let (paseo, i) = clave.rsplit_once(':')?;
    let Some((_, tabla)) = RENUMERA.iter().find(|(p, _)| *p == paseo) else {
        return Some(clave.to_owned());
    };
    let nuevo = (*tabla.get(i.parse::<usize>().ok()?)?)?;
    Some(clave_ficha(paseo, nuevo))
}

// ---------------------------------------------------------------------------
// Web
// ---------------------------------------------------------------------------

/// miniquad busca esta funcion para cuadrar la version del plugin con la del
/// crate. Sin ella el plugin va igual pero deja un aviso diciendo que nadie lo
/// usa, que es mentira.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vals_guardado_crate_version() -> u32 {
    1
}

#[cfg(target_arch = "wasm32")]
fn leer() -> Option<String> {
    let mut buf = [0u8; TOPE];
    // SAFETY: se le pasa un buffer propio y su capacidad; el lado de JS escribe
    // como mucho `cap` bytes y devuelve cuantos ha escrito, o negativo si no
    // habia nada guardado.
    let n = unsafe { vals_cargar(buf.as_mut_ptr(), TOPE as u32) };
    if n <= 0 {
        return None;
    }
    let n = (n as usize).min(TOPE);
    // Si lo guardado no fuese UTF-8 valido —solo puede pasar manipulandolo a
    // mano— se trata como si no hubiera nada.
    String::from_utf8(buf[..n].to_vec()).ok()
}

#[cfg(target_arch = "wasm32")]
fn escribir(texto: &str) {
    let bytes = texto.as_bytes();
    // SAFETY: puntero y longitud de un slice vivo durante la llamada.
    unsafe { vals_guardar(bytes.as_ptr(), bytes.len() as u32) };
}

// ---------------------------------------------------------------------------
// Nativo
// ---------------------------------------------------------------------------

/// Donde va el fichero.
///
/// Sin dependencias: se mira `APPDATA` en Windows y `XDG_DATA_HOME`/`HOME` en
/// lo demas. Si no hay ninguna, cae al directorio actual, que es feo pero
/// funciona y no pierde el progreso en silencio.
#[cfg(not(target_arch = "wasm32"))]
fn ruta() -> std::path::PathBuf {
    use std::path::PathBuf;

    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        });
    match base {
        Some(b) => b.join("vals").join("progreso.txt"),
        None => PathBuf::from("vals-progreso.txt"),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn leer() -> Option<String> {
    let texto = std::fs::read_to_string(ruta()).ok()?;
    Some(texto.chars().take(TOPE).collect())
}

#[cfg(not(target_arch = "wasm32"))]
fn escribir(texto: &str) {
    let ruta = ruta();
    if let Some(padre) = ruta.parent() {
        let _ = std::fs::create_dir_all(padre);
    }
    // Si no se puede escribir —disco lleno, permisos— se pierde el progreso,
    // pero el juego sigue. No hay nada util que hacer aqui.
    if let Err(e) = std::fs::write(&ruta, texto) {
        println!("[guardado] no se pudo escribir {}: {e}", ruta.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_guardado_se_vuelve_a_leer() {
        let mut g = Guardado::default();
        g.marcar("El Vals");
        g.marcar("El Tango");
        assert_eq!(Guardado::desde_texto(&g.a_texto()), g);
    }

    #[test]
    fn marcar_dos_veces_no_duplica() {
        let mut g = Guardado::default();
        g.marcar("El Vals");
        g.marcar("El Vals");
        assert_eq!(g.bailados.len(), 1);
        assert!(g.tiene("El Vals"));
        assert!(!g.tiene("El Tango"));
    }

    #[test]
    fn un_guardado_roto_no_revienta_y_empieza_de_cero() {
        // Perder el progreso es malo; no arrancar es peor.
        for basura in [
            "",
            "   ",
            "no soy un guardado",
            "VALS0;El Vals", // otra version
            "VALS1",         // cabecera sola: valido y vacio
            "VALS1;;;",      // separadores de mas
            ";El Vals",      // sin cabecera
        ] {
            let g = Guardado::desde_texto(basura);
            assert!(g.bailados.is_empty(), "{basura:?} deberia dar nada");
        }
    }

    #[test]
    fn el_nombre_no_puede_romper_el_formato() {
        // Ningun baile lleva punto y coma, pero si algun dia lo llevara no
        // puede partir el fichero en dos entradas.
        let mut g = Guardado::default();
        g.marcar("El Vals; y algo mas");
        let leido = Guardado::desde_texto(&g.a_texto());
        assert_eq!(leido.bailados.len(), 1);
    }

    #[test]
    fn las_fichas_las_compras_y_el_equipo_se_vuelven_a_leer() {
        let mut g = Guardado::default();
        g.marcar("El Vals");
        g.marcar_ficha("El paseo de Viena", 2);
        g.marcar_ficha("El paseo de Viena", 2);
        g.compras.push("Abanico".into());
        g.equipo.tiro = Tiro::Abanico;
        g.equipo.amuleto = Amuleto::Guante;
        let leido = Guardado::desde_texto(&g.a_texto());
        assert_eq!(leido, g);
        assert_eq!(leido.fichas.len(), 1, "una ficha es una sola vez");
        assert!(leido.tiene_ficha("El paseo de Viena", 2));
        assert!(!leido.tiene_ficha("El paseo de Viena", 0));
        assert!(leido.compro("Abanico"));
        assert!(!leido.tiene("ficha:El paseo de Viena:2"), "no es un baile");
    }

    #[test]
    fn un_guardado_de_antes_de_las_fichas_carga_sin_nada() {
        // Tal cual lo escribia la version anterior.
        let g = Guardado::desde_texto("VALS1;El Vals;El paseo de Viena");
        assert!(g.tiene("El Vals") && g.tiene("El paseo de Viena"));
        assert!(g.fichas.is_empty() && g.compras.is_empty());
        assert_eq!(g.equipo, Equipo::default());
        // Y sin fichas ni equipo se escribe igual que entonces.
        assert_eq!(g.a_texto(), "VALS1;El Vals;El paseo de Viena");
    }

    #[test]
    fn el_prologo_visto_se_guarda_y_lo_de_antes_no_lo_ha_visto() {
        let viejo = Guardado::desde_texto("VALS1;El Vals");
        assert!(!viejo.prologo_visto, "un guardado de antes tiene que verlo");
        let mut g = viejo.clone();
        g.prologo_visto = true;
        let leido = Guardado::desde_texto(&g.a_texto());
        assert!(leido.prologo_visto);
        assert!(!leido.tiene(PROLOGO), "no es un baile");
        assert_eq!(leido.bailados, ["El Vals"]);
    }

    #[test]
    fn el_final_visto_se_guarda_y_lo_de_antes_no_lo_ha_visto() {
        let viejo = Guardado::desde_texto("VALS1;El Vals;visto:prologo");
        assert!(!viejo.final_visto, "un guardado de antes no lo ha visto");
        let mut g = viejo.clone();
        g.final_visto = true;
        let texto = g.a_texto();
        assert!(texto.ends_with(";visto:prologo;visto:final"), "{texto}");
        let leido = Guardado::desde_texto(&texto);
        assert_eq!(leido, g);
        assert!(!leido.tiene(FINAL), "no es un baile");
    }

    #[test]
    fn las_marcas_se_vuelven_a_leer_y_lo_viejo_carga_sin_ninguna() {
        let mut g = Guardado::default();
        g.marcar("El Vals");
        let mut i = g.marcas.empezar("El Vals");
        i.apuntar(
            &mut g.marcas,
            &vals_core::Events {
                player_died: true,
                ..Default::default()
            },
            1,
        );
        i.cerrar_baile(&mut g.marcas, vals_core::Dificultad::Normal);
        g.marcas.empezar("El paseo de Viena").cerrar_paseo(
            &mut g.marcas,
            (1, 4),
            vals_core::Dificultad::Normal,
        );
        let leido = Guardado::desde_texto(&g.a_texto());
        assert_eq!(leido, g);
        assert!(leido.marcas.nota("El Vals").is_some());
        assert!(!leido.tiene("marca:El Vals"), "no es un baile");
        assert_eq!(leido.marcas.jugado, 1);

        // Un guardado de antes del libro: todo lo demas igual, y el libro en
        // blanco.
        let viejo = Guardado::desde_texto("VALS1;El Vals;ficha:El paseo de Viena:2;tiro:Abanico");
        assert!(viejo.tiene("El Vals") && viejo.tiene_ficha("El paseo de Viena", 1));
        assert_eq!(viejo.marcas, crate::libro::Marcas::default());
    }

    #[test]
    fn el_mejor_tiempo_de_toda_la_noche_se_guarda_y_lo_de_antes_no_lo_tiene() {
        use vals_core::nota::NOCHE;
        let viejo = Guardado::desde_texto("VALS1;El Vals;marca:El Vals|i2|t6000|nB");
        assert!(!viejo.marcas.por_nombre.contains_key(NOCHE));
        let mut g = viejo.clone();
        let mut i = g.marcas.empezar(NOCHE);
        i.marcador.ticks = 25_000;
        i.cerrar_baile(&mut g.marcas, vals_core::Dificultad::Normal);
        let texto = g.a_texto();
        assert!(
            texto.contains(";marca:Toda la noche|i1|t25000|n"),
            "{texto}"
        );
        let leido = Guardado::desde_texto(&texto);
        assert_eq!(leido, g);
        assert_eq!(leido.marcas.por_nombre[NOCHE].mejor, Some(25_000));
        assert!(!leido.tiene("marca:Toda la noche"), "no es un baile");
        // Lo de antes sigue igual.
        assert_eq!(
            leido.marcas.por_nombre["El Vals"],
            viejo.marcas.por_nombre["El Vals"]
        );
    }

    #[test]
    fn las_fichas_de_antes_pasan_a_la_lista_de_tres() {
        // Las de cuando habia cuatro, cinco y seis por paseo: las que siguen
        // cambian de sitio y las quitadas se van.
        let viejo = Guardado::desde_texto(
            "VALS1;ficha:El paseo de Viena:1;ficha:El paseo de Viena:3;             ficha:El paseo de Montmartre:3;ficha:El paseo del arrabal:0",
        );
        assert_eq!(
            viejo.fichas,
            ["El paseo de Viena:2", "El paseo de Montmartre:1"]
        );
        // Y lo ya renumerado no se vuelve a renumerar.
        let leido = Guardado::desde_texto(&viejo.a_texto());
        assert_eq!(leido, viejo);
    }

    #[test]
    fn las_opciones_viajan_con_el_progreso() {
        let mut g = Guardado::default();
        g.marcar("El Vals");
        g.opciones.musica = 4;
        g.opciones.hervor = false;
        let leido = Guardado::desde_texto(&g.a_texto());
        assert_eq!(leido, g);
        assert!(!leido.tiene("opcion:musica=4"), "no es un baile");
        // Un guardado de antes de las opciones carga con las de serie, y sin
        // tocarlas se escribe igual que entonces.
        let viejo = Guardado::desde_texto("VALS1;El Vals;tiro:Abanico");
        assert_eq!(viejo.opciones, Opciones::default());
        assert_eq!(viejo.a_texto(), "VALS1;El Vals;tiro:Abanico");
    }

    #[test]
    fn el_idioma_se_guarda_y_lo_de_antes_es_espanol() {
        use crate::idioma::Idioma;
        // Un guardado de antes del idioma, en espanol, que es en lo que se
        // jugaba; y el espanol, de serie, no se escribe.
        let viejo = Guardado::desde_texto("VALS1;El Vals");
        assert_eq!(viejo.opciones.idioma, Idioma::Es);
        assert_eq!(viejo.a_texto(), "VALS1;El Vals");
        let mut g = viejo;
        g.opciones.idioma = Idioma::En;
        let texto = g.a_texto();
        assert_eq!(texto, "VALS1;El Vals;opcion:idioma=en");
        assert_eq!(Guardado::desde_texto(&texto), g);
    }

    #[test]
    fn la_dificultad_se_guarda_y_lo_de_antes_es_normal() {
        use vals_core::Dificultad;
        let viejo = Guardado::desde_texto("VALS1;El Vals");
        assert_eq!(viejo.opciones.dificultad, Dificultad::Normal);
        let mut g = viejo;
        g.opciones.dificultad = Dificultad::Sencillo;
        let texto = g.a_texto();
        assert_eq!(texto, "VALS1;El Vals;opcion:dificultad=sencillo");
        assert_eq!(Guardado::desde_texto(&texto), g);
    }

    #[test]
    fn el_sencillo_se_ofrece_a_las_tres_a_las_diez_y_nunca_mas() {
        let mut o = Oferta::default();
        let caidas = |o: &mut Oferta| (1..=50).find(|_| o.caer());
        assert_eq!(caidas(&mut o), Some(3));
        o.no();
        assert_eq!(caidas(&mut o), Some(10));
        o.no();
        assert_eq!(caidas(&mut o), None, "al segundo no, se acabo");

        // Llegar a la puerta vuelve a contar desde cero, sin olvidar los noes.
        let mut o = Oferta::default();
        assert!(!o.caer() && !o.caer());
        o.llegar();
        assert!(!o.caer() && !o.caer() && o.caer());
    }

    #[test]
    fn la_oferta_se_guarda_y_lo_de_antes_empieza_de_cero() {
        let viejo = Guardado::desde_texto("VALS1;El Vals");
        assert_eq!(viejo.oferta, Oferta::default());
        assert_eq!(viejo.a_texto(), "VALS1;El Vals", "sin caidas no se escribe");
        let mut g = viejo;
        g.oferta.no();
        g.oferta.caer();
        assert_eq!(g.a_texto(), "VALS1;El Vals;oferta:1,1");
        assert_eq!(Guardado::desde_texto(&g.a_texto()), g);
        // Tocada a mano no revienta.
        for t in ["oferta:", "oferta:x,y", "oferta:9,999999"] {
            let _ = Guardado::desde_texto(&format!("VALS1;{t}")).oferta.caer();
        }
    }

    #[test]
    fn un_equipo_que_no_existe_cae_en_el_de_serie() {
        let g = Guardado::desde_texto("VALS1;tiro:Trabuco;amuleto:Herradura");
        assert_eq!(g.equipo, Equipo::default());
        assert!(g.bailados.is_empty());
    }

    #[test]
    fn se_guarda_por_nombre_y_no_por_sitio() {
        // Es lo que hace que anadir un baile nuevo no corrompa lo ya hecho: con
        // indices, meter uno en medio te cambiaria cual tienes sacado.
        let texto = {
            let mut g = Guardado::default();
            g.marcar("El Tango");
            g.a_texto()
        };
        assert!(texto.contains("El Tango"));
        assert!(Guardado::desde_texto(&texto).tiene("El Tango"));
    }
}
