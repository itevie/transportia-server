pub mod big_search;
mod bustimes;
mod macro_pro_max;
pub mod macros;
pub mod resource;
pub mod util;

use std::sync::Arc;

use crate::db::resource::bustimes::livery::{BtLiveries, SQL_BT_LIVERY};
use crate::db::resource::bustimes::vehicle::{BtVehicles, SQL_BT_VEHICLE};
use crate::db::resource::bustimes::vehicle_type::{BtVehicleTypes, SQL_BT_VEHICLE_TYPE};
use crate::db::resource::checklist::checklist::{Checklists, SQL_CHECKLISTS};
use crate::db::resource::checklist::checklist_item::{ChecklistItems, SQL_CHECKLIST_ITEMS};
use crate::db::resource::comment::comment::{Comments, SQL_COMMENT};
use crate::db::resource::comment::comment_thread::{CommentThreads, SQL_COMMENT_THREAD};
use crate::db::resource::favourite::favourite::{Favourites, SQL_FAVOURITE};
use crate::db::resource::favourite::favourite_group::{FavouriteGroups, SQL_FAVOURITES_GROUPS};
use crate::db::resource::last_fetch::last_fetch::{LastFetchesDb, SQL_LAST_FETCHES};
use crate::db::resource::model_bus::model_bus::{ModelBuses, SQL_MODEL_BUSES};
use crate::db::resource::model_bus::model_bus_ownership::{
    ModelBusOwnerships, SQL_MODEL_BUS_OWNERSHIPS,
};
use crate::db::resource::model_bus_listings::model_bus_listing::{BusListings, SQL_BUS_LISTING};
use crate::db::resource::photo::bus_photo_details::{
    BusPhotoDetailsManager, SQL_BUS_PHOTO_DETAILS,
};
use crate::db::resource::photo::model_bus_photo_details::{
    ModelBusPhotoDetailsManager, SQL_MODEL_BUS_PHOTO_DETAILS,
};
use crate::db::resource::photo::photo::{Photos, SQL_PHOTOS};
use crate::db::resource::photo::train_photo_details::{
    SQL_TRAIN_PHOTO_DETAILS, TrainPhotoDetailsManager,
};
use crate::db::resource::star_rating::star_rating::{PhotoRatings, SQL_PHOTO_RATING};
use crate::db::resource::train::train::{SQL_TRAIN, Trains};
use crate::db::resource::train::train_class::{SQL_TRAIN_CLASS, TrainClasses};
use crate::db::resource::train::train_livery::{SQL_TRAIN_LIVERY, TramLiveries};
use crate::db::resource::train::train_operator::{SQL_TRAIN_OPERATOR, TramOperators};
use crate::db::resource::train::tram_announcement_audio::{
    SQL_TRAM_ANNOUNCEMENT_AUDIO, TramAnnouncementAudios,
};
use crate::db::resource::train::tram_stop::TramStops;
use crate::db::resource::transxchange::line::{SQL_TX_LINE, TxLines};
use crate::db::resource::transxchange::operator::{SQL_TX_OPERATOR, TxOperators};
use crate::db::resource::user::{SQL_USER, Users};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use crate::db::resource::transxchange::operator_def::TxOperator;
use crate::db::util::operator_groups::{make_operator_group_code, make_operator_group_name, OPERATOR_GROUPS};

#[derive(Clone)]
pub struct Database {
    pub pool: PgPool,
    pub bus_listings: BusListings,
    pub users: Users,
    pub last_fetches: LastFetchesDb,
    pub liveries: BtLiveries,
    pub vehicle_types: BtVehicleTypes,
    pub vehicles: BtVehicles,
    pub tx_operators: TxOperators,
    pub tx_lines: TxLines,
    pub photos: Photos,
    pub bus_photo_details: BusPhotoDetailsManager,
    pub checklists: Checklists,
    pub checklist_items: ChecklistItems,
    pub favourites: Favourites,
    pub photo_ratings: PhotoRatings,
    pub comment_threads: CommentThreads,
    pub comments: Comments,
    pub favourites_groups: FavouriteGroups,
    pub trains: Trains,
    pub train_liveries: TramLiveries,
    pub train_types: TrainClasses,
    pub train_operators: TramOperators,
    pub tram_stops: TramStops,
    pub model_buses: ModelBuses,
    pub model_bus_ownerships: ModelBusOwnerships,
    pub train_photo_details: TrainPhotoDetailsManager,
    pub tram_announcement_audios: TramAnnouncementAudios,
    pub model_bus_photo_details: ModelBusPhotoDetailsManager,
}

