use actix_web::{web, App, HttpServer, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use surrealdb::{
    Surreal,
    types::{RecordId, SurrealValue},
    engine::local::{Mem, RocksDb, Db},
};
use std::sync::Arc;

#[derive(Debug, SurrealValue, Serialize, Deserialize)]
struct Person {
    name: String,
    age: u8,
}

#[derive(Debug, SurrealValue, Serialize, Deserialize)]
struct PersonRecord {
    id: RecordId,
    name: String,
    age: u8,
}

struct AppState {
    mem_db: Surreal<Db>,
    disk_db: Surreal<Db>,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let mem_db = Surreal::new::<Mem>(()).await.expect("failed to start mem db");
    mem_db.use_ns("app").use_db("cache").await.expect("failed to select ns/db");

    let disk_db = Surreal::new::<RocksDb>("./surrealdb.data").await.expect("failed to start disk db");
    disk_db.use_ns("app").use_db("main").await.expect("failed to select ns/db");

    let state = web::Data::new(AppState { mem_db, disk_db });

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .route("/persons", web::get().to(list_persons))
            .route("/persons", web::post().to(create_person))
            .route("/cache/{key}", web::get().to(get_cached))
            .route("/cache/{key}", web::post().to(set_cached))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

async fn list_persons(state: web::Data<AppState>) -> impl Responder {
    let result: Result<Vec<PersonRecord>, _> = state.disk_db.select("person").await;
    match result {
        Ok(persons) => HttpResponse::Ok().json(persons),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

async fn create_person(state: web::Data<AppState>, body: web::Json<Person>) -> impl Responder {
    let created: Result<Option<PersonRecord>, _> = state
        .disk_db
        .create("person")
        .content(body.into_inner())
        .await;

    match created {
        Ok(Some(p)) => HttpResponse::Ok().json(p),
        Ok(None) => HttpResponse::InternalServerError().body("no record returned"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[derive(Debug, SurrealValue, Serialize, Deserialize)]
struct CacheEntry {
    key: String,
    value: String,
}

async fn get_cached(state: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let key = path.into_inner();
    let result: Result<Option<CacheEntry>, _> =
        state.mem_db.select(("cache_entry", key.as_str())).await;

    match result {
        Ok(Some(entry)) => HttpResponse::Ok().json(entry),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

async fn set_cached(state: web::Data<AppState>, path: web::Path<String>, body: web::Json<String>) -> impl Responder {
    let key = path.into_inner();
    let entry = CacheEntry { key: key.clone(), value: body.into_inner() };

    let result: Result<Option<CacheEntry>, _> = state
        .mem_db
        .upsert(("cache_entry", key.as_str()))
        .content(entry)
        .await;

    match result {
        Ok(Some(e)) => HttpResponse::Ok().json(e),
        Ok(None) => HttpResponse::InternalServerError().body("no record returned"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}