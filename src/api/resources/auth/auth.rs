use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct AuthClient {
    pub http_client: HttpClient,
}

impl AuthClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn register(
        &self,
        request: &PostAuthRegisterRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostAuthRegisterResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "auth/register",
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn login(
        &self,
        request: &PostAuthLoginRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostAuthLoginResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "auth/login",
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn get_current_user(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<GetAuthMeResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "auth/me", None, None, options)
            .await
    }

    pub async fn request_password_reset(
        &self,
        request: &PostAuthForgotPasswordRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostAuthForgotPasswordResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "auth/forgot-password",
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn reset_password(
        &self,
        request: &PostAuthResetPasswordRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostAuthResetPasswordResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "auth/reset-password",
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }
}
