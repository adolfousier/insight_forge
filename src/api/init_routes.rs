// File: api/init_routes.rs

use actix_web::web;
use crate::api::scrape::urls::route::scrape_urls;

/// Registers the `/scrape/urls` endpoint.
pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        // This creates a scope so that the endpoint path is prefixed.
        web::scope("/scrape/urls")
            .route("", web::post().to(scrape_urls))
    );
}
