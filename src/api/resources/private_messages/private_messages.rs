use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct PrivateMessagesClient {
    pub http_client: HttpClient,
}

impl PrivateMessagesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn list_all_private_messages(
        &self,
        request: &ListAllPrivateMessagesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetPrivateMessagesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "private-messages",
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

    pub async fn create_a_private_message(
        &self,
        request: &PostPrivateMessagesRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostPrivateMessagesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "private-messages",
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn get_a_private_message(
        &self,
        id: &String,
        options: Option<RequestOptions>,
    ) -> Result<GetPrivateMessagesIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("private-messages/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn delete_a_private_message(
        &self,
        id: &String,
        options: Option<RequestOptions>,
    ) -> Result<DeletePrivateMessagesIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("private-messages/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn list_private_message_replies(
        &self,
        id: &String,
        request: &ListPrivateMessageRepliesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetPrivateMessagesIDRepliesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("private-messages/{}/replies", id),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn create_a_reply_in_private_message(
        &self,
        id: &String,
        request: &PostPrivateMessagesIDRepliesRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostPrivateMessagesIDRepliesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("private-messages/{}/replies", id),
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn get_a_reply_from_private_message(
        &self,
        id: &String,
        sub_id: &String,
        options: Option<RequestOptions>,
    ) -> Result<GetPrivateMessagesIDRepliesSubIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("private-messages/{}/replies/{}", id, sub_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn delete_a_reply_from_private_message(
        &self,
        id: &String,
        sub_id: &String,
        options: Option<RequestOptions>,
    ) -> Result<DeletePrivateMessagesIDRepliesSubIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("private-messages/{}/replies/{}", id, sub_id),
                None,
                None,
                options,
            )
            .await
    }
}
