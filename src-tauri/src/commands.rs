use crate::database::{DbState, RegistryBook, BirthRecord};
use tauri::{State, AppHandle, Manager};
use uuid::Uuid;
use rusqlite::params;
use chrono::Local;
use std::fs;

#[tauri::command]
pub fn get_registry_books(state: State<'_, DbState>) -> Result<Vec<RegistryBook>, String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    let mut stmt = conn.prepare("SELECT id, book_number, year, page_range, created_at FROM registry_books ORDER BY year DESC, book_number DESC")
        .map_err(|e| e.to_string())?;

    let book_iter = stmt.query_map([], |row| {
        Ok(RegistryBook {
            id: row.get(0)?,
            book_number: row.get(1)?,
            year: row.get(2)?,
            page_range: row.get(3)?,
            created_at: row.get(4)?,
        })
    }).map_err(|e| e.to_string())?;

    let mut books = Vec::new();
    for book in book_iter {
        books.push(book.map_err(|e| e.to_string())?);
    }

    Ok(books)
}

#[tauri::command]
pub fn create_registry_book(
    state: State<'_, DbState>,
    book_number: String,
    year: String,
    page_range: String,
) -> Result<String, String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    let id = Uuid::new_v4().to_string();

    conn.execute(
        "INSERT INTO registry_books (id, book_number, year, page_range) VALUES (?, ?, ?, ?)",
        params![id, book_number, year, page_range],
    ).map_err(|e| e.to_string())?;

    Ok(id)
}

#[tauri::command]
pub fn delete_registry_book(state: State<'_, DbState>, id: String) -> Result<(), String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    conn.execute("DELETE FROM birth_records WHERE book_id = ?", params![id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM registry_books WHERE id = ?", params![id]).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn get_birth_records(state: State<'_, DbState>, book_id: String) -> Result<Vec<BirthRecord>, String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    let mut stmt = conn.prepare("SELECT
        id, book_id, certificate_number, registry_number, date_of_registration,
        child_first_name, child_middle_name, child_last_name, child_suffix, sex, date_of_birth, time_of_birth,
        place_of_birth_hospital, place_of_birth_barangay, place_of_birth_city, place_of_birth_province,
        type_of_birth, birth_order,
        mother_first_name, mother_middle_name, mother_last_name, mother_age, mother_citizenship, mother_occupation, mother_residence,
        father_first_name, father_middle_name, father_last_name, father_age, father_citizenship, father_occupation, father_residence,
        parent_marriage_date, parent_marriage_place, legitimacy_status,
        attendant_name, attendant_title, attendant_address,
        remarks, created_at
        FROM birth_records WHERE book_id = ?")
        .map_err(|e| e.to_string())?;

    let record_iter = stmt.query_map(params![book_id], |row| {
        Ok(BirthRecord {
            id: row.get(0)?,
            book_id: row.get(1)?,
            certificate_number: row.get(2)?,
            registry_number: row.get(3)?,
            date_of_registration: row.get(4)?,
            child_first_name: row.get(5)?,
            child_middle_name: row.get(6)?,
            child_last_name: row.get(7)?,
            child_suffix: row.get(8)?,
            sex: row.get(9)?,
            date_of_birth: row.get(10)?,
            time_of_birth: row.get(11)?,
            place_of_birth_hospital: row.get(12)?,
            place_of_birth_barangay: row.get(13)?,
            place_of_birth_city: row.get(14)?,
            place_of_birth_province: row.get(15)?,
            type_of_birth: row.get(16)?,
            birth_order: row.get(17)?,
            mother_first_name: row.get(18)?,
            mother_middle_name: row.get(19)?,
            mother_last_name: row.get(20)?,
            mother_age: row.get(21)?,
            mother_citizenship: row.get(22)?,
            mother_occupation: row.get(23)?,
            mother_residence: row.get(24)?,
            father_first_name: row.get(25)?,
            father_middle_name: row.get(26)?,
            father_last_name: row.get(27)?,
            father_age: row.get(28)?,
            father_citizenship: row.get(29)?,
            father_occupation: row.get(30)?,
            father_residence: row.get(31)?,
            parent_marriage_date: row.get(32)?,
            parent_marriage_place: row.get(33)?,
            legitimacy_status: row.get(34)?,
            attendant_name: row.get(35)?,
            attendant_title: row.get(36)?,
            attendant_address: row.get(37)?,
            remarks: row.get(38)?,
            created_at: row.get(39)?,
        })
    }).map_err(|e| e.to_string())?;

    let mut records = Vec::new();
    for record in record_iter {
        records.push(record.map_err(|e| e.to_string())?);
    }

    Ok(records)
}

