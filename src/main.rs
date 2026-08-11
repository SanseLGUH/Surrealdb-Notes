use serde::{Deserialize, Serialize};

use surrealdb::{
    Surreal, 
    types::{RecordId, SurrealValue}, 
    engine::local::RocksDb 
};

#[derive(Debug, SurrealValue)]
struct Person {
    name: String,
    age: u8,
}

#[derive(Debug, SurrealValue)]
struct PersonRecord {
    id: RecordId,
    name: String,
    age: u8
}

// #[derive(Debug, SurrealValue)]
// struct UpdateAge {
//     age: u8
// }

#[tokio::main]
async fn main() -> surrealdb::Result<()> {
    // In-memory embedded database. No server needed.
    let db = Surreal::new::<RocksDb>("./surrealdb.sansel").await?;

    // Select namespace and database to use.
    db.use_ns("vieclammienbac").use_db("test").await?;

    // Create a record.

    // let create_person: Option<PersonRecord> = db
    //     .create("person").content(Person { name: "Tyson".to_string(), age: 32 }).await?;



    // let truncate_person: Vec<PersonRecord> = db.delete("person").await?;

    // let deleted_person: Option<PersonRecord> = db.delete(("person", "9himk8djk720c44odrmy")).await?;

    // let _: Option<PersonRecord> = database
    //     .update(("person", "tlken2pf2ywqpr68bbvp"))
    //     .merge(json!({ "age": 12 }))
    //     .await?;
    
    // let update_person: Option<PersonRecord> = db
    //     .update(("person", "tydai3nqc06gbmb9hxiz"))
    //     .merge(UpdateAge { age: 31 }).await?;

    // let update_person = db.query("UPDATE person:tydai3nqc06gbmb9hxiz SET age = $age")
    //     .bind(("age", 32)).await?;
    // println!("{:?}", update_person);


    // let peoples: Vec<PersonRecord> = db.select("person").await?;

    // let mut raw_peoples = db.query("SELECT * FROM type::record('person', $id) LIMIT 10")
    //     .bind(("id", "0vjy6h7d7armyuxv74tz")).await?; find exact person

    // let mut raw_peoples = db.query("SELECT * FROM person WHERE string::contains(string::lowercase(name), string::lowercase($name))")
    //     .bind(("name", "tyson")).await?;

    let peoples: Vec<PersonRecord> = raw_peoples.take(0)?;

    for person in peoples {
        println!("{:?} | age: {} | id: {:?}", person.name, person.age, person.id);
    }
    

    Ok(())
}
