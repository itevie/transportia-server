use crate::db::resource::photo::photo_def::PhotoType;
use serde_repr::{Deserialize_repr, Serialize_repr};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, Serialize_repr, Deserialize_repr, ToSchema)]
#[repr(i64)]
pub enum TrainStatusType {
    InService = 1,
    OutOfService = 2,
    Stored = 3,
    Scrapped = 4,
    Testing = 5,
    Withdrawn = 6,
    Preserved = 7,
    Other = 8,
    Disbanded = 9,
    Exported = 10,
}

impl sqlx::Type<sqlx::Postgres> for TrainStatusType {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <i64 as sqlx::Type<sqlx::Postgres>>::type_info()
    }

    fn compatible(ty: &sqlx::postgres::PgTypeInfo) -> bool {
        <i64 as sqlx::Type<sqlx::Postgres>>::compatible(ty)
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for TrainStatusType {
    fn encode_by_ref(
        &self,
        buf: &mut sqlx::postgres::PgArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        <i64 as sqlx::Encode<'q, sqlx::Postgres>>::encode_by_ref(&(*self as i64), buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for TrainStatusType {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let value = <i64 as sqlx::Decode<sqlx::Postgres>>::decode(value)?;

        match value {
            1 => Ok(TrainStatusType::InService),
            2 => Ok(TrainStatusType::OutOfService),
            3 => Ok(TrainStatusType::Stored),
            4 => Ok(TrainStatusType::Scrapped),
            5 => Ok(TrainStatusType::Testing),
            6 => Ok(TrainStatusType::Withdrawn),
            7 => Ok(TrainStatusType::Preserved),
            8 => Ok(TrainStatusType::Other),
            9 => Ok(TrainStatusType::Disbanded),
            10 => Ok(TrainStatusType::Exported),
            _ => Err(format!("Invalid PhotoType value: {value}").into()),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize_repr, Deserialize_repr, ToSchema)]
#[repr(i64)]
pub enum TrainType {
    Locomotive = 1,
    DieselMultipleUnit = 2,
    ElectricMultipleUnit = 3,
    BiModalUnit = 4,
    TramLightRail = 5,
}

impl sqlx::Type<sqlx::Postgres> for TrainType {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <i64 as sqlx::Type<sqlx::Postgres>>::type_info()
    }

    fn compatible(ty: &sqlx::postgres::PgTypeInfo) -> bool {
        <i64 as sqlx::Type<sqlx::Postgres>>::compatible(ty)
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for TrainType {
    fn encode_by_ref(
        &self,
        buf: &mut sqlx::postgres::PgArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        <i64 as sqlx::Encode<'q, sqlx::Postgres>>::encode_by_ref(&(*self as i64), buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for TrainType {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let value = <i64 as sqlx::Decode<sqlx::Postgres>>::decode(value)?;

        match value {
            1 => Ok(TrainType::Locomotive),
            2 => Ok(TrainType::DieselMultipleUnit),
            3 => Ok(TrainType::ElectricMultipleUnit),
            4 => Ok(TrainType::BiModalUnit),
            5 => Ok(TrainType::TramLightRail),
            _ => Err(format!("Invalid TrainType value: {value}").into()),
        }
    }
}

impl From<&str> for TrainStatusType {
    fn from(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "in service" => Self::InService,
            "out of service" => Self::OutOfService,
            "stored" => Self::Stored,
            "scrapped" => Self::Scrapped,
            "in testing" => Self::Testing,
            "withdrawn" => Self::Withdrawn,
            "preserved" => Self::Preserved,
            "other" => Self::Other,
            "disbanded" => Self::Disbanded,
            "exported" => Self::Exported,
            _ => Self::Other,
        }
    }
}

impl From<String> for TrainStatusType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}
