use std::fs;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use csv::ReaderBuilder;
use serde::Deserialize;
use crate::db::Database;
use crate::http::errors::ApiError;

static TRAM_LIGHT_RAIL_SPREADSHEET: &str =
 "https://docs.google.com/spreadsheets/d/14nT4XBiztzcyNSRklmhxGC5BW2i8Ll4inXG-3ZSnUKI/pub?gid=24809617&single=true&output=csv";

pub async fn load_train_database(db: Arc<Database>) -> Result<(), ApiError> {
    load_trams(db.clone()).await?;

    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct TrainDataRow {
    pub class: String,
    pub number: String,
    pub operator: String,
    pub livery: String,

    pub status: String,

    pub notes: Option<String>,
    pub names: Option<String>,
    pub image: Option<String>,
}

pub async fn load_trams(db: Arc<Database>) -> Result<(), ApiError> {
    let path = "./data/train_data/trams.csv";

    download_to(
        TRAM_LIGHT_RAIL_SPREADSHEET,
        path,
    ).await?;

    let parsed = parse_train_database(path)?;

    Ok(())
}

pub fn parse_train_database(path: &str) -> Result<Vec<TrainDataRow>, ApiError> {
    let file = File::open(path)
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    let mut reader = ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(false)
        .from_reader(file);

    let mut rows = Vec::new();

    for result in reader.deserialize() {
        let row: TrainDataRow = result
            .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

        rows.push(row);
    }

    Ok(rows)
}

async fn download_to(url: &str, dest: &str) -> Result<(), ApiError> {
    let path = Path::new(dest);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| ApiError::GenericServerError(e.to_string()))?;
    }

    let response = reqwest::get(url).await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    let content = response.bytes().await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    fs::write(path, content)
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?;

    Ok(())
}