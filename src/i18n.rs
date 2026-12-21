use axum::http::{header, HeaderMap};
use serde::Serialize;

use crate::phone::PhoneError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    It,
    En,
}

#[derive(Serialize)]
pub struct AdminStrings {
    pub title: &'static str,
    pub heading: &'static str,
    pub subtitle: &'static str,
    pub http_warning: &'static str,
    pub contacts_heading: &'static str,
    pub pick_contacts: &'static str,
    pub add_manually: &'static str,
    pub name_label: &'static str,
    pub name_placeholder: &'static str,
    pub phone_label: &'static str,
    pub add_contact_btn: &'static str,
    pub empty_contacts: &'static str,
    pub tickets_heading: &'static str,
    pub stat_contacts: &'static str,
    pub stat_enabled: &'static str,
    pub stat_tickets: &'static str,
    pub stat_sent: &'static str,
    pub stat_scraped: &'static str,
    pub stat_winner_scraped: &'static str,
    pub yes: &'static str,
    pub no: &'static str,
    pub generate: &'static str,
    pub regenerate: &'static str,
    pub reveal_winner: &'static str,
    pub hide_winner: &'static str,
    pub badge_none: &'static str,
    pub badge_ready: &'static str,
    pub badge_sent: &'static str,
    pub badge_scraped: &'static str,
    pub send: &'static str,
    pub resend: &'static str,
    pub send_next: &'static str,
    pub all_sent: &'static str,
    pub filter_unsent: &'static str,
    pub enable: &'static str,
    pub disable: &'static str,
    pub enable_all: &'static str,
    pub disable_all: &'static str,
    pub long_press_hint: &'static str,
    pub toggle_error: &'static str,
    pub network_toggle_error: &'static str,
    pub wa_message: &'static str,
    pub confirm_delete_with_ticket: &'static str,
    pub confirm_delete: &'static str,
    pub confirm_regenerate: &'static str,
    pub no_picked_phones: &'static str,
    pub picker_error: &'static str,
    pub save_error: &'static str,
    pub added_count: &'static str,
    pub skipped_duplicates: &'static str,
    pub errors_prefix: &'static str,
    pub no_changes: &'static str,
    pub network_save_error: &'static str,
    pub delete_error: &'static str,
    pub network_delete_error: &'static str,
    pub load_error: &'static str,
    pub network_load_error: &'static str,
    pub generate_error: &'static str,
    pub generated_ok: &'static str,
    pub network_generate_error: &'static str,
    pub no_winner_found: &'static str,
    pub winner_prefix: &'static str,
    pub winner_not_sent: &'static str,
    pub network_winner_error: &'static str,
}

