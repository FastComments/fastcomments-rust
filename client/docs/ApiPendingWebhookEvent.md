# ApiPendingWebhookEvent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**comment_id** | **String** |  | 
**comment** | Option<[**models::ApiPendingWebhookEventComment**](APIPendingWebhookEventComment.md)> | The comment as it was when the event was created. | [optional]
**external_id** | Option<**String**> |  | [optional]
**created_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**tenant_id** | **String** |  | 
**attempt_count** | **f64** |  | 
**next_attempt_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**event_type** | **f64** |  | 
**r#type** | **f64** |  | 
**domain** | Option<**String**> |  | [optional]
**last_error** | Option<**serde_json::Value**> |  | [optional]
**webhook_id** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


