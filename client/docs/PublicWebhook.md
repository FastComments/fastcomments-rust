# PublicWebhook

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**url** | **String** |  | 
**event** | [**models::WebhookEventName**](WebhookEventName.md) |  | 
**domain** | **String** |  | 
**method** | [**models::WebhookHttpMethod**](WebhookHTTPMethod.md) |  | 
**source** | [**models::WebhookSource**](WebhookSource.md) |  | 
**enabled** | **bool** |  | 
**created_at** | **chrono::DateTime<chrono::FixedOffset>** |  | 
**last_success_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**last_failure_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**failing_since** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**disabled_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**disabled_reason** | Option<**DisabledReason**> |  (enum: auto, manual) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


