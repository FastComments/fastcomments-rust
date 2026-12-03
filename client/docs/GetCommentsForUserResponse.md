# GetCommentsForUserResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | **String** |  | 
**code** | Option<**String**> |  | [optional]
**reason** | Option<**String**> |  | [optional]
**comments** | [**Vec<models::PublicCommentWithPage>**](PublicCommentWithPage.md) |  | 
**user** | Option<[**models::UserSessionInfo**](UserSessionInfo.md)> |  | [optional]
**includes_past_pages** | Option<**bool**> |  | [optional]
**is_demo** | Option<**bool**> |  | [optional]
**custom_config** | Option<[**models::CustomConfigParameters**](CustomConfigParameters.md)> |  | [optional]
**comment_count** | Option<**i32**> |  | [optional]
**is_white_labeled** | Option<**bool**> |  | [optional]
**is_site_admin** | Option<**bool**> |  | [optional]
**is_prod** | Option<**bool**> |  | [optional]
**is_crawler** | Option<**bool**> |  | [optional]
**has_more** | Option<**bool**> |  | [optional]
**moderating_tenant_ids** | Option<**Vec<String>**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


