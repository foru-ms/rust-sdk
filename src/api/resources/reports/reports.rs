use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ReportsClient {
    pub http_client: HttpClient,
}

impl ReportsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn list_all_reports(
        &self,
        request: &ListAllReportsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetReportsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "reports",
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

    pub async fn create_a_report(
        &self,
        request: &PostReportsRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostReportsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "reports",
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn get_a_report(
        &self,
        id: &String,
        options: Option<RequestOptions>,
    ) -> Result<GetReportsIDResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, &format!("reports/{}", id), None, None, options)
            .await
    }

    pub async fn delete_a_report(
        &self,
        id: &String,
        options: Option<RequestOptions>,
    ) -> Result<DeleteReportsIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("reports/{}", id),
                None,
                None,
                options,
            )
            .await
    }
}
