# CreateWebhookParams

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**url** | **String** | Where events are delivered. Must be http(s). | 
**event** | [**models::WebhookEventName**](WebhookEventName.md) |  | 
**domain** | Option<**String**> | A domain from your account configuration, or '*' (the default) for every domain. | [optional]
**method** | Option<[**models::WebhookHttpMethod**](WebhookHTTPMethod.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