#[derive(Serialize)]
pub struct TicketStrings {
    pub scratch_prompt: &'static str,
    pub hint_revealed: &'static str,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::It => "it",
            Lang::En => "en",
        }
    }

    pub fn admin_strings(self) -> AdminStrings {
        match self {
            Lang::It => AdminStrings {
                title: "Ticket — Admin",
                heading: "Ticket — Admin",
                subtitle: "Gestisci i contatti, genera i ticket (1 vincente) e invia i link via WhatsApp.",
                http_warning: "Attenzione: connessione HTTP non cifrata. Per la rubrica e la sicurezza delle credenziali, accedi tramite HTTPS.",
                contacts_heading: "1. Contatti",
                pick_contacts: "Seleziona dalla rubrica",
                add_manually: "Aggiungi manualmente",
                name_label: "Nome",
                name_placeholder: "Mario Rossi",
                phone_label: "Numero di telefono",
                add_contact_btn: "Aggiungi contatto",
                empty_contacts: "Nessun contatto presente. Aggiungi i contatti sopra per iniziare.",
                tickets_heading: "2. Generazione Ticket",
                stat_contacts: "Contatti",
                stat_enabled: "Abilitati",
                stat_tickets: "Ticket",
                stat_sent: "Inviati",
                stat_scraped: "Grattati",
                stat_winner_scraped: "Vincente grattato",
                yes: "Sì",
                no: "No",
                generate: "Genera Ticket",
                regenerate: "Rigenera Ticket",
                reveal_winner: "Mostra vincitore",
                hide_winner: "Nascondi vincitore",
                badge_none: "Nessun ticket",
                badge_ready: "Pronto",
                badge_sent: "Inviato",
                badge_scraped: "Grattato",
                send: "Invia",
                resend: "Reinvia",
                send_next: "Invia al prossimo: {name} ({remaining} rimasti)",
                all_sent: "Tutti i ticket sono stati inviati.",
                filter_unsent: "Solo da inviare",
                enable: "Abilita",
                disable: "Disabilita",
                enable_all: "Abilita tutti",
                disable_all: "Disabilita tutti",
                long_press_hint: "Tieni premuto un contatto per eliminarlo.",
                toggle_error: "Errore durante l'aggiornamento dello stato del contatto.",
                network_toggle_error: "Errore di rete durante l'aggiornamento dei contatti.",
                wa_message: "Ecco il tuo ticket! Gratta per scoprire se hai vinto: {url}",
                confirm_delete_with_ticket: "Eliminare {name}? Verrà rimosso anche il ticket assegnato.",
                confirm_delete: "Eliminare {name}?",
                confirm_regenerate: "Esistono già dei ticket. Rigenerando verranno sostituiti tutti i ticket e i link già inviati non saranno più validi. Continuare?",
                no_picked_phones: "Nessun contatto con numero di telefono selezionato.",
                picker_error: "Selettore contatti non riuscito. Puoi aggiungere i contatti manualmente qui sotto.",
                save_error: "Errore durante il salvataggio dei contatti.",
                added_count: "Aggiunti {n} contatti.",
                skipped_duplicates: "Ignorati {n} duplicati.",
                errors_prefix: "Errori: ",
                no_changes: "Nessuna modifica effettuata.",
                network_save_error: "Errore di rete durante il salvataggio dei contatti.",
                delete_error: "Errore durante l'eliminazione del contatto.",
                network_delete_error: "Errore di rete durante l'eliminazione del contatto.",
                load_error: "Errore durante il caricamento dello stato dal server.",
                network_load_error: "Errore di rete durante il caricamento dello stato.",
                generate_error: "Errore durante la generazione dei ticket.",
                generated_ok: "Generati {n} ticket (1 ticket vincente assegnato casualmente).",
                network_generate_error: "Errore di rete durante la generazione dei ticket.",
                no_winner_found: "Nessun ticket vincente trovato.",
                winner_prefix: "Titolare del ticket vincente: ",
                winner_not_sent: "Non ancora inviato",
                network_winner_error: "Errore di rete durante il caricamento del vincitore.",
            },
            Lang::En => AdminStrings {
                title: "Ticket — Admin",
                heading: "Ticket — Admin",
                subtitle: "Manage contacts, generate tickets (1 winner), and send links via WhatsApp.",
                http_warning: "Warning: unencrypted HTTP connection. Use HTTPS for the Contact Picker API and credential safety.",
                contacts_heading: "1. Contacts",
                pick_contacts: "Pick from Contacts",
                add_manually: "Add manually",
                name_label: "Name",
                name_placeholder: "Alice Smith",
                phone_label: "Phone number",
                add_contact_btn: "Add Contact",
                empty_contacts: "No contacts yet. Add contacts above to get started.",
                tickets_heading: "2. Ticket Generation",
                stat_contacts: "Contacts",
                stat_enabled: "Enabled",
                stat_tickets: "Tickets",
                stat_sent: "Sent",
                stat_scraped: "Scraped",
                stat_winner_scraped: "Winner Scraped",
                yes: "Yes",
                no: "No",
                generate: "Generate Tickets",
                regenerate: "Regenerate Tickets",
                reveal_winner: "Reveal Winner",
                hide_winner: "Hide Winner",
                badge_none: "No ticket",
                badge_ready: "Ready",
                badge_sent: "Sent",
                badge_scraped: "Scraped",
                send: "Send",
                resend: "Resend",
                send_next: "Send next: {name} ({remaining} left)",
                all_sent: "All tickets have been sent.",
                filter_unsent: "Unsent only",
                enable: "Enable",
                disable: "Disable",
                enable_all: "Enable all",
                disable_all: "Disable all",
                long_press_hint: "Long-press a contact to delete it.",
                toggle_error: "Failed to update contact state.",
                network_toggle_error: "Network error while updating contacts.",
                wa_message: "Here is your ticket! Scratch to see if you won: {url}",
                confirm_delete_with_ticket: "Delete {name}? Their assigned ticket will also be removed.",
                confirm_delete: "Delete {name}?",
                confirm_regenerate: "Tickets already exist. Regenerating will replace all tickets and invalidate previously sent links. Continue?",
                no_picked_phones: "No contacts with a phone number were selected.",
                picker_error: "Contact picker failed. You can add contacts manually below.",
                save_error: "Failed to save contacts.",
                added_count: "Added {n} contact(s).",
                skipped_duplicates: "Skipped {n} duplicate(s).",
                errors_prefix: "Errors: ",
                no_changes: "No changes made.",
                network_save_error: "Network error while saving contacts.",
                delete_error: "Failed to delete contact.",
                network_delete_error: "Network error while deleting contact.",
                load_error: "Failed to load server state.",
                network_load_error: "Network error while loading state.",
                generate_error: "Failed to generate tickets.",
                generated_ok: "Generated {n} ticket(s) (1 winning ticket assigned randomly).",
                network_generate_error: "Network error while generating tickets.",
                no_winner_found: "No winning ticket found.",
                winner_prefix: "Winning ticket holder: ",
                winner_not_sent: "Not sent yet",
                network_winner_error: "Network error while loading winner.",
            },
        }
    }

    pub fn admin_strings_json(self) -> String {
        to_inline_json(&self.admin_strings())
    }

    pub fn ticket_strings(self) -> TicketStrings {
        match self {
            Lang::It => TicketStrings {
                scratch_prompt: "GRATTA QUI",
                hint_revealed: "Ticket svelato!",
            },
            Lang::En => TicketStrings {
                scratch_prompt: "SCRATCH HERE",
                hint_revealed: "Ticket revealed!",
            },
        }
    }

    pub fn ticket_strings_json(self) -> String {
        to_inline_json(&self.ticket_strings())
    }

    pub fn outcome_copy(self, is_winner: bool) -> (&'static str, &'static str, &'static str) {
        match (self, is_winner) {
            (Lang::It, true) => ("win", "HAI VINTO!", "Ticket vincente"),
            (Lang::It, false) => ("lose", "HAI PERSO", "Ritenta la prossima volta"),
            (Lang::En, true) => ("win", "YOU WIN!", "Winning ticket"),
            (Lang::En, false) => ("lose", "YOU LOSE", "Better luck next time"),
        }
    }

    pub fn ticket_hint(self, is_scraped: bool) -> &'static str {
        match (self, is_scraped) {
            (Lang::It, true) => "Già grattato!",
            (Lang::It, false) => "Gratta il riquadro grigio per scoprire il tuo ticket.",
            (Lang::En, true) => "Already scratched!",
            (Lang::En, false) => "Scratch the gray square to reveal your ticket.",
        }
    }

    pub fn not_found_html(self) -> String {
        let (title, body) = match self {
            Lang::It => (
                "Ticket non trovato",
                "Questo link potrebbe non essere valido o essere stato sostituito da una nuova estrazione.",
            ),
            Lang::En => (
                "Ticket not found",
                "This link may be invalid or replaced by a new draw.",
            ),
        };
        let code = self.code();
        format!(
            r#"<!DOCTYPE html>
<html lang="{code}">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title}</title>
  <style>
    body {{ margin: 0; min-height: 100vh; display: grid; place-items: center; background: #0f172a; color: #e2e8f0; font-family: system-ui, sans-serif; text-align: center; padding: 1.5rem; }}
    h1 {{ margin: 0 0 0.5rem; font-size: 1.5rem; }}
    p {{ margin: 0; color: #94a3b8; }}
  </style>
</head>
<body>
  <div>
    <h1>{title}</h1>
    <p>{body}</p>
  </div>
</body>
</html>"#
        )
    }

    pub fn unauthorized(self) -> &'static str {
        match self {
            Lang::It => "Non autorizzato",
            Lang::En => "Unauthorized",
        }
    }

    pub fn origin_forbidden(self) -> &'static str {
        match self {
            Lang::It => "Origine non consentita",
            Lang::En => "Origin not allowed",
        }
    }

    pub fn contact_not_found(self) -> &'static str {
        match self {
            Lang::It => "Contatto non trovato",
            Lang::En => "Contact not found",
        }
    }

    pub fn ticket_not_found(self) -> &'static str {
        match self {
            Lang::It => "Ticket non trovato",
            Lang::En => "Ticket not found",
        }
    }

    pub fn no_winner(self) -> &'static str {
        match self {
            Lang::It => "Nessun ticket vincente presente",
            Lang::En => "No winning ticket exists",
        }
    }

    pub fn internal_error(self) -> &'static str {
        match self {
            Lang::It => "Errore interno del server",
            Lang::En => "Internal server error",
        }
    }

    pub fn no_contacts(self) -> &'static str {
        match self {
            Lang::It => "impossibile generare ticket senza contatti abilitati",
            Lang::En => "cannot generate tickets with zero enabled contacts",
        }
    }

    pub fn empty_name(self, raw_phone: &str) -> String {
        match self {
            Lang::It => format!("Contatto ignorato: nome vuoto ({raw_phone})"),
            Lang::En => format!("Skipped contact with empty name ({raw_phone})"),
        }
    }

    pub fn phone_error(self, err: PhoneError) -> &'static str {
        match (self, err) {
            (Lang::It, PhoneError::Empty) => "numero di telefono vuoto",
            (Lang::It, PhoneError::NoDigits) => "il numero di telefono non contiene cifre",
            (Lang::It, PhoneError::InvalidLength) => {
                "il numero di telefono deve avere tra 6 e 15 cifre"
            }
            (Lang::En, PhoneError::Empty) => "phone number is empty",
            (Lang::En, PhoneError::NoDigits) => "phone number contains no digits",
            (Lang::En, PhoneError::InvalidLength) => "phone number must have between 6 and 15 digits",
        }
    }
}

