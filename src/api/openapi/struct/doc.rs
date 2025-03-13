use utoipa::OpenApi;
use crate::api::chat::completions::route::CompletionsRequest;
use crate::api::chat::completions::multipart::route::MultipartCompletionsRequest;
use crate::api::research::web::route::{ResearchRequest, ResearchResponse, SearchResult};

use crate::api::cv::upload::route::{CVUploadSuccessResponse, CVUploadErrorResponse, UploadRequest};
use crate::api::cv::upload::batch::route::{CVBatchUploadRequest, CVBatchUploadSuccessResponse, CVBatchUploadErrorResponse};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::api::cv::upload::route::upload_cv,
        crate::api::cv::upload::batch::route::upload_batch_cv,
        crate::api::chat::completions::route::completions_route,
        crate::api::chat::completions::multipart::route::completions_multimodal,
        crate::api::research::web::route::research_web,
    ),
    components(schemas(
        crate::api::cv::upload::route::UploadRequest,
        crate::api::cv::upload::route::CVUploadSuccessResponse,
        crate::api::cv::upload::route::CVUploadErrorResponse,
        crate::api::cv::upload::batch::route::CVBatchUploadRequest,
        crate::api::cv::upload::batch::route::CVBatchUploadSuccessResponse,
        crate::api::cv::upload::batch::route::CVBatchUploadErrorResponse,
        crate::api::chat::completions::route::CompletionsRequest,
        crate::api::chat::completions::multipart::route::MultipartCompletionsRequest,
        crate::api::research::web::route::ResearchRequest,
        crate::api::research::web::route::ResearchResponse,
        crate::api::research::web::route::SearchResult,
    )),
    tags(
        (name = "CV", description = "Endpoints for CV Upload"),
        (name = "Chat", description = "Endpoints for Chat Completion"),
        (name = "Web Research", description = "Endpoints for Web Research")
    )
)]
pub struct ApiDoc;