#[tauri::command]
pub fn create_birth_record(
    state: State<'_, DbState>,
    record: BirthRecord,
) -> Result<String, String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    let id = Uuid::new_v4().to_string();

    let cert_num = if record.certificate_number.is_empty() {
        let year = Local::now().format("%Y").to_string();
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM birth_records WHERE certificate_number LIKE ?",
            params![format!("CR-{}-%", year)],
            |row| row.get(0),
        ).unwrap_or(0);
        format!("CR-{}-{:06}", year, count + 1)
    } else {
        record.certificate_number
    };

    conn.execute(
        "INSERT INTO birth_records (
            id, book_id, certificate_number, registry_number, date_of_registration,
            child_first_name, child_middle_name, child_last_name, child_suffix, sex, date_of_birth, time_of_birth,
            place_of_birth_hospital, place_of_birth_barangay, place_of_birth_city, place_of_birth_province,
            type_of_birth, birth_order,
            mother_first_name, mother_middle_name, mother_last_name, mother_age, mother_citizenship, mother_occupation, mother_residence,
            father_first_name, father_middle_name, father_last_name, father_age, father_citizenship, father_occupation, father_residence,
            parent_marriage_date, parent_marriage_place, legitimacy_status,
            attendant_name, attendant_title, attendant_address,
            remarks
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        params![
            id, record.book_id, cert_num, record.registry_number, record.date_of_registration,
            record.child_first_name, record.child_middle_name, record.child_last_name, record.child_suffix, record.sex, record.date_of_birth, record.time_of_birth,
            record.place_of_birth_hospital, record.place_of_birth_barangay, record.place_of_birth_city, record.place_of_birth_province,
            record.type_of_birth, record.birth_order,
            record.mother_first_name, record.mother_middle_name, record.mother_last_name, record.mother_age, record.mother_citizenship, record.mother_occupation, record.mother_residence,
            record.father_first_name, record.father_middle_name, record.father_last_name, record.father_age, record.father_citizenship, record.father_occupation, record.father_residence,
            record.parent_marriage_date, record.parent_marriage_place, record.legitimacy_status,
            record.attendant_name, record.attendant_title, record.attendant_address,
            record.remarks
        ],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO audit_log (id, record_id, action, details) VALUES (?, ?, ?, ?)",
        params![Uuid::new_v4().to_string(), id, "CREATE", "Initial birth record registration"],
    ).map_err(|e| e.to_string())?;

    Ok(id)
}

