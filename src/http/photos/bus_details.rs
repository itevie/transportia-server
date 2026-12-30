use crate::db::resource::photo::bus_photo_details_def::BusPhotoDetailsUpdate;
use crate::db::resource::photo::photo::Photos;
use crate::extractors::ratelimit::{RateLimit, UpdateRatelimit};
use crate::http::HttpState;
use crate::http::errors::ApiError;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use crate::auth::quick::check_photo;
use crate::extractors::authenticator::AuthUser;

#[utoipa::path(
    patch,
    path = "/photos/{id}/bus-details",
    tag = "Photos",
    summary = "Update the bus details for a photo",
    request_body = BusPhotoDetailsUpdate,
    responses(
        (
            status = 204,
            description = "Success"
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
pub async fn update_details(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<UpdateRatelimit>,
    AuthUser { user_id }: AuthUser,
    Json(mut update): Json<BusPhotoDetailsUpdate>,
) -> Result<StatusCode, ApiError> {
    let photo = check_photo(state.db.clone(), id, user_id).await?;

    let bus_details = Photos::get_bus_details(state.db.clone(), photo)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    state
        .db
        .bus_photo_details
        .update(bus_details.id, &update)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
