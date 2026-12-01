use crate::db::resource::photo::photo::Photos;
use crate::db::resource::photo::train_photo_details_def::TrainPhotoDetailsUpdate;
use crate::http::HttpState;
use crate::http::errors::ApiError;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use crate::extractors::ratelimit::{RateLimit, UpdateRatelimit};

#[utoipa::path(
    patch,
    path = "/photos/{id}/train-details",
    tag = "Photos",
    summary = "Update the train details for a photo",
    request_body = TrainPhotoDetailsUpdate,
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
    Json(update): Json<TrainPhotoDetailsUpdate>,
) -> Result<StatusCode, ApiError> {
    // TODO: Require auth and check if user owns it
    let photo = state
        .db
        .photos
        .get(id)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Photo not found".to_string()))?;

    let tram_details = Photos::get_train_details(state.db.clone(), photo)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    state
        .db
        .train_photo_details
        .update(tram_details.id, &update)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
