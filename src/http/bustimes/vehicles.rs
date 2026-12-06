use crate::auth::quick::is_trusted_user;
use crate::db::resource::bustimes::vehicle::{BtVehicleQuery, BtVehicles};
use crate::db::resource::bustimes::vehicle_def::{BtVehicle, BtVehicleFilleOut};
use crate::db::util::pagination::PaginatedResponse;
use crate::extractors::authenticator::AuthUser;
use crate::extractors::optional_authenticator::OptionalAuthUser;
use crate::extractors::ratelimit::{QueryRatelimit, RateLimit, SearchRatelimit, UpdateRatelimit};
use crate::http::HttpState;
use crate::http::errors::ApiError;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::db::resource::bustimes::livery_def::BtLivery;
use crate::db::resource::bustimes::vehicle_type_def::BtVehicleType;
use crate::db::resource::model_bus::model_bus_def::ModelBus;
use crate::db::resource::photo::photo_def::Photo;
use crate::db::resource::transxchange::operator_def::TxOperator;
use crate::http::model_buses::resource::{ModelBusCreateRequest, IdResponse};

#[utoipa::path(
    get,
    path = "/vehicles",
    tag = "Bustimes",
    summary = "Query vehicles",
    params(BtVehicleQuery),
    responses(
        (
            status = 200,
            description = "Vehicles matching the search query",
            body = [BtVehicleFilleOut]
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn search_vehicles(
    State(state): State<HttpState>,
    Query(query): Query<BtVehicleQuery>,
    _ratelimit: RateLimit<SearchRatelimit>,
    OptionalAuthUser(user): OptionalAuthUser,
) -> Result<Json<PaginatedResponse<BtVehicleFilleOut>>, ApiError> {
    let listings = state.db.vehicles.search(&query).await?;

    let filled_out =
        BtVehicles::fill_out(state.db.clone(), listings.items, user.map(|x| x.user_id)).await?;

    let response = PaginatedResponse {
        current_page: listings.current_page,
        total_count: listings.total_count,
        items: filled_out,
    };

    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/vehicles/{id}",
    tag = "Bustimes",
    summary = "Get vehicle",
    params(
        ("id" = i64, Path, description = "Vehicle ID")
    ),
    responses(
        (
            status = 200,
            description = "Vehicle",
            body = BtVehicleFilleOut
        ),
        (
            status = 404,
            description = "Vehicle not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_vehicle(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    _ratelimit: RateLimit<QueryRatelimit>,
    OptionalAuthUser(user): OptionalAuthUser,
) -> Result<Json<BtVehicleFilleOut>, String> {
    let vehicle = state
        .db
        .vehicles
        .get(id)
        .await
        .map_err(|err| err.to_string())?
        .ok_or_else(|| "Vehicle not found".to_string())?;

    let filled_out = BtVehicles::fill_out(state.db.clone(), vec![vehicle], user.map(|x| x.user_id))
        .await
        .map_err(|err| err.to_string())?
        .into_iter()
        .next()
        .ok_or_else(|| "Vehicle not found".to_string())?;

    Ok(Json(filled_out))
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct BtVehicleUpdateQuery {
    pub training_vehicle: Option<bool>,
    pub demonstrator: Option<bool>,
    pub open_top: Option<bool>,
}

#[utoipa::path(
    patch,
    path = "/vehicles/{id}/bustimes",
    tag = "Bustimes",
    summary = "Update a vehicle from bustimes.org",
    params(
        ("id" = i64, Path, description = "Vehicle ID")
    ),
    request_body = BtVehicleUpdateQuery,
    responses(
        (
            status = 204,
            description = "Vehicle updated successfully"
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
            description = "Vehicle not found"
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
pub async fn update_vehicle(
    State(state): State<HttpState>,
    Path(id): Path<i64>,
    AuthUser { user_id }: AuthUser,
    _ratelimit: RateLimit<UpdateRatelimit>,
    Json(body): Json<BtVehicleUpdateQuery>,
) -> Result<Response, ApiError> {
    is_trusted_user(state.db.clone(), user_id).await?;

    let mut vehicle = state
        .db
        .vehicles
        .get(id)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?
        .ok_or_else(|| ApiError::NotFound("Vehicle not found".to_string()))?;

    if let Some(training_vehicle) = body.training_vehicle {
        vehicle.training_vehicle = training_vehicle;
    }

    if let Some(demonstrator) = body.demonstrator {
        vehicle.demonstrator = demonstrator;
    }

    if let Some(open_top) = body.open_top {
        vehicle.open_top = open_top;
    }

    state
        .db
        .vehicles
        .upsert(&vehicle)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT.into_response())
}

#[derive(Deserialize, Serialize)]
pub struct VehicleCreateRequest {
    pub fleet: String,
    pub reg: String,
    pub previous_reg: Option<String>,
    pub vehicle_type_id: Option<i64>,
    pub vehicle_type: Option<BtVehicleType>,
    pub livery_id: Option<i64>,
    pub livery: Option<BtLivery>,
    pub branding: String,
    pub operator_id: String,
    pub operator: Option<TxOperator>,
    pub garage_id: Option<String>,
    pub name: String,
    pub notes: String,
    pub withdrawn: bool,
    pub training_vehicle: bool,
    pub demonstrator: bool,
    pub open_top: bool,
}

pub async fn create_vehicle(
    State(state): State<HttpState>,
    AuthUser { user_id }: AuthUser,
    Json(body): Json<VehicleCreateRequest>,
) -> Result<Response, ApiError> {
    is_trusted_user(state.db.clone(), user_id).await?;

    let vehicle = BtVehicle {
        id: 0,
        slug: "missing".to_string(),
        fleet: body.fleet,
        reg: body.reg,
        previous_reg: body.previous_reg.unwrap_or("".to_string()),
        vehicle_type_id: body.vehicle_type_id,
        livery_id: body.livery_id,
        branding: body.branding,
        operator_id: body.operator_id,
        garage_id: body.garage_id,
        name: body.name,
        notes: body.notes,
        withdrawn: body.withdrawn,
        training_vehicle: body.training_vehicle,
        demonstrator: body.demonstrator,
        open_top: body.open_top,
        source: "transportia".to_string(),
        comment_thread: None,
    };

     state
        .db
        .vehicles
        .create(&vehicle)
        .await
        .map_err(|err| ApiError::Database(err.to_string()))?;

    Ok(StatusCode::NO_CONTENT.into_response())
}