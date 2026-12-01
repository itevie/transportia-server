use crate::db::resource::train::train_class_def::TrainClassDef;
use crate::db::resource::train::train_def::TrainFilledOut;
use crate::db::resource::train::train_livery_def::TrainLivery;
use crate::db::resource::train::train_operator_def::TrainOperator;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

// TODO: Add head sign to this, e.g. Eccles
// TODO: And also add the train route
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, FromRow)]
pub struct TrainPhotoDetails {
    pub id: i64,
    pub matched_vehicle_id: Option<i64>,
    pub override_match: bool,
    pub fleet: Option<String>,
    pub livery_id: Option<i64>,
    pub class_id: Option<i64>,
    pub operator_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, FromRow)]
pub struct TrainPhotoDetailsFilledOut {
    pub id: i64,
    pub matched_vehicle_id: Option<i64>,
    pub matched_vehicle: Option<TrainFilledOut>,
    pub override_match: bool,
    pub fleet: Option<String>,
    pub livery_id: Option<i64>,
    pub livery: Option<TrainLivery>,
    pub class_id: Option<i64>,
    pub class_obj: Option<TrainClassDef>,
    pub operator_id: Option<i64>,
    pub operator: Option<TrainOperator>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, FromRow)]
pub struct TrainPhotoDetailsUpdate {
    pub matched_vehicle_id: Option<i64>,
    pub override_match: Option<bool>,
    pub fleet: Option<String>,
    pub livery_id: Option<i64>,
    pub class_id: Option<i64>,
    pub operator_id: Option<i64>,
}