fn to_inline_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value)
        .expect("static i18n strings serialize cleanly")
        .replace("</", "<\\/")
}

pub fn resolve_lang(headers: &HeaderMap) -> Lang {
    let Some(raw) = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok())
    else {
        return Lang::It;
    };

    let mut best: Option<(Lang, f32)> = None;

    for part in raw.split(',') {
        let mut segments = part.split(';');
        let Some(tag) = segments.next().map(str::trim) else {
            continue;
        };
        let primary = tag.split('-').next().unwrap_or("");
        let lang = if primary.eq_ignore_ascii_case("it") {
            Lang::It
        } else if primary.eq_ignore_ascii_case("en") {
            Lang::En
        } else {
            continue;
        };

        let mut q = 1.0_f32;
        let mut valid = true;
        for param in segments {
            if let Some((k, v)) = param.split_once('=') {
                if k.trim().eq_ignore_ascii_case("q") {
                    match v.trim().parse::<f32>() {
                        Ok(parsed) if (0.0..=1.0).contains(&parsed) => q = parsed,
                        _ => valid = false,
                    }
                    break;
                }
            }
        }

        if !valid || q == 0.0 {
            continue;
        }

        if best.is_none_or(|(_, best_q)| q > best_q) {
            best = Some((lang, q));
        }
    }

    best.map(|(lang, _)| lang).unwrap_or(Lang::It)
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers_with(accept_language: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::ACCEPT_LANGUAGE,
            HeaderValue::from_str(accept_language).unwrap(),
        );
        headers
    }

    #[test]
    fn resolves_accept_language_with_italian_fallback() {
        assert_eq!(resolve_lang(&HeaderMap::new()), Lang::It);
        assert_eq!(resolve_lang(&headers_with("en-US,en;q=0.9")), Lang::En);
        assert_eq!(
            resolve_lang(&headers_with("it-IT,it;q=0.9,en;q=0.8")),
            Lang::It
        );
        assert_eq!(
            resolve_lang(&headers_with("fr-FR,fr;q=0.9,en;q=0.8")),
            Lang::En
        );
        assert_eq!(resolve_lang(&headers_with("fr-FR,de;q=0.9")), Lang::It);
        assert_eq!(resolve_lang(&headers_with("it;q=0.5, en;q=0.9")), Lang::En);
        assert_eq!(resolve_lang(&headers_with("en;q=0, it;q=0.2")), Lang::It);
        assert_eq!(resolve_lang(&headers_with("en, it")), Lang::En);
        assert_eq!(resolve_lang(&headers_with("en;q=bad, it;q=0.1")), Lang::It);
    }

    #[test]
    fn serializes_valid_json_without_golden_ticket() {
        for lang in [Lang::It, Lang::En] {
            let admin_json = lang.admin_strings_json();
            let _: serde_json::Value = serde_json::from_str(&admin_json).unwrap();
            assert!(!admin_json.to_lowercase().contains("golden ticket"));

            let ticket_json = lang.ticket_strings_json();
            let _: serde_json::Value = serde_json::from_str(&ticket_json).unwrap();
            assert!(!ticket_json.to_lowercase().contains("golden ticket"));
        }
    }
}
