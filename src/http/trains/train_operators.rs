use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::auth::quick::{is_admin, is_trusted_user};
use crate::db::resource::train::train_operator_def::TrainOperator;
use crate::extractors::authenticator::AuthUser;
use crate::extractors::optional_authenticator::OptionalAuthUser;
use crate::extractors::ratelimit::{
    CreateRatelimit, DeleteRatelimit, QueryRatelimit, RateLimit, SearchRatelimit, UpdateRatelimit,
};
use crate::http::HttpState;
use crate::http::errors::ApiError;

#[derive(Debug, Deserialize, Serialize, ToSchema, IntoParams)]
pub struct TramOperatorSearchQuery {
    pub query: Option<String>,
}

#[utoipa::path(
    get,
    path = "/train-operators",
    tag = "Trams",
    summary = "Search train operators",
    params(TramOperatorSearchQuery),
    responses(
        (
            status = 200,
            description = "Tram operators matching the search query",
            body = [TrainOperator]
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn search_tram_operators(
    State(state): State<HttpState>,
    Query(query): Query<TramOperatorSearchQuery>,
    _ratelimit: RateLimit<SearchRatelimit>,
    OptionalAuthUser(_user): OptionalAuthUser,
) -> Result<Json<Vec<TrainOperator>>, ApiError> {
    let operators = state
        .db
        .train_operators
        .search(query.query.as_deref().unwrap_or(""))
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(Json(operators))
}

#[utoipa::path(
    get,
    path = "/train-operators/{id}",
    tag = "Trams",
    summary = "Get train operator",
    params(
        ("id" = i64, Path, description = "Tram operator ID")
    ),
    responses(
        (
            status = 200,
            description = "Tram operator",
            body = TrainOperator
        ),
        (
            status = 404,
            description = "Tram operator not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_tram_operator(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<QueryRatelimit>,
    OptionalAuthUser(_user): OptionalAuthUser,
) -> Result<Json<TrainOperator>, ApiError> {
    let operator = state
        .db
        .train_operators
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Tram operator not found".to_string()))?;

    Ok(Json(operator))
}
