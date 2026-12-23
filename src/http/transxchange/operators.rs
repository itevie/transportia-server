use crate::db::resource::transxchange::operator_def::TxOperator;
use crate::extractors::ratelimit::{QueryRatelimit, RateLimit, SearchRatelimit};
use crate::http::HttpState;
use crate::http::errors::ApiError;
use axum::Json;
use axum::extract::{Path, Query, State};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use crate::db::util::operator_groups::{make_operator_group_code, OPERATOR_GROUPS};

#[derive(Deserialize, ToSchema, IntoParams)]
pub struct OperatorsSearch {
    pub query: String,
}

#[utoipa::path(
    get,
    path = "/operators",
    tag = "Transxchange",
    summary = "Search operators",
    params(OperatorsSearch),
    responses(
        (
            status = 200,
            description = "Operators matching the search query",
            body = [TxOperator]
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn search_operators(
    State(state): State<HttpState>,
    _ratelimit: RateLimit<SearchRatelimit>,
    Query(query): Query<OperatorsSearch>,
) -> Result<Json<Vec<TxOperator>>, ApiError> {
    let operators = state
        .db
        .tx_operators
        .search(&query.query)
        .await
        .map_err(|err| ApiError::GenericServerError(err.to_string()))?;

    Ok(Json(operators))
}

pub async fn search_operators_groups(
    State(state): State<HttpState>,
    _ratelimit: RateLimit<SearchRatelimit>,
    Path(id): Path<String>,
) -> Result<Json<Vec<TxOperator>>, ApiError> {
    let operator = state
        .db
        .tx_operators
        .get(&id)
        .await
        .map_err(|e| ApiError::GenericServerError(e.to_string()))?
        .ok_or_else(|| ApiError::NotFound(format!("Operator {} not found", id)))?;

    let groups = OPERATOR_GROUPS
        .iter()
        .filter(|x| x.operator_codes.contains(&operator.national_code.clone().unwrap_or("".to_string())))
        .map(|x| make_operator_group_code(x.short.clone()))
        .collect::<Vec<_>>();

    let mut actual_groups = vec![];

    for group in groups {
        let op = state
            .db
            .tx_operators
            .get_by_national_code(&group)
            .await
            .map_err(|e| ApiError::GenericServerError(e.to_string()))?
            .ok_or_else(|| ApiError::NotFound(format!("Operator {} not found", group)))?;
        actual_groups.push(op);
    }

    Ok(Json(actual_groups))
}

#[utoipa::path(
    get,
    path = "/operators/{id}",
    tag = "Transxchange",
    summary = "Get operator",
    params(
        ("id" = String, Path, description = "Operator ID")
    ),
    responses(
        (
            status = 200,
            description = "Operator",
            body = TxOperator
        ),
        (
            status = 404,
            description = "Operator not found"
        ),
        (
            status = 500,
            description = "Internal server error"
        )
    )
)]
pub async fn get_operator(
    State(state): State<HttpState>,
    Path(id): Path<String>,
    _ratelimit: RateLimit<QueryRatelimit>,
) -> Result<Json<TxOperator>, String> {
    let operator = state
        .db
        .tx_operators
        .get(&id)
        .await
        .map_err(|err| err.to_string())?
        .ok_or_else(|| "Operator not found".to_string())?;

    Ok(Json(operator))
}
