use crate::db::Database;
use crate::fetchers::train_database::load_train_database;
use std::sync::Arc;

pub mod bustimes;
pub mod model_manufacturers;
mod models;
mod train_database;
mod transxchange;
pub mod util;

pub fn run_all_in_background(db: Arc<Database>) {
    tokio::spawn(async move {
        run_all(db).await;
    });
}

pub async fn run_all(db: Arc<Database>) {
    let _last_fetches = db.last_fetches.get().await.unwrap();

    transxchange::fetcher::fetch_transxchange(db.clone()).await;
    // models::fetcher::fetch_model_bus_listings(db.clone(), last_fetches).await;

    // match bustimes::fetch_bustimes_resources(db.clone()).await {
    //     Ok(_) => (),
    //     Err(err) => {
    //         eprintln!("{:#?}", err);
    //     }
    // }

    match load_train_database(db.clone()).await {
        Ok(_) => (),
        Err(err) => {
            eprintln!("{:?}", err)
        }
    }
}
