# GetV2PageReacts

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**users** | Option<[**Vec<models::PageCustomReactUser>**](PageCustomReactUser.md)> | One entry per react, most recent first. Present when includeUserInfo is passed. Capped at 100 reacts. | [optional]
**reacted_ids** | Option<**Vec<String>**> |  | [optional]
**counts** | Option<**std::collections::HashMap<String, f64>**> | Construct a type with a set of properties K of type T | [optional]
**status** | [**models::ApiStatus**](APIStatus.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


