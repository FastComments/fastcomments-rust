# ApiCustomEmailTemplate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**tenant_id** | **String** |  | 
**email_template_id** | **String** |  | 
**display_name** | Option<**String**> |  | [optional]
**created_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**updated_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**updated_by_user_id** | Option<**String**> |  | [optional]
**domain** | Option<**String**> |  | [optional]
**ejs** | Option<**String**> |  | [optional]
**translation_overrides_by_locale** | Option<**std::collections::HashMap<String, std::collections::HashMap<String, String>>**> | Construct a type with a set of properties K of type T | [optional]
**test_data** | Option<**serde_json::Value**> |  | [optional]
**verified_redirect_url** | Option<**String**> | commenter-verify-post only: where the verify link sends the commenter instead of our success page. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


