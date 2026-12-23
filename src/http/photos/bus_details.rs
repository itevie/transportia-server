use crate::db::resource::photo::bus_photo_details_def::BusPhotoDetailsUpdate;
use crate::db::resource::photo::photo::Photos;
use crate::extractors::ratelimit::{RateLimit, UpdateRatelimit};
use crate::http::HttpState;
use crate::http::errors::ApiError;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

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
    Json(mut update): Json<BusPhotoDetailsUpdate>,
) -> Result<StatusCode, ApiError> {
    // TODO: Require auth and check if user owns it
    let photo = state
        .db
        .photos
        .get(id)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Photo not found".to_string()))?;

    let bus_details = Photos::get_bus_details(state.db.clone(), photo)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    // if let Some(vehicle_id) = update.matched_vehicle_id {
    //     let Some(vehicle) = state
    //         .db
    //         .vehicles
    //         .get(vehicle_id)
    //         .await
    //         .map_err(|err| ApiError::GenericServerError(err.to_string()))? else {
    //         return Err(ApiError::NotFound(format!("Vehicle {} not found", vehicle_id)));
    //     };
    // 
    //     let operator = state
    //         .db
    //         .tx_operators
    //         .get_by_national_code(&vehicle.operator_id)
    //         .await
    //         .map_err(|err| ApiError::GenericServerError(err.to_string()))?;
    // 
    //     if let None = update.reg {
    //         update.reg = Some(vehicle.reg);
    //     }
    // 
    //     if let None = update.fleet {
    //         update.fleet = Some(vehicle.fleet);
    //     }
    // 
    //     if let None = update.operator_id {
    //         update.operator_id = operator.map(|x| x.id);
    //     }
    // 
    //     if let None = update.livery_id {
    //         update.livery_id = vehicle.livery_id;
    //     }
    // 
    //     if let None = update.vehicle_type_id {
    //         update.vehicle_type_id = vehicle.vehicle_type_id;
    //     }
    // }

    state
        .db
        .bus_photo_details
        .update(bus_details.id, &update)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