pub async fn init_db() -> Result<Database, Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    macro_rules! execute_sql {
        ($sql:ident) => {
            sqlx::query($sql)
                .execute(&pool)
                .await
                .map_err(|e| format!("Error with {}: {}", stringify!($sql), e))?;
        };
    }

    println!("Executing init table");

    // Create tables in dependency order.
    execute_sql!(SQL_COMMENT_THREAD);

    execute_sql!(SQL_USER);
    execute_sql!(SQL_BUS_LISTING);
    execute_sql!(SQL_LAST_FETCHES);

    execute_sql!(SQL_BT_LIVERY);
    execute_sql!(SQL_BT_VEHICLE_TYPE);
    execute_sql!(SQL_BT_VEHICLE);

    execute_sql!(SQL_TX_OPERATOR);
    execute_sql!(SQL_TX_LINE);

    execute_sql!(SQL_PHOTOS);
    execute_sql!(SQL_BUS_PHOTO_DETAILS);

    execute_sql!(SQL_CHECKLISTS);
    execute_sql!(SQL_CHECKLIST_ITEMS);

    execute_sql!(SQL_FAVOURITES_GROUPS);
    execute_sql!(SQL_FAVOURITE);
    execute_sql!(SQL_PHOTO_RATING);

    execute_sql!(SQL_COMMENT);

    execute_sql!(SQL_TRAIN_LIVERY);
    execute_sql!(SQL_TRAIN_CLASS);
    execute_sql!(SQL_TRAIN_OPERATOR);
    execute_sql!(SQL_TRAIN);
    execute_sql!(SQL_TRAIN_PHOTO_DETAILS);
    // execute_sql!(SQL_TRAM_STOP);
    // execute_sql!(SQL_TRAM_ROUTE);
    execute_sql!(SQL_TRAM_ANNOUNCEMENT_AUDIO);

    execute_sql!(SQL_MODEL_BUSES);
    execute_sql!(SQL_MODEL_BUS_OWNERSHIPS);
    execute_sql!(SQL_MODEL_BUS_PHOTO_DETAILS);

    println!("Finished executing init table");

    // let special_routes = [("RR", "Rail Replacement"), ("TR", "Tram Replacement")];

    let db = Database {
        pool: pool.clone(),
        bus_listings: BusListings::new(pool.clone()),
        users: Users::new(pool.clone()),
        last_fetches: LastFetchesDb::new(pool.clone()),
        liveries: BtLiveries::new(pool.clone()),
        vehicle_types: BtVehicleTypes::new(pool.clone()),
        vehicles: BtVehicles::new(pool.clone()),
        tx_operators: TxOperators::new(pool.clone()),
        tx_lines: TxLines::new(pool.clone()),
        photos: Photos::new(pool.clone()),
        bus_photo_details: BusPhotoDetailsManager::new(pool.clone()),
        checklists: Checklists::new(pool.clone()),
        checklist_items: ChecklistItems::new(pool.clone()),
        favourites: Favourites::new(pool.clone()),
        photo_ratings: PhotoRatings::new(pool.clone()),
        comment_threads: CommentThreads::new(pool.clone()),
        comments: Comments::new(pool.clone()),
        favourites_groups: FavouriteGroups::new(pool.clone()),
        trains: Trains::new(pool.clone()),
        train_liveries: TramLiveries::new(pool.clone()),
        train_types: TrainClasses::new(pool.clone()),
        train_operators: TramOperators::new(pool.clone()),
        tram_stops: TramStops::new(pool.clone()),
        model_buses: ModelBuses::new(pool.clone()),
        model_bus_ownerships: ModelBusOwnerships::new(pool.clone()),
        train_photo_details: TrainPhotoDetailsManager::new(pool.clone()),
        tram_announcement_audios: TramAnnouncementAudios::new(pool.clone()),
        model_bus_photo_details: ModelBusPhotoDetailsManager::new(pool.clone()),
    };

    for operator_group in OPERATOR_GROUPS.iter() {
        db.tx_operators.upsert(&TxOperator {
            id: make_operator_group_code(operator_group.short.clone()),
            national_code: Some(make_operator_group_code(operator_group.short.clone())),
            code: Some(make_operator_group_code(operator_group.short.clone())),
            short_name: make_operator_group_name(operator_group.name.clone()),
            licence_number: None,
            comment_thread: None,
        }).await?;
    }

    Ok(db)
}

