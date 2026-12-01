use crate::http::HttpState;
use axum::Router;

pub mod siri;

pub fn routes() -> Router<HttpState> {
    Router::new().route("/siri", axum::routing::get(siri::get_vehicle_monitoring))
}
