use crate::db::resource::photo::photo::{PhotoQuery, Photos};
use crate::db::resource::photo::photo_def::{PhotoFilledOut, PhotoType};
use crate::db::util::pagination::PaginatedResponse;
use crate::extractors::optional_authenticator::OptionalAuthUser;
use crate::extractors::ratelimit::{QueryRatelimit, RateLimit, SearchRatelimit};
use crate::http::HttpState;
use crate::http::errors::ApiError;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;
use crate::db::resource::comment::comment::Comments;
use crate::db::resource::comment::comment_def::CommentFilledOut;
use crate::http::photo_ratings::manage::PhotoRatingResponse;

#[derive(Debug, Serialize, ToSchema)]
pub struct PhotoNavigation {
    pub previous_id: Option<i64>,
    pub next_id: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/photos",
    tag = "Photos",
    summary = "Search photos",
    params(PhotoQuery),
    responses(
        (
            status = 200,
            description = "List of photos",
            body = [PhotoFilledOut]
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn query_photos(
    State(state): State<HttpState>,
    OptionalAuthUser(user): OptionalAuthUser,
    _ratelimit: RateLimit<SearchRatelimit>,
    Query(query): Query<PhotoQuery>,
) -> Result<Json<PaginatedResponse<PhotoFilledOut>>, ApiError> {
    let photos = state
        .db
        .photos
        .search_new(&query)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    let filled_out = Photos::fill_out(state.db.clone(), photos.items, user.map(|x| x.user_id))
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    let response = PaginatedResponse {
        current_page: photos.current_page,
        total_count: photos.total_count,
        items: filled_out,
    };

    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/photos/{photo_type}/{id}/navigation",
    tag = "Photos",
    summary = "Get previous and next photos",
    params(
        ("photo_type" = PhotoType, Path, description = "Photo type"),
        ("id" = i64, Path, description = "Photo ID")
    ),
    responses(
        (
            status = 200,
            description = "Previous and next photo IDs",
            body = PhotoNavigation
        ),
        (
            status = 404,
            description = "Photo not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_photo_navigation(
    State(state): State<HttpState>,
    Path((photo_type, id)): Path<(PhotoType, i64)>,
) -> Result<Json<PhotoNavigation>, ApiError> {
    let author_id = state
        .db
        .photos
        .get(id)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Photo not found".to_string()))?
        .author_id;

    let (previous_id, next_id) = state
        .db
        .photos
        .get_prev_next(id, author_id, photo_type)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok(Json(PhotoNavigation {
        previous_id,
        next_id,
    }))
}

#[utoipa::path(
    get,
    tag = "Photos",
    path = "/photos/{id}",
    summary = "Get a photo by ID",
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
            description = "Photo details",
            body = PhotoFilledOut
        ),
        (
            status = 404,
            description = "Photo not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_photo(
    State(state): State<HttpState>,
    OptionalAuthUser(user): OptionalAuthUser,
    _ratelimit: RateLimit<QueryRatelimit>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let photo = state
        .db
        .photos
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or(ApiError::UserNotFound)?;

    let filled_out = Photos::fill_out(state.db.clone(), vec![photo], user.map(|x| x.user_id))
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok((StatusCode::OK, Json(filled_out[0].clone())).into_response())
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AllPhotoDetailsResponse {
    pub photo: PhotoFilledOut,
    pub nav: PhotoNavigation,
    pub rating: PhotoRatingResponse,
    pub comments: Vec<CommentFilledOut>
}

pub async fn get_all_photo_details(
    State(state): State<HttpState>,
    OptionalAuthUser(user): OptionalAuthUser,
    _ratelimit: RateLimit<QueryRatelimit>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    let photo = state
        .db
        .photos
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or(ApiError::NotFound(format!("Photo {} not found", id)))?;

    let filled_out = Photos::fill_out(state.db.clone(), vec![photo.clone()], user.clone().map(|x| x.user_id))
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    let (previous_id, next_id) =  state
        .db
        .photos
        .get_prev_next(id, photo.author_id, photo.photo_type.clone())
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    let nav = PhotoNavigation {
        previous_id,
        next_id,
    };

    let rating = if let Some(user) = user.clone() {
        state
            .db
            .photo_ratings
            .get_by_user_and_photo(user.user_id, photo.id)
            .await
            .map_err(|err| ApiError::GenericServerError(err.to_string()))?
    }  else {
        None
    };

    let average_rating = state
        .db
        .photo_ratings
        .average_rating(photo.id)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    let rating = PhotoRatingResponse {
        rating: rating.map(|rating| rating.rating),
        average_rating,
    };

    let comments_filled_out =  if let Some(thread_id) = photo.comment_thread.clone() {
        let comments = state
            .db
            .comments
            .get_by_thread(thread_id)
            .await
            .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

        Comments::fill_out_many(state.db.clone(), comments, user.clone().map(|x| x.user_id))
            .await
            .map_err(|err| ApiError::GenericServerError(err.to_string()))?
    } else {
        vec![]
    };

    Ok((StatusCode::OK, Json(AllPhotoDetailsResponse {
        photo: filled_out[0].clone(),
        nav,
        rating,
        comments: comments_filled_out,
    })).into_response())
}
