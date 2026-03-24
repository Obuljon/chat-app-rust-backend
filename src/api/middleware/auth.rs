use actix_web::dev::{Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::http::header;
use actix_web::{Error, HttpMessage};
use futures::future::{ok, LocalBoxFuture, Ready};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use uuid::Uuid;

use crate::api::AppState;
use crate::domain::error::AppError;

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: Uuid,
}

pub struct JwtAuth;

impl JwtAuth {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, Deserialize)]
struct Claims {
    sub: String,
    #[allow(dead_code)]
    exp: usize,
}

impl<S, B> Transform<S, ServiceRequest> for JwtAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = JwtAuthMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(JwtAuthMiddleware { service })
    }
}

pub struct JwtAuthMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for JwtAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(
        &self,
        ctx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let state = match req.app_data::<actix_web::web::Data<AppState>>() {
            Some(state) => state.clone(),
            None => {
                let err: Error = AppError::Internal(anyhow::anyhow!("missing app state")).into();
                return Box::pin(async move { Err(err) });
            }
        };

        let auth_header = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok());

        let token = match auth_header.and_then(|value| value.strip_prefix("Bearer ")) {
            Some(token) => token,
            None => {
                let err: Error = AppError::Unauthorized("Missing bearer token".to_string()).into();
                return Box::pin(async move { Err(err) });
            }
        };

        let token_data = match decode::<Claims>(
            token,
            &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
            &Validation::new(Algorithm::HS256),
        ) {
            Ok(data) => data,
            Err(_) => {
                let err: Error = AppError::Unauthorized("Invalid token".to_string()).into();
                return Box::pin(async move { Err(err) });
            }
        };

        let user_id = match Uuid::parse_str(&token_data.claims.sub) {
            Ok(user_id) => user_id,
            Err(_) => {
                let err: Error = AppError::Unauthorized("Invalid token".to_string()).into();
                return Box::pin(async move { Err(err) });
            }
        };

        req.extensions_mut().insert(AuthUser { user_id });

        let fut = self.service.call(req);
        Box::pin(async move {
            let res = fut.await?;
            Ok(res)
        })
    }
}
