// File: api/init_routes.rs

use actix_web::web;
use actix_web::HttpResponse;
use actix_web::http::header;
use crate::api::scrape::urls::route::scrape_urls;

/// Registers the `/scrape/urls` endpoint.
pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1")
            .route("/scrape/urls", web::post().to(scrape_urls))
            // Add OPTIONS method to handle preflight requests
            .route("/scrape/urls", web::options().to(|| {
                HttpResponse::Ok()
                    .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "https://smart-data-scraper.meetneura.ai")
                    .header(header::ACCESS_CONTROL_ALLOW_METHODS, "POST, OPTIONS")
                    .finish()
            }))
    );
}
