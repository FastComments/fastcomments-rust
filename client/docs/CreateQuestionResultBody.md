# CreateQuestionResultBody

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**url_id** | **String** |  | 
**value** | Option<**f64**> | Required unless values is given. For multi-choice questions this is derived from values. | [optional]
**values** | Option<**Vec<f64>**> | Selected option indexes for multi-choice questions. | [optional]
**question_id** | **String** |  | 
**anon_user_id** | Option<**String**> |  | [optional]
**user_id** | Option<**String**> |  | [optional]
**comment_id** | Option<**String**> |  | [optional]
**meta** | Option<[**Vec<models::MetaItem>**](MetaItem.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


