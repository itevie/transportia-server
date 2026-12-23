use crate::db::resource::photo::photo_def::Photo;
use crate::db::resource::train::train_class_def::TrainClassDef;
use crate::db::resource::train::train_livery_def::TrainLivery;
use crate::db::resource::train::train_operator_def::TrainOperator;
use crate::db::resource::trains::train_def::{TrainStatusType, TrainType};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, FromRow)]
pub struct Train {
    pub id: i64,
    pub operator_id: Option<i64>,
    pub fleet: String,
    pub livery_id: Option<i64>,
    pub class_id: Option<i64>,
    pub name: Option<String>,
    pub garage: Option<String>,
    pub withdrawn: bool,
    pub notes: Option<String>,
    pub status: TrainStatusType,
    pub train_type: TrainType,
    pub branding: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, IntoParams, FromRow)]
pub struct TrainFilledOut {
    pub id: i64,
    pub operator_id: Option<i64>,
    pub operator: Option<TrainOperator>,
    pub fleet: String,
    pub livery_id: Option<i64>,
    pub livery: Option<TrainLivery>,
    pub class_id: Option<i64>,
    pub class_obj: Option<TrainClassDef>,
    pub name: Option<String>,
    pub garage: Option<String>,
    pub withdrawn: bool,
    pub branding: Option<String>,
    pub photo: Option<Photo>,
    pub notes: Option<String>,
    pub status: TrainStatusType,
    pub train_type: TrainType,
    pub is_favourited: Option<bool>,
}

