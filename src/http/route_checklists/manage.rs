use crate::auth::quick::check_route_checklist;
use crate::db::resource::checklist::checklist_def::{Checklist, ChecklistType};
use crate::extractors::authenticator::AuthUser;
use crate::http::HttpState;
use crate::http::errors::ApiError;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use utoipa::ToSchema;
use crate::extractors::ratelimit::{ChecklistRatelimit, RateLimit};

#[derive(Debug, Deserialize, ToSchema)]
pub struct RouteChecklistCreate {
    pub title: String,
    pub description: Option<String>,
    pub checklist_type: ChecklistType,
}

#[utoipa::path(
    post,
    path = "/route-checklists",
    tag = "Route Checklists",
    summary = "Create a route checklist",
    description = "Creates a new route checklist for the authenticated user.",
    request_body = RouteChecklistCreate,
    responses(
        (
            status = 201,
            description = "Route checklist created successfully",
            body = Checklist
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    ),
    security(
        ("BearerAuth" = [])
    )
)]
pub async fn create_route_checklist(
    State(state): State<HttpState>,
    AuthUser { user_id }: AuthUser,
    _ratelimit: RateLimit<ChecklistRatelimit>,
    Json(data): Json<RouteChecklistCreate>,
) -> Result<Response, ApiError> {
    let checklist = state
        .db
        .checklists
        .create(
            &data.title,
            data.description.as_deref(),
            user_id,
            data.checklist_type as i32,
            false,
            &chrono::Utc::now().to_rfc3339(),
        )
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok((StatusCode::CREATED, Json(checklist)).into_response())
}

#[utoipa::path(
    delete,
    path = "/route-checklists/{id}",
    tag = "Route Checklists",
    summary = "Delete a route checklist",
    description = "Deletes a route checklist owned by the authenticated user.",
    params(
        (
            "id" = i64,
            Path,
            description = "Route checklist ID"
        )
    ),
    responses(
        (
            status = 204,
            description = "Route checklist deleted successfully"
        ),
        (
            status = 401,
            description = "User does not own the checklist"
        ),
        (
            status = 404,
            description = "Route checklist not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    ),
    security(
        ("BearerAuth" = [])
    )
)]
pub async fn delete_route_checklist(
    State(state): State<HttpState>,
    AuthUser { user_id }: AuthUser,
    _ratelimit: RateLimit<ChecklistRatelimit>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    check_route_checklist(state.db.clone(), id, user_id).await?;

    state
        .db
        .checklists
        .delete(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT.into_response())
}


#[derive(Debug, Deserialize, ToSchema)]
pub struct RouteChecklistUpdate {
    pub title: String,
    pub description: Option<String>,
}

#[utoipa::path(
    patch,
    path = "/route-checklists/{id}",
    tag = "Route Checklists",
    summary = "Edit a route checklist",
    description = "Updates an existing route checklist owned by the authenticated user.",
    params(
        (
            "id" = i64,
            Path,
            description = "Route checklist ID"
        )
    ),
    request_body = RouteChecklistUpdate,
    responses(
        (
            status = 200,
            description = "Route checklist updated successfully",
            body = Checklist
        ),
        (
            status = 401,
            description = "User does not own the checklist"
        ),
        (
            status = 404,
            description = "Route checklist not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    ),
    security(
        ("BearerAuth" = [])
    )
)]
pub async fn update_route_checklist(
    State(state): State<HttpState>,
    AuthUser { user_id }: AuthUser,
    _ratelimit: RateLimit<ChecklistRatelimit>,
    Path(id): Path<i64>,
    Json(data): Json<RouteChecklistUpdate>,
) -> Result<Response, ApiError> {
    let mut checklist =
        check_route_checklist(state.db.clone(), id, user_id).await?;

    checklist.title = data.title;
    checklist.description = data.description;

    state
        .db
        .checklists
        .update(&checklist)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(Json(checklist).into_response())
}