pub async fn create_missing_comment_threads(
    db: Arc<Database>,
    table_name: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = db.pool.begin().await?;

    println!("Ensuring comment threads for {}", table_name);

    let query = match table_name {
        "tx_operators" => {
            r#"
            WITH missing AS (
                SELECT
                    id,
                    nextval(pg_get_serial_sequence('comment_threads', 'id')) AS thread_id
                FROM tx_operators
                WHERE comment_thread IS NULL
            ),
            inserted AS (
                INSERT INTO comment_threads (id, created_at)
                SELECT thread_id, NOW()::TEXT
                FROM missing
                RETURNING id
            )
            UPDATE tx_operators AS t
            SET comment_thread = m.thread_id
            FROM missing AS m
            JOIN inserted AS i ON i.id = m.thread_id
            WHERE t.id = m.id
              AND t.comment_thread IS NULL
            "#
        }
        "photos" => {
            r#"
            WITH missing AS (
                SELECT
                    id,
                    nextval(pg_get_serial_sequence('comment_threads', 'id')) AS thread_id
                FROM photos
                WHERE comment_thread IS NULL
            ),
            inserted AS (
                INSERT INTO comment_threads (id, created_at)
                SELECT thread_id, NOW()::TEXT
                FROM missing
                RETURNING id
            )
            UPDATE photos AS t
            SET comment_thread = m.thread_id
            FROM missing AS m
            JOIN inserted AS i ON i.id = m.thread_id
            WHERE t.id = m.id
              AND t.comment_thread IS NULL
            "#
        }
        "tx_routes" => {
            r#"
            WITH missing AS (
                SELECT
                    id,
                    nextval(pg_get_serial_sequence('comment_threads', 'id')) AS thread_id
                FROM tx_routes
                WHERE comment_thread IS NULL
            ),
            inserted AS (
                INSERT INTO comment_threads (id, created_at)
                SELECT thread_id, NOW()::TEXT
                FROM missing
                RETURNING id
            )
            UPDATE tx_routes AS t
            SET comment_thread = m.thread_id
            FROM missing AS m
            JOIN inserted AS i ON i.id = m.thread_id
            WHERE t.id = m.id
              AND t.comment_thread IS NULL
            "#
        }
        "bt_vehicles" => {
            r#"
            WITH missing AS (
                SELECT
                    id,
                    nextval(pg_get_serial_sequence('comment_threads', 'id')) AS thread_id
                FROM bt_vehicles
                WHERE comment_thread IS NULL
            ),
            inserted AS (
                INSERT INTO comment_threads (id, created_at)
                SELECT thread_id, NOW()::TEXT
                FROM missing
                RETURNING id
            )
            UPDATE bt_vehicles AS t
            SET comment_thread = m.thread_id
            FROM missing AS m
            JOIN inserted AS i ON i.id = m.thread_id
            WHERE t.id = m.id
              AND t.comment_thread IS NULL
            "#
        }
        _ => {
            return Err(sqlx::Error::Protocol(format!(
                "Invalid table name: {table_name}"
            )));
        }
    };

    let result = sqlx::query(query).execute(&mut *tx).await?;

    println!(
        "Created {} comment threads for {}",
        result.rows_affected(),
        table_name
    );

    tx.commit().await?;

    Ok(())
}
