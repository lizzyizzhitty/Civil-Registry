use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use serde::{Serialize, Deserialize};

pub struct DbState {
    pub conn: Mutex<Option<Connection>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RegistryBook {
    pub id: String,
    pub book_number: String,
    pub year: String,
    pub page_range: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BirthRecord {
    pub id: String,
    pub book_id: String,
    pub certificate_number: String,
    pub registry_number: String,
    pub date_of_registration: String,

    // Child Info
    pub child_first_name: String,
    pub child_middle_name: Option<String>,
    pub child_last_name: String,
    pub child_suffix: Option<String>,
    pub sex: String,
    pub date_of_birth: String,
    pub time_of_birth: Option<String>,
    pub place_of_birth_hospital: Option<String>,
    pub place_of_birth_barangay: Option<String>,
    pub place_of_birth_city: String,
    pub place_of_birth_province: String,
    pub type_of_birth: Option<String>, // Single, Twin, etc.
    pub birth_order: Option<String>,

    // Mother Info
    pub mother_first_name: String,
    pub mother_middle_name: Option<String>,
    pub mother_last_name: String,
    pub mother_age: Option<i32>,
    pub mother_citizenship: String,
    pub mother_occupation: Option<String>,
    pub mother_residence: Option<String>,

    // Father Info
    pub father_first_name: Option<String>,
    pub father_middle_name: Option<String>,
    pub father_last_name: Option<String>,
    pub father_age: Option<i32>,
    pub father_citizenship: Option<String>,
    pub father_occupation: Option<String>,
    pub father_residence: Option<String>,

    // Marriage/Legitimacy
    pub parent_marriage_date: Option<String>,
    pub parent_marriage_place: Option<String>,
    pub legitimacy_status: Option<String>, // Legitimate, Illegitimate, Acknowledged

    // Attendant
    pub attendant_name: Option<String>,
    pub attendant_title: Option<String>,
    pub attendant_address: Option<String>,

    pub remarks: Option<String>,
    pub created_at: String,
}

pub fn init_db_internal(app: &AppHandle, password: &str) -> Result<Connection, String> {
    let app_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    let db_path = app_dir.join("civil_registry.db");

    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;

    // Set encryption key (SQLCipher)
    conn.pragma_update(None, "key", password).map_err(|e| e.to_string())?;

    // Verify key
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))
        .map_err(|_| "Invalid password or corrupted database".to_string())?;

    // Create tables
    conn.execute(
        "CREATE TABLE IF NOT EXISTS registry_books (
            id TEXT PRIMARY KEY,
            book_number TEXT NOT NULL,
            year TEXT NOT NULL,
            page_range TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS birth_records (
            id TEXT PRIMARY KEY,
            book_id TEXT NOT NULL,
            certificate_number TEXT UNIQUE NOT NULL,
            registry_number TEXT,
            date_of_registration TEXT,

            child_first_name TEXT NOT NULL,
            child_middle_name TEXT,
            child_last_name TEXT NOT NULL,
            child_suffix TEXT,
            sex TEXT,
            date_of_birth TEXT,
            time_of_birth TEXT,
            place_of_birth_hospital TEXT,
            place_of_birth_barangay TEXT,
            place_of_birth_city TEXT,
            place_of_birth_province TEXT,
            type_of_birth TEXT,
            birth_order TEXT,

            mother_first_name TEXT,
            mother_middle_name TEXT,
            mother_last_name TEXT,
            mother_age INTEGER,
            mother_citizenship TEXT,
            mother_occupation TEXT,
            mother_residence TEXT,

            father_first_name TEXT,
            father_middle_name TEXT,
            father_last_name TEXT,
            father_age INTEGER,
            father_citizenship TEXT,
            father_occupation TEXT,
            father_residence TEXT,

            parent_marriage_date TEXT,
            parent_marriage_place TEXT,
            legitimacy_status TEXT,

            attendant_name TEXT,
            attendant_title TEXT,
            attendant_address TEXT,

            remarks TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY(book_id) REFERENCES registry_books(id)
        )",
        [],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS attachments (
            id TEXT PRIMARY KEY,
            record_id TEXT NOT NULL,
            filename TEXT NOT NULL,
            content_type TEXT,
            data BLOB NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY(record_id) REFERENCES birth_records(id)
        )",
        [],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS audit_log (
            id TEXT PRIMARY KEY,
            record_id TEXT,
            action TEXT NOT NULL,
            details TEXT,
            timestamp DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    ).map_err(|e| e.to_string())?;

    Ok(conn)
}