#[tauri::command]
pub fn update_birth_record(
    state: State<'_, DbState>,
    record: BirthRecord,
) -> Result<(), String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    conn.execute(
        "UPDATE birth_records SET
            registry_number = ?, date_of_registration = ?,
            child_first_name = ?, child_middle_name = ?, child_last_name = ?, child_suffix = ?, sex = ?, date_of_birth = ?, time_of_birth = ?,
            place_of_birth_hospital = ?, place_of_birth_barangay = ?, place_of_birth_city = ?, place_of_birth_province = ?,
            type_of_birth = ?, birth_order = ?,
            mother_first_name = ?, mother_middle_name = ?, mother_last_name = ?, mother_age = ?, mother_citizenship = ?, mother_occupation = ?, mother_residence = ?,
            father_first_name = ?, father_middle_name = ?, father_last_name = ?, father_age = ?, father_citizenship = ?, father_occupation = ?, father_residence = ?,
            parent_marriage_date = ?, parent_marriage_place = ?, legitimacy_status = ?,
            attendant_name = ?, attendant_title = ?, attendant_address = ?,
            remarks = ?
        WHERE id = ?",
        params![
            record.registry_number, record.date_of_registration,
            record.child_first_name, record.child_middle_name, record.child_last_name, record.child_suffix, record.sex, record.date_of_birth, record.time_of_birth,
            record.place_of_birth_hospital, record.place_of_birth_barangay, record.place_of_birth_city, record.place_of_birth_province,
            record.type_of_birth, record.birth_order,
            record.mother_first_name, record.mother_middle_name, record.mother_last_name, record.mother_age, record.mother_citizenship, record.mother_occupation, record.mother_residence,
            record.father_first_name, record.father_middle_name, record.father_last_name, record.father_age, record.father_citizenship, record.father_occupation, record.father_residence,
            record.parent_marriage_date, record.parent_marriage_place, record.legitimacy_status,
            record.attendant_name, record.attendant_title, record.attendant_address,
            record.remarks,
            record.id
        ],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO audit_log (id, record_id, action, details) VALUES (?, ?, ?, ?)",
        params![Uuid::new_v4().to_string(), record.id, "UPDATE", "Modified record details"],
    ).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn delete_birth_record(state: State<'_, DbState>, id: String) -> Result<(), String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    conn.execute("DELETE FROM attachments WHERE record_id = ?", params![id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM audit_log WHERE record_id = ?", params![id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM birth_records WHERE id = ?", params![id]).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn get_birth_record(state: State<'_, DbState>, id: String) -> Result<BirthRecord, String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    conn.query_row(
        "SELECT
        id, book_id, certificate_number, registry_number, date_of_registration,
        child_first_name, child_middle_name, child_last_name, child_suffix, sex, date_of_birth, time_of_birth,
        place_of_birth_hospital, place_of_birth_barangay, place_of_birth_city, place_of_birth_province,
        type_of_birth, birth_order,
        mother_first_name, mother_middle_name, mother_last_name, mother_age, mother_citizenship, mother_occupation, mother_residence,
        father_first_name, father_middle_name, father_last_name, father_age, father_citizenship, father_occupation, father_residence,
        parent_marriage_date, parent_marriage_place, legitimacy_status,
        attendant_name, attendant_title, attendant_address,
        remarks, created_at
        FROM birth_records WHERE id = ?",
        params![id],
        |row| {
            Ok(BirthRecord {
                id: row.get(0)?,
                book_id: row.get(1)?,
                certificate_number: row.get(2)?,
                registry_number: row.get(3)?,
                date_of_registration: row.get(4)?,
                child_first_name: row.get(5)?,
                child_middle_name: row.get(6)?,
                child_last_name: row.get(7)?,
                child_suffix: row.get(8)?,
                sex: row.get(9)?,
                date_of_birth: row.get(10)?,
                time_of_birth: row.get(11)?,
                place_of_birth_hospital: row.get(12)?,
                place_of_birth_barangay: row.get(13)?,
                place_of_birth_city: row.get(14)?,
                place_of_birth_province: row.get(15)?,
                type_of_birth: row.get(16)?,
                birth_order: row.get(17)?,
                mother_first_name: row.get(18)?,
                mother_middle_name: row.get(19)?,
                mother_last_name: row.get(20)?,
                mother_age: row.get(21)?,
                mother_citizenship: row.get(22)?,
                mother_occupation: row.get(23)?,
                mother_residence: row.get(24)?,
                father_first_name: row.get(25)?,
                father_middle_name: row.get(26)?,
                father_last_name: row.get(27)?,
                father_age: row.get(28)?,
                father_citizenship: row.get(29)?,
                father_occupation: row.get(30)?,
                father_residence: row.get(31)?,
                parent_marriage_date: row.get(32)?,
                parent_marriage_place: row.get(33)?,
                legitimacy_status: row.get(34)?,
                attendant_name: row.get(35)?,
                attendant_title: row.get(36)?,
                attendant_address: row.get(37)?,
                remarks: row.get(38)?,
                created_at: row.get(39)?,
            })
        },
    ).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_records(state: State<'_, DbState>, query: String) -> Result<Vec<BirthRecord>, String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    let like_query = format!("%{}%", query);

    let mut stmt = conn.prepare(
        "SELECT
        id, book_id, certificate_number, registry_number, date_of_registration,
        child_first_name, child_middle_name, child_last_name, child_suffix, sex, date_of_birth, time_of_birth,
        place_of_birth_hospital, place_of_birth_barangay, place_of_birth_city, place_of_birth_province,
        type_of_birth, birth_order,
        mother_first_name, mother_middle_name, mother_last_name, mother_age, mother_citizenship, mother_occupation, mother_residence,
        father_first_name, father_middle_name, father_last_name, father_age, father_citizenship, father_occupation, father_residence,
        parent_marriage_date, parent_marriage_place, legitimacy_status,
        attendant_name, attendant_title, attendant_address,
        remarks, created_at FROM birth_records
        WHERE child_first_name LIKE ? OR child_last_name LIKE ? OR certificate_number LIKE ? OR mother_first_name LIKE ? OR father_first_name LIKE ?
        ORDER BY created_at DESC"
    ).map_err(|e| e.to_string())?;

    let record_iter = stmt.query_map(params![like_query, like_query, like_query, like_query, like_query], |row| {
        Ok(BirthRecord {
            id: row.get(0)?,
            book_id: row.get(1)?,
            certificate_number: row.get(2)?,
            registry_number: row.get(3)?,
            date_of_registration: row.get(4)?,
            child_first_name: row.get(5)?,
            child_middle_name: row.get(6)?,
            child_last_name: row.get(7)?,
            child_suffix: row.get(8)?,
            sex: row.get(9)?,
            date_of_birth: row.get(10)?,
            time_of_birth: row.get(11)?,
            place_of_birth_hospital: row.get(12)?,
            place_of_birth_barangay: row.get(13)?,
            place_of_birth_city: row.get(14)?,
            place_of_birth_province: row.get(15)?,
            type_of_birth: row.get(16)?,
            birth_order: row.get(17)?,
            mother_first_name: row.get(18)?,
            mother_middle_name: row.get(19)?,
            mother_last_name: row.get(20)?,
            mother_age: row.get(21)?,
            mother_citizenship: row.get(22)?,
            mother_occupation: row.get(23)?,
            mother_residence: row.get(24)?,
            father_first_name: row.get(25)?,
            father_middle_name: row.get(26)?,
            father_last_name: row.get(27)?,
            father_age: row.get(28)?,
            father_citizenship: row.get(29)?,
            father_occupation: row.get(30)?,
            father_residence: row.get(31)?,
            parent_marriage_date: row.get(32)?,
            parent_marriage_place: row.get(33)?,
            legitimacy_status: row.get(34)?,
            attendant_name: row.get(35)?,
            attendant_title: row.get(36)?,
            attendant_address: row.get(37)?,
            remarks: row.get(38)?,
            created_at: row.get(39)?,
        })
    }).map_err(|e| e.to_string())?;

    let mut records = Vec::new();
    for record in record_iter {
        records.push(record.map_err(|e| e.to_string())?);
    }

    Ok(records)
}

