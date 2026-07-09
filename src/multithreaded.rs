use serde::{Deserialize, Serialize};
use surrealdb::{
    Surreal,
    types::{RecordId, SurrealValue},
    engine::local::RocksDb,
};
use std::sync::Arc;

#[derive(Debug, SurrealValue, Serialize, Deserialize)]
struct Person {
    name: String,
    age: u8,
}

#[derive(Debug, SurrealValue)]
struct PersonRecord {
    id: RecordId,
    name: String,
    age: u8,
}

#[tokio::main]
async fn main() -> surrealdb::Result<()> {
    // In-memory embedded database backed by RocksDB on disk.
    let db = Surreal::new::<RocksDb>("./surrealdb.sansel").await?;
    db.use_ns("vieclammienbac").use_db("test").await?;

    // Surreal<Db> is cheaply cloneable (Arc internally), so we can
    // share it across tasks/threads safely.
    let db = Arc::new(db);

    // --- Spawn multiple writer tasks concurrently ---
    let mut write_handles = Vec::new();
    for i in 0..10 {
        let db = Arc::clone(&db);
        let handle = tokio::spawn(async move {
            let person = Person {
                name: format!("Person {i}"),
                age: 20 + i as u8,
            };
            let created: Option<PersonRecord> = db
                .create("person")
                .content(person)
                .await
                .expect("failed to create person");

            if let Some(p) = created {
                println!("[writer {i}] created {:?} | age: {} | id: {:?}", p.name, p.age, p.id);
            }
        });
        write_handles.push(handle);
    }

    // Wait for all writes to finish before reading.
    for handle in write_handles {
        handle.await.expect("writer task panicked");
    }

    // --- Spawn multiple reader tasks concurrently ---
    let mut read_handles = Vec::new();
    for i in 0..4 {
        let db = Arc::clone(&db);
        let handle = tokio::spawn(async move {
            let peoples: Vec<PersonRecord> = db
                .select("person")
                .await
                .expect("failed to select people");

            println!("[reader {i}] found {} records", peoples.len());
            for person in peoples {
                println!(
                    "[reader {i}] {:?} | age: {} | id: {:?}",
                    person.name, person.age, person.id
                );
            }
        });
        read_handles.push(handle);
    }

    for handle in read_handles {
        handle.await.expect("reader task panicked");
    }

    Ok(())
}