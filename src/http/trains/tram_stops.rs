
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::auth::quick::{is_admin, is_trusted_user};
use crate::db::resource::train::tram_stop_def::TramStop;
use crate::extractors::authenticator::AuthUser;
use crate::extractors::optional_authenticator::OptionalAuthUser;
use crate::extractors::ratelimit::{
    CreateRatelimit, DeleteRatelimit, QueryRatelimit, RateLimit, SearchRatelimit,
    UpdateRatelimit,
};
use crate::http::HttpState;
use crate::http::errors::ApiError;

#[derive(Debug, Deserialize, Serialize, ToSchema, IntoParams)]
pub struct TramStopSearchQuery {
    pub query: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct TramStopCreateRequest {
    pub name: String,
    pub operator_id: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct TramStopUpdateRequest {
    pub name: Option<String>,
    pub operator_id: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TramStopCreateResponse {
    pub id: i64,
}

#[utoipa::path(
    get,
    path = "/train-stops",
    tag = "Trams",
    summary = "Search train stops",
    params(TramStopSearchQuery),
    responses(
        (
            status = 200,
            description = "Tram stops matching the search query",
            body = [TramStop]
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn search_tram_stops(
    State(state): State<HttpState>,
    Query(query): Query<TramStopSearchQuery>,
    _ratelimit: RateLimit<SearchRatelimit>,
    OptionalAuthUser(_user): OptionalAuthUser,
) -> Result<Json<Vec<TramStop>>, ApiError> {
    let tram_stops = state
        .db
        .tram_stops
        .search(query.query.as_deref().unwrap_or(""))
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(Json(tram_stops))
}

#[utoipa::path(
    get,
    path = "/train-stops/{id}",
    tag = "Trams",
    summary = "Get train stop",
    params(
        ("id" = i64, Path, description = "Tram stop ID")
    ),
    responses(
        (
            status = 200,
            description = "Tram stop",
            body = TramStop
        ),
        (
            status = 404,
            description = "Tram stop not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_tram_stop(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<QueryRatelimit>,
    OptionalAuthUser(_user): OptionalAuthUser,
) -> Result<Json<TramStop>, ApiError> {
    let tram_stop = state
        .db
        .tram_stops
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Tram stop not found".to_string()))?;

    Ok(Json(tram_stop))
}

#[utoipa::path(
    post,
    path = "/train-stops",
    tag = "Trams",
    summary = "Create a train stop",
    request_body = TramStopCreateRequest,
    responses(
        (
            status = 201,
            description = "Tram stop created successfully",
            body = TramStopCreateResponse
        ),
        (
            status = 401,
            description = "Authentication required"
        ),
        (
            status = 403,
            description = "User is not trusted"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn create_tram_stop(
    State(state): State<HttpState>,
    AuthUser { user_id }: AuthUser,
    _ratelimit: RateLimit<CreateRatelimit>,
    Json(body): Json<TramStopCreateRequest>,
) -> Result<Response, ApiError> {
    is_trusted_user(state.db.clone(), user_id).await?;

    let tram_stop = TramStop {
        id: 0,
        name: body.name,
        operator_id: body.operator_id,
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    let id = state
        .db
        .tram_stops
        .create(&tram_stop)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok((StatusCode::CREATED, Json(TramStopCreateResponse { id })).into_response())
}

#[utoipa::path(
    patch,
    path = "/train-stops/{id}",
    tag = "Trams",
    summary = "Update a train stop",
    params(
        ("id" = i64, Path, description = "Tram stop ID")
    ),
    request_body = TramStopUpdateRequest,
    responses(
        (
            status = 204,
            description = "Tram stop updated successfully"
        ),
        (
            status = 401,
            description = "Authentication required"
        ),
        (
            status = 403,
            description = "User is not trusted"
        ),
        (
            status = 404,
            description = "Tram stop not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_tram_stop(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<UpdateRatelimit>,
    AuthUser { user_id }: AuthUser,
    Json(body): Json<TramStopUpdateRequest>,
) -> Result<Response, ApiError> {
    is_trusted_user(state.db.clone(), user_id).await?;

    let mut tram_stop = state
        .db
        .tram_stops
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Tram stop not found".to_string()))?;

    if let Some(name) = body.name {
        tram_stop.name = name;
    }

    if let Some(operator_id) = body.operator_id {
        tram_stop.operator_id = Some(operator_id);
    }

    state
        .db
        .tram_stops
        .update(&tram_stop)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT.into_response())
}

#[utoipa::path(
    delete,
    path = "/train-stops/{id}",
    tag = "Trams",
    summary = "Delete a train stop",
    params(
        ("id" = i64, Path, description = "Tram stop ID")
    ),
    responses(
        (
            status = 204,
            description = "Tram stop deleted successfully"
        ),
        (
            status = 401,
            description = "Authentication required"
        ),
        (
            status = 403,
            description = "User is not an admin"
        ),
        (
            status = 404,
            description = "Tram stop not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn delete_tram_stop(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<DeleteRatelimit>,
    AuthUser { user_id }: AuthUser,
) -> Result<Response, ApiError> {
    is_admin(state.db.clone(), user_id).await?;

    state
        .db
        .tram_stops
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Tram stop not found".to_string()))?;

    state
        .db
        .tram_stops
        .delete(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT.into_response())
}


#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct TramStopBulkUpload {
    pub tram_stops: Vec<TramStopBulkUploadItem>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct TramStopBulkUploadItem {
    pub name: String,
    pub operator_id: Option<i64>,
}

// #[utoipa::path(
//     post,
//     path = "/train-stops/bulk",
//     tag = "Trams",
//     summary = "Upload train stops in bulk",
//     request_body = TramStopBulkUpload,
//     responses(
//         (status = 201, description = "Tram stops imported successfully", body = usize),
//         (status = 400, description = "Invalid import"),
//         (status = 401, description = "Authentication required"),
//         (status = 403, description = "User is not trusted"),
//         (status = 500, description = "Internal server error")
//     ),
//     security(("bearer_auth" = []))
// )]
// pub async fn tram_stop_bulk_upload(
//     State(state): State<HttpState>,
//     AuthUser { user_id }: AuthUser,
//     _ratelimit: RateLimit<CreateRatelimit>,
//     Json(body): Json<TramStopBulkUpload>,
// ) -> Result<Response, ApiError> {
//     is_trusted_user(state.db.clone(), user_id).await?;
//
//     if body.tram_stops.is_empty() {
//         return Ok((
//             StatusCode::BAD_REQUEST,
//             "No train stops provided",
//         ).into_response());
//     }
//
//     let mut created_count = 0;
//
//     for body in body.tram_stops {
//         let tram_stop = TramStop {
//             id: 0,
//             name: body.name,
//             operator_id: body.operator_id,
//             created_at: chrono::Utc::now().to_rfc3339(),
//         };
//
//         let id = state
//             .db
//             .tram_stops
//             .upsert(&tram_stop)
//             .await
//             .map_err(|err| ApiError::Database(err.to_string()))?;
//
//         if id != 0 {
//             created_count += 1;
//         }
//     }
//
//     Ok((
//         StatusCode::CREATED,
//         Json(created_count),
//     ).into_response())
// }
