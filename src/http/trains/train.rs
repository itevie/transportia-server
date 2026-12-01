use axum::Json;
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::db::resource::train::train::{TrainQuery, Trains};
use crate::db::resource::train::train_def::TrainFilledOut;
use crate::extractors::optional_authenticator::OptionalAuthUser;
use crate::extractors::ratelimit::{
    QueryRatelimit, RateLimit, SearchRatelimit,
};
use crate::http::HttpState;
use crate::http::errors::ApiError;

#[derive(Debug, Deserialize, Serialize, ToSchema, IntoParams)]
pub struct TramSearchQuery {
    pub query: Option<String>,
}

#[utoipa::path(
    get,
    path = "/trains",
    tag = "Trams",
    summary = "Search trains",
    params(TrainQuery),
    responses(
        (
            status = 200,
            description = "Trams matching the search query",
            body = [TrainFilledOut]
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn search_trains(
    State(state): State<HttpState>,
    Query(query): Query<TrainQuery>,
    _ratelimit: RateLimit<SearchRatelimit>,
    OptionalAuthUser(user): OptionalAuthUser,
) -> Result<Json<Vec<TrainFilledOut>>, ApiError> {
    let trams = state
        .db
        .trains
        .search(&query)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    let filled_out = Trains::fill_out(state.db.clone(), trams, user.map(|x| x.user_id))
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(Json(filled_out))
}

#[utoipa::path(
    get,
    path = "/trains/{id}",
    tag = "Trams",
    summary = "Get train",
    params(
        ("id" = i64, Path, description = "Tram ID")
    ),
    responses(
        (
            status = 200,
            description = "Tram",
            body = TrainFilledOut
        ),
        (
            status = 404,
            description = "Tram not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_train(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<QueryRatelimit>,
    OptionalAuthUser(user): OptionalAuthUser,
) -> Result<Json<TrainFilledOut>, ApiError> {
    let tram = state
        .db
        .trains
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Tram not found".to_string()))?;

    let filled_out = Trains::fill_out(state.db.clone(), vec![tram], user.map(|x| x.user_id))
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(Json(filled_out.get(0).unwrap().clone()))
}
