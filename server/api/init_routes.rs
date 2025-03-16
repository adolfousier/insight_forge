// File: api/init_routes.rs

use actix_web::web;
use crate::api::scrape::urls::route::scrape_urls;
//use crate::api::monitor::stream::route::stream_logs;

/// Registers all API endpoints.
pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        // This creates a scope so that the endpoint path is prefixed.
        web::scope("/v1")
            .route("/scrape/urls", web::post().to(scrape_urls))
            //.route("/monitor/logs", web::get().to(stream_logs))
    );
}
