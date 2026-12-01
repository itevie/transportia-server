use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::auth::quick::{is_admin, is_trusted_user};
use crate::db::resource::train::train_livery_def::TrainLivery;
use crate::db::util::search_pro_max::SearchQuery;
use crate::extractors::authenticator::AuthUser;
use crate::extractors::optional_authenticator::OptionalAuthUser;
use crate::extractors::ratelimit::{
    CreateRatelimit, DeleteRatelimit, QueryRatelimit, RateLimit, SearchRatelimit, UpdateRatelimit,
};
use crate::http::HttpState;
use crate::http::errors::ApiError;

#[derive(Debug, Deserialize, Serialize, ToSchema, IntoParams)]
pub struct TramLiverySearchQuery {
    pub query: Option<String>,
}

#[utoipa::path(
    get,
    path = "/train-liveries",
    tag = "Trams",
    summary = "Search train liveries",
    params(TramLiverySearchQuery),
    responses(
        (
            status = 200,
            description = "Tram liveries matching the search query",
            body = [TrainLivery]
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn search_tram_liveries(
    State(state): State<HttpState>,
    Query(query): Query<TramLiverySearchQuery>,
    _ratelimit: RateLimit<SearchRatelimit>,
    OptionalAuthUser(_user): OptionalAuthUser,
) -> Result<Json<Vec<TrainLivery>>, ApiError> {
    let liveries = state
        .db
        .train_liveries
        .search(query.query.as_deref().unwrap_or(""))
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(Json(liveries))
}

#[utoipa::path(
    get,
    path = "/train-liveries/{id}",
    tag = "Trams",
    summary = "Get train livery",
    params(
        ("id" = i64, Path, description = "Tram livery ID")
    ),
    responses(
        (
            status = 200,
            description = "Tram livery",
            body = TrainLivery
        ),
        (
            status = 404,
            description = "Tram livery not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_tram_livery(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<QueryRatelimit>,
    OptionalAuthUser(_user): OptionalAuthUser,
) -> Result<Json<TrainLivery>, ApiError> {
    let livery = state
        .db
        .train_liveries
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Tram livery not found".to_string()))?;

    Ok(Json(livery))
}
