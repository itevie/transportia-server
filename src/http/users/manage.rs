use aws_smithy_types::byte_stream::ByteStream;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::response::{IntoResponse, Response};
use crate::auth::quick::check_photo;
use crate::db::resource::photo::photo_def::PhotoUpdate;
use crate::db::resource::user::def::UserUpdate;
use crate::extractors::authenticator::AuthUser;
use crate::extractors::ratelimit::{AuthenticationRatelimit, RateLimit, UpdateRatelimit, UploadRatelimit};
use crate::http::errors::ApiError;
use crate::http::HttpState;
use crate::util::image::compress_image_pfp;
use crate::validation::fields::{check_field_valid, check_field_valid_option, FieldValidationType};

#[utoipa::path(
    patch,
    path = "/users/{id}",
    tag = "Users",
    summary = "Update your user account",
    request_body = UserUpdate,
    responses(
        (
            status = 204,
            description = "Success",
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
pub async fn update_user(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<UpdateRatelimit>,
    AuthUser { user_id }: AuthUser,
    Json(update): Json<UserUpdate>,
) -> Result<StatusCode, ApiError> {
    let mut user = state
        .db
        .users
        .get(user_id, false)
        .await?
        .ok_or(ApiError::NotFound("User not found".to_string()))?;

    if let Some(username) = update.username {
        user.username = check_field_valid(username, FieldValidationType::Username)?;
    }

    if let Some(display_name) = update.display_name {
        user.display_name = check_field_valid_option(display_name, FieldValidationType::DisplayName)?;
    }

    if let Some(bio) = update.bio {
        user.bio = check_field_valid_option(bio, FieldValidationType::Bio)?;
    }
    
    if let Some(public_f) = update.public_favourites {
        user.public_favourites = public_f;
    }
    
    if let Some(public_m) = update.public_models {
        user.public_models = public_m;
    }

    state
        .db
        .users
        .update(&user)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}


#[utoipa::path(
    patch,
    tag = "Users",
    path = "/users/{id}/profile-picture",
    params(
        ("id" = i32, Path, description = "User ID")
    ),
    request_body(
        content = inline(Object),
        content_type = "multipart/form-data",
        description = "A single JPEG, PNG or WebP profile picture."
    ),
    summary = "Upload a profile picture",
    responses(
        (
            status = 200,
            description = "Profile picture uploaded successfully"
        ),
        (
            status = 403,
            description = "Cannot update another user's profile picture"
        ),
        (
            status = 400,
            description = "Invalid image"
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
pub async fn upload_profile_picture(
    State(state): State<HttpState>,
    AuthUser { user_id }: AuthUser,
    _ratelimit: RateLimit<UploadRatelimit>,
    Path(id): Path<i64>,
    mut multipart: Multipart,
) -> Result<Response, ApiError> {
    if id != user_id {
        return Ok(StatusCode::FORBIDDEN.into_response());
    }

    let field = multipart
        .next_field()
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?
        .ok_or(ApiError::UploadedNonImage)?;

    let content_type = field.content_type().unwrap_or("").to_string();

    if !["image/jpeg", "image/png", "image/webp"].contains(&content_type.as_str()) {
        return Err(ApiError::UploadedNonImage);
    }

    let data = field
        .bytes()
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    let data = compress_image_pfp(&data)
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    let key = format!(
        "profile-pictures/{}/{}",
        user_id,
        uuid::Uuid::new_v4()
    );

    let bucket = std::env::var("R2_BUCKET").expect("R2_BUCKET must be set");

    state
        .s3
        .put_object()
        .bucket(&bucket)
        .key(&key)
        .body(ByteStream::from(data))
        .content_type("image/webp")
        .send()
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    let mut user = state
        .db
        .users
        .get(user_id, false)
        .await?
        .ok_or(ApiError::NotFound("User not found".to_string()))?;

    let old_key: Option<String> = user.clone().profile_picture;

    user.profile_picture = Some(key.clone());

    if let Err(err) = state
        .db
        .users
        .update(&user)
        .await {
        tracing::error!("Failed to update profile picture in database: {err}");
        let _ = state
            .s3
            .delete_object()
            .bucket(&bucket)
            .key(&key)
            .send()
            .await;

        return Err(ApiError::GenericServerError(err.to_string()));
    }

    if let Some(old_key) = old_key {
        let _ = state
            .s3
            .delete_object()
            .bucket(&bucket)
            .key(old_key)
            .send()
            .await;
    }

    Ok((
        StatusCode::OK,
    )
        .into_response())
}
