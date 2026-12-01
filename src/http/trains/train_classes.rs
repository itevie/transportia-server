use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::auth::quick::{is_admin, is_trusted_user};
use crate::db::resource::train::train_class_def::TrainClassDef;
use crate::extractors::authenticator::AuthUser;
use crate::extractors::optional_authenticator::OptionalAuthUser;
use crate::extractors::ratelimit::{
    CreateRatelimit, DeleteRatelimit, QueryRatelimit, RateLimit, SearchRatelimit, UpdateRatelimit,
};
use crate::http::HttpState;
use crate::http::errors::ApiError;

#[derive(Debug, Deserialize, Serialize, ToSchema, IntoParams)]
pub struct TramTypeSearchQuery {
    pub query: Option<String>,
}

#[utoipa::path(
    get,
    path = "/train-types",
    tag = "Trams",
    summary = "Search train types",
    params(TramTypeSearchQuery),
    responses(
        (
            status = 200,
            description = "Tram types matching the search query",
            body = [TrainClassDef]
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn search_train_types(
    State(state): State<HttpState>,
    Query(query): Query<TramTypeSearchQuery>,
    _ratelimit: RateLimit<SearchRatelimit>,
    OptionalAuthUser(_user): OptionalAuthUser,
) -> Result<Json<Vec<TrainClassDef>>, ApiError> {
    let tram_types = state
        .db
        .train_types
        .search(query.query.as_deref().unwrap_or(""))
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(Json(tram_types))
}

#[utoipa::path(
    get,
    path = "/train-types/{id}",
    tag = "Trams",
    summary = "Get train type",
    params(
        ("id" = i64, Path, description = "Tram type ID")
    ),
    responses(
        (
            status = 200,
            description = "Tram type",
            body = TrainClassDef
        ),
        (
            status = 404,
            description = "Tram type not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_train_type(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<QueryRatelimit>,
    OptionalAuthUser(_user): OptionalAuthUser,
) -> Result<Json<TrainClassDef>, ApiError> {
    let tram_type = state
        .db
        .train_types
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Tram type not found".to_string()))?;

    Ok(Json(tram_type))
}
