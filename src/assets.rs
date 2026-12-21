const FOTO1: &[u8] = include_bytes!("assets/ticket/foto1.jpg");
const FOTO2: &[u8] = include_bytes!("assets/ticket/foto2.jpg");
const LOGO: &[u8] = include_bytes!("assets/ticket/logo.png");
const UNICORNO: &[u8] = include_bytes!("assets/ticket/unicorno.svg");
const GATTINO_ARANCIONE: &[u8] = include_bytes!("assets/ticket/gattino-arancione.svg");
const GATTINO_GRIGIO: &[u8] = include_bytes!("assets/ticket/gattino-grigio.svg");
const ARCOBALENO: &[u8] = include_bytes!("assets/ticket/arcobaleno.svg");
const STELLA: &[u8] = include_bytes!("assets/ticket/stella.svg");
const TRISTE_BRONCIO: &[u8] = include_bytes!("assets/ticket/triste-broncio.svg");
const TRISTE_PIANTO: &[u8] = include_bytes!("assets/ticket/triste-pianto.svg");
const TRISTE_SUDORE: &[u8] = include_bytes!("assets/ticket/triste-sudore.svg");

pub fn get_ticket_asset(name: &str) -> Option<(&'static str, &'static [u8])> {
    match name {
        "foto1.jpg" => Some(("image/jpeg", FOTO1)),
        "foto2.jpg" => Some(("image/jpeg", FOTO2)),
        "logo.png" => Some(("image/png", LOGO)),
        "unicorno.svg" => Some(("image/svg+xml", UNICORNO)),
        "gattino-arancione.svg" => Some(("image/svg+xml", GATTINO_ARANCIONE)),
        "gattino-grigio.svg" => Some(("image/svg+xml", GATTINO_GRIGIO)),
        "arcobaleno.svg" => Some(("image/svg+xml", ARCOBALENO)),
        "stella.svg" => Some(("image/svg+xml", STELLA)),
        "triste-broncio.svg" => Some(("image/svg+xml", TRISTE_BRONCIO)),
        "triste-pianto.svg" => Some(("image/svg+xml", TRISTE_PIANTO)),
        "triste-sudore.svg" => Some(("image/svg+xml", TRISTE_SUDORE)),
        _ => None,
    }
}
