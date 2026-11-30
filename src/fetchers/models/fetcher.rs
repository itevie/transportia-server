use std::sync::Arc;
use chrono::TimeDelta;
use crate::db::Database;
use crate::db::resource::last_fetch::last_fetch::LastFetch;
use crate::db::resource::last_fetch::last_fetch_def::LastFetches;
use crate::fetchers::models::{mbc, ttcdiecast};
use crate::fetchers::util::has_passed;

pub async fn fetch_model_bus_listings(db: Arc<Database>, last_fetches: LastFetches) {
    if has_passed(last_fetches.models_mbc, TimeDelta::days(3)).unwrap() == true {
        let mbc = match mbc::fetch().await {
            Ok(ok) => ok,
            Err(err) => {
                eprintln!("{}", err);
                return;
            }
        };

        for v in mbc {
            match db.bus_listings.upsert(&v).await {
                Ok(_) => (),
                Err(err) => {
                    eprintln!("{}", err);
                }
            }
        }

        db.last_fetches.set(LastFetch::ModelsMbc).await.unwrap();
    }

    if has_passed(last_fetches.models_ttcdiecast, TimeDelta::days(3)).unwrap() == true {
        println!("Scraping TTCDiecast");
        let ttcdiecast = match ttcdiecast::scrape_products(
            "https://www.ttcdiecast.com/collections/northcord-model-buses",
        )
            .await
        {
            Ok(ok) => ok,
            Err(err) => {
                eprintln!("{}", err);
                return;
            }
        };

        for v in ttcdiecast {
            match db.bus_listings.upsert(&v).await {
                Ok(_) => (),
                Err(err) => {
                    eprintln!("{}", err);
                }
            }
        }

        db.last_fetches
            .set(LastFetch::ModelsTtcdiecast)
            .await
            .unwrap();
    }
}