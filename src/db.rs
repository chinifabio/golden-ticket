use std::fmt;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use turso::{Builder, Connection, Database, Row, Value};

use crate::i18n::Lang;
use crate::phone;
use crate::token;

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS contacts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    phone TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS tickets (
    id TEXT PRIMARY KEY,
    contact_id INTEGER NOT NULL UNIQUE,
    is_winner INTEGER NOT NULL CHECK (is_winner IN (0, 1)),
    sent_at INTEGER,
    scraped_at INTEGER,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (contact_id) REFERENCES contacts(id) ON DELETE CASCADE
);
"#;

#[derive(Clone)]
pub struct Db {
    inner: Arc<Database>,
}

#[derive(Debug)]
pub enum DbError {
    Turso(turso::Error),
    Random(getrandom::Error),
    NoContacts,
    UnexpectedRow(String),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Turso(e) => write!(f, "database error: {e}"),
            DbError::Random(e) => write!(f, "random generator error: {e}"),
            DbError::NoContacts => write!(f, "impossibile generare ticket senza contatti"),
            DbError::UnexpectedRow(msg) => write!(f, "unexpected database value: {msg}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<turso::Error> for DbError {
    fn from(err: turso::Error) -> Self {
        DbError::Turso(err)
    }
}

impl From<getrandom::Error> for DbError {
    fn from(err: getrandom::Error) -> Self {
        DbError::Random(err)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ContactWithTicket {
    pub id: i64,
    pub name: String,
    pub phone: String,
    pub ticket_id: Option<String>,
    pub sent_at: Option<i64>,
    pub scraped_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TicketSummary {
    pub total_contacts: usize,
    pub total_tickets: usize,
    pub sent_count: usize,
    pub scraped_count: usize,
    pub winner_scraped: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminState {
    pub contacts: Vec<ContactWithTicket>,
    pub summary: TicketSummary,
}

#[derive(Debug, Clone, Serialize)]
pub struct AddContactsResult {
    pub added_count: usize,
    pub skipped_duplicates: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WinnerInfo {
    pub contact_id: i64,
    pub name: String,
    pub phone: String,
    pub ticket_id: String,
    pub sent_at: Option<i64>,
    pub scraped_at: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct PublicTicket {
    pub id: String,
    pub is_winner: bool,
    pub scraped_at: Option<i64>,
}

impl Db {
    pub async fn open(path: &str) -> Result<Self, DbError> {
        let db = Builder::new_local(path).build().await?;
        let conn = db.connect()?;
        let _ = conn.busy_timeout(Duration::from_secs(5));
        conn.execute_batch(SCHEMA_SQL).await?;
        Ok(Self {
            inner: Arc::new(db),
        })
    }

    fn connect(&self) -> Result<Connection, DbError> {
        let conn = self.inner.connect()?;
        let _ = conn.busy_timeout(Duration::from_secs(5));
        Ok(conn)
    }

    pub async fn list_admin_state(&self) -> Result<AdminState, DbError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT c.id, c.name, c.phone, t.id, t.sent_at, t.scraped_at, t.is_winner \
                 FROM contacts c \
                 LEFT JOIN tickets t ON t.contact_id = c.id \
                 ORDER BY c.id ASC",
            )
            .await?;
        let mut rows = stmt.query(()).await?;

        let mut contacts = Vec::new();
        let mut total_tickets = 0usize;
        let mut sent_count = 0usize;
        let mut scraped_count = 0usize;
        let mut winner_scraped = false;

        while let Some(row) = rows.next().await? {
            let id = col_i64(&row, 0)?;
            let name = col_string(&row, 1)?;
            let phone = col_string(&row, 2)?;
            let ticket_id = col_opt_string(&row, 3)?;
            let sent_at = col_opt_i64(&row, 4)?;
            let scraped_at = col_opt_i64(&row, 5)?;
            let is_winner = col_opt_i64(&row, 6)?.unwrap_or(0) == 1;

            if ticket_id.is_some() {
                total_tickets += 1;
            }
            if sent_at.is_some() {
                sent_count += 1;
            }
            if scraped_at.is_some() {
                scraped_count += 1;
                if is_winner {
                    winner_scraped = true;
                }
            }

            contacts.push(ContactWithTicket {
                id,
                name,
                phone,
                ticket_id,
                sent_at,
                scraped_at,
            });
        }

        let summary = TicketSummary {
            total_contacts: contacts.len(),
            total_tickets,
            sent_count,
            scraped_count,
            winner_scraped,
        };

        Ok(AdminState { contacts, summary })
    }

    pub async fn add_contacts(
        &self,
        items: Vec<(String, String)>,
        default_country_code: Option<&str>,
        lang: Lang,
    ) -> Result<AddContactsResult, DbError> {
        let mut conn = self.connect()?;
        let tx = conn.transaction().await?;
        let now = now_unix();

        let mut added_count = 0usize;
        let mut skipped_duplicates = 0usize;
        let mut errors = Vec::new();

        for (raw_name, raw_phone) in items {
            let name = raw_name.trim().to_string();
            if name.is_empty() {
                errors.push(lang.empty_name(&raw_phone));
                continue;
            }

            let normalized_phone = match phone::normalize_phone(&raw_phone, default_country_code) {
                Ok(p) => p,
                Err(err) => {
                    errors.push(format!("{name}: {} ({raw_phone})", lang.phone_error(err)));
                    continue;
                }
            };

            let mut stmt = tx
                .prepare(
                    "INSERT OR IGNORE INTO contacts (name, phone, created_at) VALUES (?1, ?2, ?3)",
                )
                .await?;
            let changed = stmt.execute((name, normalized_phone, now)).await?;
            if changed == 0 {
                skipped_duplicates += 1;
            } else {
                added_count += 1;
            }
        }

        tx.commit().await?;

        Ok(AddContactsResult {
            added_count,
            skipped_duplicates,
            errors,
        })
    }

    pub async fn delete_contact(&self, contact_id: i64) -> Result<bool, DbError> {
        let mut conn = self.connect()?;
        let tx = conn.transaction().await?;

        let mut del_tickets = tx
            .prepare("DELETE FROM tickets WHERE contact_id = ?1")
            .await?;
        del_tickets.execute([contact_id]).await?;

        let mut del_contact = tx.prepare("DELETE FROM contacts WHERE id = ?1").await?;
        let deleted = del_contact.execute([contact_id]).await?;

        tx.commit().await?;
        Ok(deleted > 0)
    }

    pub async fn generate_tickets(&self) -> Result<usize, DbError> {
        let mut conn = self.connect()?;
        let tx = conn.transaction().await?;

        let mut contact_ids = Vec::new();
        {
            let mut stmt = tx.prepare("SELECT id FROM contacts ORDER BY id ASC").await?;
            let mut rows = stmt.query(()).await?;
            while let Some(row) = rows.next().await? {
                contact_ids.push(col_i64(&row, 0)?);
            }
        }

        if contact_ids.is_empty() {
            tx.rollback().await?;
            return Err(DbError::NoContacts);
        }

        {
            let mut del_stmt = tx.prepare("DELETE FROM tickets").await?;
            del_stmt.execute(()).await?;
        }

        let count = contact_ids.len();
        let mut outcomes = vec![false; count];
        outcomes[0] = true;
        fastrand::shuffle(&mut outcomes);

        let now = now_unix();
        for (contact_id, is_winner) in contact_ids.into_iter().zip(outcomes) {
            let ticket_id = token::generate_ticket_id()?;
            let winner_flag = if is_winner { 1i64 } else { 0i64 };
            let mut ins_stmt = tx
                .prepare(
                    "INSERT INTO tickets (id, contact_id, is_winner, created_at) \
                     VALUES (?1, ?2, ?3, ?4)",
                )
                .await?;
            ins_stmt
                .execute((ticket_id, contact_id, winner_flag, now))
                .await?;
        }

        tx.commit().await?;
        Ok(count)
    }

    pub async fn mark_ticket_sent(&self, ticket_id: &str) -> Result<bool, DbError> {
        let conn = self.connect()?;
        let now = now_unix();
        let changed = conn
            .execute(
                "UPDATE tickets SET sent_at = COALESCE(sent_at, ?1) WHERE id = ?2",
                (now, ticket_id.to_string()),
            )
            .await?;
        Ok(changed > 0)
    }

    pub async fn get_winner(&self) -> Result<Option<WinnerInfo>, DbError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT c.id, c.name, c.phone, t.id, t.sent_at, t.scraped_at \
                 FROM tickets t \
                 JOIN contacts c ON c.id = t.contact_id \
                 WHERE t.is_winner = 1 \
                 LIMIT 1",
            )
            .await?;
        let mut rows = stmt.query(()).await?;
        let Some(row) = rows.next().await? else {
            return Ok(None);
        };

        Ok(Some(WinnerInfo {
            contact_id: col_i64(&row, 0)?,
            name: col_string(&row, 1)?,
            phone: col_string(&row, 2)?,
            ticket_id: col_string(&row, 3)?,
            sent_at: col_opt_i64(&row, 4)?,
            scraped_at: col_opt_i64(&row, 5)?,
        }))
    }

    pub async fn get_ticket_public(&self, ticket_id: &str) -> Result<Option<PublicTicket>, DbError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT id, is_winner, scraped_at FROM tickets WHERE id = ?1")
            .await?;
        let mut rows = stmt.query([ticket_id.to_string()]).await?;
        let Some(row) = rows.next().await? else {
            return Ok(None);
        };

        Ok(Some(PublicTicket {
            id: col_string(&row, 0)?,
            is_winner: col_i64(&row, 1)? == 1,
            scraped_at: col_opt_i64(&row, 2)?,
        }))
    }

    pub async fn mark_ticket_scraped(&self, ticket_id: &str) -> Result<bool, DbError> {
        let conn = self.connect()?;
        let now = now_unix();
        let changed = conn
            .execute(
                "UPDATE tickets SET scraped_at = COALESCE(scraped_at, ?1) WHERE id = ?2",
                (now, ticket_id.to_string()),
            )
            .await?;
        Ok(changed > 0)
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn col_i64(row: &Row, idx: usize) -> Result<i64, DbError> {
    match row.get_value(idx)? {
        Value::Integer(v) => Ok(v),
        other => Err(DbError::UnexpectedRow(format!(
            "expected INTEGER at column {idx}, got {other:?}"
        ))),
    }
}

fn col_opt_i64(row: &Row, idx: usize) -> Result<Option<i64>, DbError> {
    match row.get_value(idx)? {
        Value::Null => Ok(None),
        Value::Integer(v) => Ok(Some(v)),
        other => Err(DbError::UnexpectedRow(format!(
            "expected nullable INTEGER at column {idx}, got {other:?}"
        ))),
    }
}

fn col_string(row: &Row, idx: usize) -> Result<String, DbError> {
    match row.get_value(idx)? {
        Value::Text(v) => Ok(v),
        other => Err(DbError::UnexpectedRow(format!(
            "expected TEXT at column {idx}, got {other:?}"
        ))),
    }
}

fn col_opt_string(row: &Row, idx: usize) -> Result<Option<String>, DbError> {
    match row.get_value(idx)? {
        Value::Null => Ok(None),
        Value::Text(v) => Ok(Some(v)),
        other => Err(DbError::UnexpectedRow(format!(
            "expected nullable TEXT at column {idx}, got {other:?}"
        ))),
    }
}
