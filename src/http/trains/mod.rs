use crate::http::HttpState;
use axum::Router;
use axum::routing::{get, post};

mod tram_announcement_audios;
pub mod train_liveries;
pub mod train_operators;
pub mod train_classes;
pub mod train;
mod tram_stops;

pub fn routes() -> Router<HttpState> {
    Router::new()
        .route(
            "/trains",
            get(train::search_trains)
        )
        .route(
            "/trains/{id}",
            get(train::get_train)
        )
        .route(
            "/train-types",
            get(train_classes::search_train_types)
        )
        .route(
            "/train-types/{id}",
            get(train_classes::get_train_type)
        )
        .route(
            "/train-stops",
            get(tram_stops::search_tram_stops)
                .post(tram_stops::create_tram_stop),
        )
        .route(
            "/train-stops/{id}",
            get(tram_stops::get_tram_stop)
                .patch(tram_stops::update_tram_stop)
                .delete(tram_stops::delete_tram_stop),
        )
        .route(
            "/train-operators",
            get(train_operators::search_tram_operators)
        )
        .route(
            "/train-operators/{id}",
            get(train_operators::get_tram_operator)

        )
        .route(
            "/tram-announcement-audios/groups",
            get(tram_announcement_audios::get_tram_announcement_audio_groups),
        )
        .route(
            "/tram-announcement-audios",
            get(tram_announcement_audios::search_tram_announcement_audios),
        )
        .route(
            "/tram-announcement-audios/{id}",
            get(tram_announcement_audios::get_tram_announcement_audio)
                .patch(tram_announcement_audios::update_tram_announcement_audio),
        )
        .route(
            "/tram-announcement-audios/{id}/file",
            get(tram_announcement_audios::get_tram_announcement_audio_file),
        )
        .route(
            "/train-liveries",
            get(train_liveries::search_tram_liveries),
        )
        .route(
            "/train-liveries/{id}",
            get(train_liveries::get_tram_livery)

        )
}
