use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct RolesClient {
    pub http_client: HttpClient,
}

impl RolesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn list_all_roles(
        &self,
        request: &ListAllRolesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetRolesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "roles",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("limit", request.limit.clone())
                    .string("search", request.search.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn create_a_role(
        &self,
        request: &PostRolesRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostRolesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "roles",
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn get_a_role(
        &self,
        id: &String,
        options: Option<RequestOptions>,
    ) -> Result<GetRolesIDResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, &format!("roles/{}", id), None, None, options)
            .await
    }

    pub async fn delete_a_role(
        &self,
        id: &String,
        options: Option<RequestOptions>,
    ) -> Result<DeleteRolesIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("roles/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn update_a_role(
        &self,
        id: &String,
        request: &PatchRolesIDRequest,
        options: Option<RequestOptions>,
    ) -> Result<PatchRolesIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("roles/{}", id),
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }
}