#[tauri::command]
pub fn add_attachment(
    state: State<'_, DbState>,
    record_id: String,
    filename: String,
    content_type: String,
    data: Vec<u8>,
) -> Result<(), String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    conn.execute(
        "INSERT INTO attachments (id, record_id, filename, content_type, data) VALUES (?, ?, ?, ?, ?)",
        params![Uuid::new_v4().to_string(), record_id, filename, content_type, data],
    ).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn export_backup(app: AppHandle, dest_dir: String) -> Result<String, String> {
    let app_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let db_path = app_dir.join("civil_registry.db");

    if !db_path.exists() {
        return Err("Database file not found".into());
    }

    let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let backup_filename = format!("birth_records_backup_{}.db", timestamp);
    let dest_path = std::path::Path::new(&dest_dir).join(&backup_filename);

    fs::copy(&db_path, &dest_path).map_err(|e| e.to_string())?;

    Ok(dest_path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn restore_backup(app: AppHandle, backup_path: String) -> Result<(), String> {
    let app_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let db_path = app_dir.join("civil_registry.db");

    fs::copy(&backup_path, &db_path).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn get_db_stats(state: State<'_, DbState>) -> Result<serde_json::Value, String> {
    let db_lock = state.conn.lock().unwrap();
    let conn = db_lock.as_ref().ok_or("Database not unlocked")?;

    let total_books: i64 = conn.query_row("SELECT COUNT(*) FROM registry_books", [], |row| row.get(0)).unwrap_or(0);
    let total_records: i64 = conn.query_row("SELECT COUNT(*) FROM birth_records", [], |row| row.get(0)).unwrap_or(0);

    Ok(serde_json::json!({
        "total_books": total_books,
        "total_records": total_records
    }))
}
