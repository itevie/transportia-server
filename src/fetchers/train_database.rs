use crate::db::Database;
use crate::db::resource::train::train_class_def::TrainClassDef;
use crate::db::resource::train::train_def::Train;
use crate::db::resource::train::train_operator_def::TrainOperator;
use crate::db::resource::trains::train_def::TrainType;
use crate::http::errors::ApiError;
use csv::ReaderBuilder;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use crate::db::resource::train::train_livery_def::TrainLivery;

static TRAM_LIGHT_RAIL_SPREADSHEET: &str = "https://docs.google.com/spreadsheets/d/14nT4XBiztzcyNSRklmhxGC5BW2i8Ll4inXG-3ZSnUKI/pub?gid=24809617&single=true&output=csv";
static LOCOMOTIVE_SPREADSHEET: &str = "https://docs.google.com/spreadsheets/d/14nT4XBiztzcyNSRklmhxGC5BW2i8Ll4inXG-3ZSnUKI/pub?gid=0&single=true&output=csv";
static DEMU_SPREADSHEET: &str = "https://docs.google.com/spreadsheets/d/14nT4XBiztzcyNSRklmhxGC5BW2i8Ll4inXG-3ZSnUKI/pub?gid=1628597746&single=true&output=csv";
static EMU_SPREADSHEET: &str = "https://docs.google.com/spreadsheets/d/14nT4XBiztzcyNSRklmhxGC5BW2i8Ll4inXG-3ZSnUKI/pub?gid=1174301588&single=true&output=csv";
static BMU_SPREADSHEETS: &str = "https://docs.google.com/spreadsheets/d/14nT4XBiztzcyNSRklmhxGC5BW2i8Ll4inXG-3ZSnUKI/pub?gid=825288286&single=true&output=csv";

pub async fn load_train_database(db: Arc<Database>) -> Result<(), ApiError> {
    let parts = vec![
        (
            TRAM_LIGHT_RAIL_SPREADSHEET,
            "./data/train_data/trains.csv",
            TrainType::TramLightRail,
        ),
        (
            DEMU_SPREADSHEET,
            "./data/train_data/demu.csv",
            TrainType::DieselMultipleUnit,
        ),
        (
            EMU_SPREADSHEET,
            "./data/train_data/emu.csv",
            TrainType::ElectricMultipleUnit,
        ),
        (
            LOCOMOTIVE_SPREADSHEET,
            "./data/train_data/loco.csv",
            TrainType::Locomotive,
        ),
        (
            BMU_SPREADSHEETS,
            "./data/train_data/bmu.csv",
            TrainType::BiModalUnit,
        ),
    ];

    for part in parts {
        download_to(part.0, part.1).await?;

        load(db.clone(), part.1, part.2).await?;
    }

    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct TrainDataRow {
    pub class: String,
    #[serde(alias = "TRAIN NUMBER")]
    pub number: String,
    pub operator: String,
    pub livery: String,

    pub status: String,

    pub notes: Option<String>,
    pub names: Option<String>,
    pub image: Option<String>,
}

pub async fn load(db: Arc<Database>, path: &str, t: TrainType) -> Result<(), ApiError> {
    let _class_map = HashMap::from([
        ("M5000", "Bombardier M5000"),
        ("Citylink", "Stadler Citylink"),
    ]);

    let parsed = parse_train_database(path)?;
    let operators = parsed
        .iter()
        .map(|x| x.operator.trim().to_string())
        .collect::<HashSet<String>>();

    let types = parsed
        .iter()
        .map(|x| x.class.trim().to_string())
        .collect::<HashSet<String>>();

    let liveries = parsed
        .iter()
        .map(|x| x.livery.trim().to_string())
        .collect::<HashSet<String>>();

    println!(
        "Tram Loader: found {} results, {} operators, {} types, {} liveries",
        parsed.len(),
        operators.len(),
        types.len(),
        liveries.len()
    );

    db.train_operators
        .create_many(
            operators
                .iter()
                .map(|x| TrainOperator {
                    id: 0,
                    name: x.clone(),
                    location: None,
                    website: None,
                })
                .collect(),
        )
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    let operators = db
        .train_operators
        .get_all()
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;


    db.train_liveries
        .create_many(
            liveries
                .iter()
                .map(|x| TrainLivery {
                    id: 0,
                    name: x.clone(),
                    css: None,
                    text_colour: None,
                })
                .collect(),
        )
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    let liveries = db
        .train_liveries
        .get_all()
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    db.train_types
        .create_many(
            types
                .iter()
                .map(|x| TrainClassDef {
                    id: 0,
                    name: x.clone(),
                })
                .collect(),
        )
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    let types = db
        .train_types
        .get_all()
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    let trams = parsed
        .iter()
        .map(|x| Train {
            id: 0,
            operator_id: operators
                .iter()
                .find(|t| t.name == x.operator.trim())
                .map(|x| x.id),
            fleet: x.number.clone(),
            livery_id: liveries
                .iter()
                .find(|t| t.name == x.livery.trim())
                .map(|x| x.id),
            class_id: types
                .iter()
                .find(|t| t.name == x.class.trim())
                .map(|x| x.id),
            name: x.names.clone(),
            garage: None,
            withdrawn: false,
            status: x.status.clone().into(),
            branding: None,
            train_type: t,
            notes: x.notes.clone(),
        })
        .collect::<Vec<_>>();

    db.trains
        .create_many(trams)
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    Ok(())
}

pub fn parse_train_database(path: &str) -> Result<Vec<TrainDataRow>, ApiError> {
    let file = File::open(path).map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    let mut reader = ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(false)
        .from_reader(file);

    let mut rows = Vec::new();

    for result in reader.deserialize() {
        let row: TrainDataRow = result.map_err(|e| ApiError::GenericServerError(e.to_string()))?;

        rows.push(row);
    }

    Ok(rows)
}

async fn download_to(url: &str, dest: &str) -> Result<(), ApiError> {
    let path = Path::new(dest);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| ApiError::GenericServerError(e.to_string()))?;
    }

    let response = reqwest::get(url)
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    let content = response
        .bytes()
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    fs::write(path, content).map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    Ok(())
}
