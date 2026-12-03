# ApiQuestionResult

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**tenant_id** | **String** |  | 
**url_id** | Option<**String**> |  | [optional]
**anon_user_id** | Option<**String**> |  | [optional]
**user_id** | Option<**String**> |  | [optional]
**created_at** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**value** | Option<**i32**> | The answer. For multi-choice questions this is the number of selected options and the options are in values. | [optional]
**values** | Option<**Vec<f64>**> | Selected option indexes, multi-choice questions only. | [optional]
**comment_id** | Option<**String**> |  | [optional]
**question_id** | **String** |  | 
**meta** | Option<[**Vec<models::MetaItem>**](MetaItem.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


