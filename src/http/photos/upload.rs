use crate::db::resource::photo::photo::Photos;
use crate::db::resource::photo::photo_def::{Photo, PhotoFilledOut, PhotoType};
use crate::extractors::authenticator::AuthUser;
use crate::extractors::ratelimit::{RateLimit, SearchRatelimit, UploadRatelimit};
use crate::http::HttpState;
use crate::http::errors::ApiError;
use crate::util::exif::extract_exif;
use crate::util::image::compress_image;
use aws_smithy_types::byte_stream::ByteStream;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Json, extract::Multipart};
use serde::Deserialize;
use std::collections::HashMap;
use utoipa::{IntoParams, ToSchema};
use crate::util::phash::generate_phash;

#[derive(Debug, Deserialize, ToSchema, IntoParams)]
pub struct UploadDetails {
    pub photo_type: PhotoType,
}

#[utoipa::path(
    post,
    tag = "Photos",
    path = "/photos/upload",
    request_body(
        content = inline(Object),
        content_type = "multipart/form-data",
        description = "One or more JPEG or PNG images to upload."
    ),
    params(UploadDetails),
    summary = "Upload a photo",
    responses(
        (
            status = 200,
            description = "Images uploaded successfully",
            body = [PhotoFilledOut]
        ),
        (
            status = 400,
            description = "Uploaded file is not a JPEG or PNG image"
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
pub async fn upload_image(
    State(state): State<HttpState>,
    AuthUser { user_id }: AuthUser,
    _ratelimit: RateLimit<UploadRatelimit>,
    Query(details): Query<UploadDetails>,
    mut multipart: Multipart,
) -> Result<Response, ApiError> {
    let mut photos: Vec<Photo> = vec![];

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?
    {
        let file_name = field.file_name().unwrap_or("").to_string();
        let content_type = field.content_type().unwrap_or("").to_string();

        if content_type != "image/jpeg"
            && content_type != "image/png"
            && content_type != "image/webp"
        {
            return Err(ApiError::UploadedNonImage);
        }

        let data = field
            .bytes()
            .await
            .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

        let exif = extract_exif(&data, true);

        let data =
            compress_image(&data).map_err(|err| ApiError::GenericServerError(err.to_string()))?;

        tokio::fs::write(format!("/tmp/{file_name}"), &data)
            .await
            .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

        let key = format!("photos/{}/{}", user_id, uuid::Uuid::new_v4());

        // Upload to R2
        state
            .s3
            .put_object()
            .bucket(std::env::var("R2_BUCKET").unwrap())
            .key(&key)
            .body(ByteStream::from(data.clone()))
            .content_type("image/webp")
            .send()
            .await
            .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

        let photo = state
            .db
            .photos
            .create(&Photo {
                id: 0,
                author_id: user_id,
                photo_type: details.photo_type,
                obj_details_id: None,
                comment_thread: None,
                file_name,
                uploaded_id: key,
                title: "".to_string(),
                description: None,
                exif: exif.map(sqlx::types::Json),
                phash: Some(
                    generate_phash(&data.clone())
                        .map_err(|err| ApiError::GenericServerError(err.to_string()))?,
                ),
                created_at: chrono::Utc::now().to_rfc3339(),
            })
            .await
            .map_err(|err| ApiError::GenericServerError(err.to_string()))?;
        photos.push(photo);
    }

    let filled_out = Photos::fill_out(state.db.clone(), photos, Some(user_id))
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok((StatusCode::OK, Json(filled_out)).into_response())
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum CheckFilenamesRequest {
    Filenames(Vec<String>),
    Detailed {
        filenames: Vec<String>,
        #[serde(default)]
        hashes: HashMap<String, Vec<u8>>,
    },
}

#[utoipa::path(
    post,
    tag = "Photos",
    path = "/photos/check-filenames",
    request_body(
        content_type = "application/json",
        description = "List of filenames, optionally including perceptual hashes."
    ),
    summary = "Check existing photo filenames and similar images",
    responses(
        (
            status = 200,
            description = "Filename and image similarity results",
            body = Object
        ),
        (
            status = 400,
            description = "Invalid request"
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
pub async fn check_filenames(
    State(state): State<HttpState>,
    AuthUser { user_id }: AuthUser,
    _ratelimit: RateLimit<SearchRatelimit>,
    Json(request): Json<CheckFilenamesRequest>,
) -> Result<Response, ApiError> {
    let (filenames, hashes) = match request {
        CheckFilenamesRequest::Filenames(filenames) => {
            (filenames, HashMap::new())
        }
        CheckFilenamesRequest::Detailed { filenames, hashes } => {
            (filenames, hashes)
        }
    };

    let mut matching = HashMap::new();

    for file_name in filenames {
        let photo = state
            .db
            .photos
            .get_by_filename(file_name.clone(), user_id)
            .await?;

        let similar = if let Some(hash) = hashes.get(&file_name) {
            state.db.photos
                .find_similar_photos(hash, 10)
                .await
                .map_err(|err| ApiError::GenericServerError(err.to_string()))?
        } else {
            None
        };

        if photo.is_some() || similar.is_some() {
            matching.insert(
                file_name,
                serde_json::json!({
                    "filename_match": photo,
                    "similar_photo": similar.map(|(id, distance)| {
                        serde_json::json!({
                            "id": id,
                            "distance": distance
                        })
                    })
                }),
            );
        }
    }

    Ok((StatusCode::OK, Json(matching)).into_response())
}