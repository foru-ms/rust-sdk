use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TagsClient {
    pub http_client: HttpClient,
}

impl TagsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    pub async fn list_all_tags(
        &self,
        request: &ListAllTagsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetTagsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "tags",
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

    pub async fn create_a_tag(
        &self,
        request: &PostTagsRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostTagsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "tags",
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn get_a_tag(
        &self,
        id: &String,
        options: Option<RequestOptions>,
    ) -> Result<GetTagsIDResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, &format!("tags/{}", id), None, None, options)
            .await
    }

    pub async fn delete_a_tag(
        &self,
        id: &String,
        options: Option<RequestOptions>,
    ) -> Result<DeleteTagsIDResponse, ApiError> {
        self.http_client
            .execute_request(Method::DELETE, &format!("tags/{}", id), None, None, options)
            .await
    }

    pub async fn update_a_tag(
        &self,
        id: &String,
        request: &PatchTagsIDRequest,
        options: Option<RequestOptions>,
    ) -> Result<PatchTagsIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("tags/{}", id),
                Some(serde_json::to_value(request).unwrap_or_default()),
                None,
                options,
            )
            .await
    }

    pub async fn list_tag_subscribers(
        &self,
        id: &String,
        request: &ListTagSubscribersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetTagsIDSubscribersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("tags/{}/subscribers", id),
                None,
                QueryBuilder::new()
                    .string("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn get_a_subscriber_from_tag(
        &self,
        id: &String,
        sub_id: &String,
        options: Option<RequestOptions>,
    ) -> Result<GetTagsIDSubscribersSubIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("tags/{}/subscribers/{}", id, sub_id),
                None,
                None,
                options,
            )
            .await
    }

    pub async fn delete_a_subscriber_from_tag(
        &self,
        id: &String,
        sub_id: &String,
        options: Option<RequestOptions>,
    ) -> Result<DeleteTagsIDSubscribersSubIDResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("tags/{}/subscribers/{}", id, sub_id),
                None,
                None,
                options,
            )
            .await
    }
}
