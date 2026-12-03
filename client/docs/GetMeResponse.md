# GetMeResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | [**models::ApiStatus**](APIStatus.md) |  | 
**tenant_id** | **String** |  | 
**tenant_name** | **String** |  | 
**auth_type** | [**models::MeAuthType**](MeAuthType.md) |  | 
**scopes** | [**Vec<models::OAuthScope>**](OAuthScope.md) |  | 
**user_id** | Option<**String**> | Only present for OAuth tokens: the user who authorized the application. | [optional]
**username** | Option<**String**> |  | [optional]
**email** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


