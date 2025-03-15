use crate::utils::environment_settings::EnvironmentSettings;
use actix_web::{
    body::{BoxBody, EitherBody},
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    http::{header, Method},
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

impl
<S, B> Service<ServiceRequest> for ApiKeyMiddleware<S>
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
        // Always allow OPTIONS requests to pass through
        if req.method() == Method::OPTIONS {
            let fut = self.service.call(req);
            return Box::pin(async move {
                let mut res = fut.await?;
                
                // Ensure CORS headers are present
                res.headers_mut().insert(
                    header::ACCESS_CONTROL_ALLOW_ORIGIN,
                    header::HeaderValue::from_static("*"),
                );
                
                Ok(res.map_into_left_body())
            });
        }

        // Existing authentication logic here
        let environment_settings = EnvironmentSettings::new();
        let api_key = environment_settings.api_key;

        let bearer_token = req
            .headers()
            .get("Authorization")
            .and_then(|header| header.to_str().ok())
            .and_then(|header| header.strip_prefix("Bearer "))
            .map(String::from);

        if let Some(token) = bearer_token {
            if token == api_key {
                let fut = self.service.call(req);
                Box::pin(async move {
                    let mut res: ServiceResponse
<B> = fut.await?;
                    
                    // Ensure CORS headers are present
                    res.headers_mut().insert(
                        header::ACCESS_CONTROL_ALLOW_ORIGIN,
                        header::HeaderValue::from_static("*"),
                    );
                    
                    Ok(res.map_into_left_body())
                })
            } else {
                Box::pin(async move {
                    let (http_req, _payload) = req.into_parts();
                    let mut res = HttpResponse::Unauthorized()
                        .insert_header((header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"))
                        .finish();
                    
                    Ok(ServiceResponse::new(http_req, res).map_into_right_body())
                })
            }
        } else {
            Box::pin(async move {
                let (http_req, _payload) = req.into_parts();
                let mut res = HttpResponse::Unauthorized()
                    .insert_header((header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"))
                    .finish();
                
                Ok(ServiceResponse::new(http_req, res).map_into_right_body())
            })
        }
    }
}