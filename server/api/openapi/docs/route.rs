use utoipa::OpenApi;
use crate::api::scrape::urls::route::scrape_urls;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::api::scrape::urls::route::scrape_urls,
    ),
    components(schemas(
        crate::api::scrape::urls::route::ScrapeRequest,
        crate::api::scrape::urls::route::ScrapeResponse,
        crate::api::scrape::urls::route::ScrapeResultPaths,
        crate::api::scrape::urls::route::ScrapedContent,
    )),
    tags(
        (name = "Scraping", description = "Endpoints for web scraping and content extraction")
    )
)]
pub struct ApiDoc;
