use crate::extractors::authenticator::AuthUser;
use crate::extractors::ratelimit::{RateLimit, RatingRatelimit};
use crate::http::HttpState;
use crate::http::errors::ApiError;
use crate::http::photo_ratings::manage::PhotoRatingResponse;
use axum::Json;
use axum::extract::{Path, State};
use crate::extractors::optional_authenticator::OptionalAuthUser;

#[utoipa::path(
    get,
    path = "/photos/{id}/ratings",
    tag = "Photo Ratings",
    summary = "Get ratings for a photo",
    params(
        (
            "id" = i64,
            Path,
            description = "Photo ID"
        )
    ),
    responses(
        (
            status = 200,
            description = "Photo rating information",
            body = PhotoRatingResponse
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
pub async fn get_photo_rating(
    State(state): State<HttpState>,
    OptionalAuthUser(user): OptionalAuthUser,
    _ratelimit: RateLimit<RatingRatelimit>,
    Path(photo_id): Path<i64>,
) -> Result<Json<PhotoRatingResponse>, ApiError> {
    let rating = if let Some(user) = user {
        state
            .db
            .photo_ratings
            .get_by_user_and_photo(user.user_id, photo_id)
            .await
            .map_err(|err| ApiError::GenericServerError(err.to_string()))?
    }  else {
        None
    };

    let average_rating = state
        .db
        .photo_ratings
        .average_rating(photo_id)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok(Json(PhotoRatingResponse {
        rating: rating.map(|rating| rating.rating),
        average_rating,
    }))
}
