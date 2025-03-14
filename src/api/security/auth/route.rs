use crate::utils::environment_settings::EnvironmentSettings;
use actix_web::{
    body::{BoxBody, EitherBody},
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    http::{header, Method, StatusCode},
    Error, HttpResponse,
};
use futures::future::LocalBoxFuture;
use std::future::{ready, Ready};
use std::task::{Context, Poll};

pub struct ApiKey;

impl<S, B> Transform<S, ServiceRequest> for ApiKey
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B, BoxBody>>;
    type Error = Error;
    type Transform = ApiKeyMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(ApiKeyMiddleware { service }))
    }
}

pub struct ApiKeyMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for ApiKeyMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B, BoxBody>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Log all incoming requests for debugging
        println!("ApiKeyMiddleware handling request: {} {}", 
                 req.method(), 
                 req.path());

        // CRITICAL: Always allow OPTIONS requests to pass through
        // This is needed for CORS preflight requests
        if req.method() == Method::OPTIONS {
            println!("OPTIONS request detected - bypassing authentication");
            let fut = self.service.call(req);
            return Box::pin(async move {
                let res = fut.await?;
                println!("OPTIONS request processed with status: {}", res.status());
                Ok(res.map_into_left_body())
            });
        }
 
        let environment_settings = EnvironmentSettings::new();
        let api_key = environment_settings.api_key;
        
        // Process standard requests with auth
        let bearer_token = req
            .headers()
            .get("Authorization")
            .and_then(|header| header.to_str().ok())
            .and_then(|header| header.strip_prefix("Bearer "))
            .map(String::from);
        
        if let Some(token) = bearer_token {
            if token == api_key {
                println!("API key validation successful");
                let fut = self.service.call(req);
                Box::pin(async move {
                    let res: ServiceResponse<B> = fut.await?;
                    Ok(res.map_into_left_body())
                })
            } else {
                println!("API key validation failed - invalid token");
                Box::pin(async move {
                    let (http_req, _payload) = req.into_parts();
                    let res = HttpResponse::Unauthorized()
                        .insert_header((header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"))
                        .finish();
                    Ok(ServiceResponse::new(http_req, res).map_into_right_body())
                })
            }
        } else {
            println!("API key validation failed - no Authorization header");
            Box::pin(async move {
                let (http_req, _payload) = req.into_parts();
                let res = HttpResponse::Unauthorized()
                    .insert_header((header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"))
                    .finish();
                Ok(ServiceResponse::new(http_req, res).map_into_right_body())
            })
        }
    }
}