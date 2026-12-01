use crate::http::HttpState;
use axum::Router;
use tracing_subscriber::registry;

pub mod login;
pub mod manage;
pub mod query;
pub mod registration;

pub fn routes() -> Router<HttpState> {
    Router::new()
        .route("/register", axum::routing::post(registration::register))
        .route("/users/{id}", axum::routing::get(query::get_user))
        .route(
            "/users/{id}/profile-picture",
            axum::routing::patch(manage::upload_profile_picture),
        )
        .route("/login", axum::routing::post(login::login))
        .route("/me", axum::routing::get(query::me))
        .route("/users", axum::routing::get(query::search_users))
        .route("/users/{id}", axum::routing::patch(manage::update_user))
        .route("/users/{id}/stats", axum::routing::get(query::user_stats))
}
